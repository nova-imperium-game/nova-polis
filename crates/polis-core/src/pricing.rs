//! Prices of the standing mechanics scale with the economy (issue #167,
//! okf/features/pricing.md): base × inflation index × realm factor, never
//! below the base.
//!
//! The world measures every `pricing.sample_ms` of game time, at its moment
//! wherever time passes (`World::produce`), so how often the world is
//! advanced does not change the prices:
//!
//! * the money of the median realm: the Adamant in its stores (a new player
//!   or a few hoarders do not move it);
//! * the Adamant each realm mines per tick.
//!
//! Both are smoothed: a new measurement weighs `pricing.smoothing_permille`.
//! The index is the smoothed money of the median realm against the first measurement
//! of the round; the realm factor is the smoothed income of a realm against
//! the mean of all realms. Every bound and weight is a live admin number.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};

use crate::universe::{Good, PER_MILLE, Rates};
use crate::world::{PlayerId, World};

/// The prices of standing mechanics: available the whole round, paid with
/// Adamant again and again. One-off costs, events, payments between players
/// and things with their own cost curves (ships, troops, buildings) are not
/// on it (okf/features/pricing.md).
pub const SCALED: &[Param] = &[
    Param::TradePostCostAdamant,
    Param::IntelProbeCostAdamant,
    Param::IntelGuardCostAdamant,
    Param::PoliticsTaxgiftCost,
    Param::PoliticsGarrisonCost,
    Param::PoliticsSeatCostAdamant,
    Param::InfluenceRelayAdamant,
    Param::InfluenceNavigatorsAdamant,
    Param::InfluenceCorridorAdamant,
    Param::HousesForceAdamant,
    Param::GatesHelpAdamant,
    Param::GatesInnerPrice,
    Param::GatesBridgePrice,
];

/// A median sits after half of the sorted values (the upper middle of an
/// even count).
const HALVES: usize = 1 + 1;

/// What the world measured for the prices.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pricing {
    /// The moment of the last measurement; none before the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measured: Option<GameMs>,
    /// The money of the median realm at the first measurement, in thousandths: the index is 1 there.
    #[serde(default)]
    pub reference: i64,
    /// The smoothed money of the median realm, in thousandths of Adamant.
    #[serde(default)]
    pub money: i64,
    /// The smoothed Adamant each realm mines per tick, in thousandths.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub incomes: BTreeMap<PlayerId, i64>,
}

/// The factors of a price, as the admin panel shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Factors {
    /// The inflation index after its bounds and weight (‰).
    pub index: i64,
    /// The realm factor after its bounds and weight (‰).
    pub realm: i64,
}

/// When the next measurement is due.
#[must_use]
pub fn next_due(world: &World, settings: &Settings) -> GameMs {
    if let Some(last) = world.pricing.measured {
        return GameMs(last.0.saturating_add(settings.value(Param::PricingSampleMs, last)));
    }
    let period = settings.value(Param::PricingSampleMs, world.settled).max(1);
    GameMs((world.settled.0 / period).saturating_add(1).saturating_mul(period))
}

/// Measures money and incomes at `moment`.
pub fn measure(world: &mut World, settings: &Settings, moment: GameMs) {
    let rates = Rates::valid_at(settings, moment);
    let mut stores: BTreeMap<PlayerId, i64> = BTreeMap::new();
    let mut mined: BTreeMap<PlayerId, i64> = BTreeMap::new();
    for (place, planet) in &world.universe.planets {
        let Some(owner) = planet.owner else { continue };
        if world.houses.is_lost(Some(owner), *place) {
            continue;
        }
        let store = stores.entry(owner).or_insert(0);
        *store = store.saturating_add(planet.stock_of(Good::Adamant));
        let income = mined.entry(owner).or_insert(0);
        *income = income.saturating_add(planet.output(Good::Adamant, &rates));
    }
    let weight = settings.value(Param::PricingSmoothingPermille, moment);
    let pricing = &mut world.pricing;
    pricing.measured = Some(moment);
    // The median realm: a few hoarders neither drive the prices of all nor
    // can be used to. Kept in thousandths, so the smoothing does not round
    // small numbers away.
    let mut sorted: Vec<i64> = stores.values().copied().collect();
    sorted.sort_unstable();
    let Some(median) = sorted.get(sorted.len() / HALVES) else {
        return;
    };
    let money = median.saturating_mul(PER_MILLE);
    if pricing.reference == 0 {
        pricing.reference = money;
        pricing.money = money;
    } else {
        pricing.money = smooth(pricing.money, money, weight);
    }
    pricing.incomes.retain(|player, _| mined.contains_key(player));
    for (player, income) in mined {
        let income = income.saturating_mul(PER_MILLE);
        pricing
            .incomes
            .entry(player)
            .and_modify(|before| *before = smooth(*before, income, weight))
            .or_insert(income);
    }
}

fn smooth(before: i64, measured: i64, weight: i64) -> i64 {
    before.saturating_add(measured.saturating_sub(before).saturating_mul(weight) / PER_MILLE)
}

/// The factors for `player` at `moment`.
#[must_use]
pub fn factors(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> Factors {
    let value = |param| settings.value(param, moment);
    let pricing = &world.pricing;
    let raw_index = if pricing.reference > 0 {
        pricing.money.saturating_mul(PER_MILLE) / pricing.reference
    } else {
        PER_MILLE
    };
    let index = weighted(
        raw_index.clamp(PER_MILLE, value(Param::PricingIndexMaxPermille)),
        value(Param::PricingIndexWeightPermille),
    );
    let total = pricing
        .incomes
        .values()
        .fold(0_i64, |total, income| total.saturating_add(*income));
    let count = i64::try_from(pricing.incomes.len()).unwrap_or(i64::MAX);
    let raw_realm = match pricing.incomes.get(&player) {
        Some(income) if total > 0 => income.saturating_mul(PER_MILLE).saturating_mul(count) / total,
        _ => PER_MILLE,
    };
    let lowest = value(Param::PricingRealmMinPermille);
    let highest = value(Param::PricingRealmMaxPermille).max(lowest);
    let realm = weighted(
        raw_realm.clamp(lowest, highest),
        value(Param::PricingRealmWeightPermille),
    );
    Factors { index, realm }
}

/// A factor pulled towards 1 by its weight: 0 makes it 1, 1000 leaves it.
fn weighted(factor: i64, weight: i64) -> i64 {
    PER_MILLE.saturating_add(factor.saturating_sub(PER_MILLE).saturating_mul(weight) / PER_MILLE)
}

/// What `param` costs `player` at `moment`: the base of the settings times
/// index and realm factor, never less than the base. A param that is not
/// [`SCALED`] costs its base.
#[must_use]
pub fn price(world: &World, settings: &Settings, moment: GameMs, player: PlayerId, param: Param) -> i64 {
    scale(world, settings, moment, player, param, settings.value(param, moment))
}

/// `base` of the standing mechanic `param`, scaled for `player`. For a base
/// that a mechanic already changed (a republic's discount on a post).
#[must_use]
pub fn scale(world: &World, settings: &Settings, moment: GameMs, player: PlayerId, param: Param, base: i64) -> i64 {
    if !SCALED.contains(&param) {
        return base;
    }
    let Factors { index, realm } = factors(world, settings, moment, player);
    let scaled = base.saturating_mul(index) / PER_MILLE;
    (scaled.saturating_mul(realm) / PER_MILLE).max(base)
}

#[cfg(test)]
mod tests {
    use polis_config::{GameMs, Settings};

    use super::*;
    use crate::world::Command;

    const LEA: PlayerId = PlayerId(1);
    const TOM: PlayerId = PlayerId(2);

    fn founded() -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Lea", "Tom"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        (world, settings)
    }

    fn period(settings: &Settings) -> i64 {
        settings.value(Param::PricingSampleMs, GameMs(0))
    }

    fn set_adamant(world: &mut World, player: PlayerId, amount: i64) {
        let capital = world.players[&player].capital.unwrap();
        world
            .universe
            .planets
            .get_mut(&capital)
            .unwrap()
            .stock
            .insert(Good::Adamant, amount);
    }

    fn set_drill(world: &mut World, player: PlayerId, level: i64) {
        let capital = world.players[&player].capital.unwrap();
        let planet = world.universe.planets.get_mut(&capital).unwrap();
        planet.facilities.insert(crate::Facility::AdamantDrill, level);
    }

    fn base(settings: &Settings) -> i64 {
        settings.value(Param::IntelGuardCostAdamant, GameMs(0))
    }

    #[test]
    fn before_the_first_measurement_a_price_is_its_base() {
        let (world, settings) = founded();
        let cost = price(&world, &settings, GameMs(0), LEA, Param::IntelGuardCostAdamant);
        assert_eq!(cost, base(&settings));
        assert_eq!(next_due(&world, &settings), GameMs(period(&settings)));
    }

    #[test]
    fn a_param_that_is_not_scaled_costs_its_base() {
        let (mut world, settings) = founded();
        world.pricing = Pricing {
            measured: Some(GameMs(0)),
            reference: 100,
            money: 1000,
            incomes: BTreeMap::new(),
        };
        let firm = Param::TradeFirmCostAdamant;
        assert_eq!(
            price(&world, &settings, GameMs(0), LEA, firm),
            settings.value(firm, GameMs(0))
        );
    }

    #[test]
    fn more_money_in_the_median_realm_raises_every_price_alike() {
        let (mut world, settings) = founded();
        set_adamant(&mut world, LEA, 1000);
        set_adamant(&mut world, TOM, 1000);
        world.advance(&settings, GameMs(period(&settings)));
        assert_eq!(world.pricing.reference, median_store(&world) * 1000);
        let start = price(&world, &settings, world.settled, LEA, Param::IntelGuardCostAdamant);
        assert_eq!(start, base(&settings));
        for player in [LEA, TOM] {
            set_adamant(&mut world, player, 1_000_000);
        }
        let later = GameMs(period(&settings) * 40);
        world.advance(&settings, later);
        let lea = price(&world, &settings, later, LEA, Param::IntelGuardCostAdamant);
        let tom = price(&world, &settings, later, TOM, Param::IntelGuardCostAdamant);
        assert!(lea > base(&settings) * 5, "{lea}");
        assert_eq!(lea, tom, "the index is the same for all");
    }

    fn median_store(world: &World) -> i64 {
        let stores: Vec<i64> = [LEA, TOM]
            .iter()
            .map(|player| {
                let capital = world.players[player].capital.unwrap();
                world.universe.planets[&capital].stock_of(Good::Adamant)
            })
            .collect();
        stores.iter().copied().max().unwrap()
    }

    #[test]
    fn deflation_never_makes_a_price_cheaper_than_its_base() {
        let (mut world, settings) = founded();
        world.pricing = Pricing {
            measured: Some(GameMs(0)),
            reference: 10_000,
            money: 10,
            incomes: [(LEA, 1), (TOM, 1000)].into_iter().collect(),
        };
        assert_eq!(
            factors(&world, &settings, GameMs(0), LEA),
            Factors {
                index: 1000,
                realm: 250
            }
        );
        assert_eq!(
            price(&world, &settings, GameMs(0), LEA, Param::IntelGuardCostAdamant),
            base(&settings)
        );
    }

    #[test]
    fn the_realm_factor_follows_the_income_against_the_mean_and_stops_at_five() {
        let (mut world, settings) = founded();
        world.pricing = Pricing {
            measured: Some(GameMs(0)),
            reference: 1000,
            money: 2000,
            incomes: [(LEA, 300), (TOM, 100)].into_iter().collect(),
        };
        assert_eq!(
            factors(&world, &settings, GameMs(0), LEA),
            Factors {
                index: 2000,
                realm: 1500
            }
        );
        assert_eq!(
            factors(&world, &settings, GameMs(0), TOM),
            Factors {
                index: 2000,
                realm: 500
            }
        );
        assert_eq!(
            price(&world, &settings, GameMs(0), LEA, Param::IntelGuardCostAdamant),
            base(&settings) * 3
        );
        world.pricing.incomes = [(LEA, 100_000), (TOM, 0)].into_iter().collect();
        assert_eq!(factors(&world, &settings, GameMs(0), LEA).realm, 2000);
        world.pricing.incomes = (1..=20)
            .map(|seat| (PlayerId(seat), i64::from(seat == 1) * 1000))
            .collect();
        assert_eq!(
            factors(&world, &settings, GameMs(0), PlayerId(1)).realm,
            5000,
            "capped at ×5"
        );
    }

    #[test]
    fn the_game_master_turns_the_knobs_during_the_round() {
        let (mut world, mut settings) = founded();
        world.pricing = Pricing {
            measured: Some(GameMs(0)),
            reference: 1000,
            money: 3000,
            incomes: [(LEA, 300), (TOM, 100)].into_iter().collect(),
        };
        let now = GameMs(1000);
        settings
            .change(Param::PricingIndexWeightPermille, 500, now, true)
            .unwrap();
        settings
            .change(Param::PricingRealmWeightPermille, 0, now, true)
            .unwrap();
        assert_eq!(
            factors(&world, &settings, GameMs(0), LEA),
            Factors {
                index: 3000,
                realm: 1500
            }
        );
        assert_eq!(
            factors(&world, &settings, now, LEA),
            Factors {
                index: 2000,
                realm: 1000
            }
        );
        settings
            .change(Param::PricingIndexMaxPermille, 1500, now, true)
            .unwrap();
        assert_eq!(factors(&world, &settings, now, LEA).index, 1250);
    }

    #[test]
    fn dropping_the_income_for_a_day_saves_little() {
        let (mut world, settings) = founded();
        for player in [LEA, TOM] {
            set_drill(&mut world, player, 4);
        }
        let day = period(&settings) * 4;
        world.advance(&settings, GameMs(day * 10));
        let before = factors(&world, &settings, world.settled, LEA).realm;
        assert_eq!(before, 1000);
        set_drill(&mut world, LEA, 0);
        world.advance(&settings, GameMs(day * 11));
        let dipped = factors(&world, &settings, world.settled, LEA).realm;
        assert!(dipped >= 600, "a day without income keeps most of the factor: {dipped}");
        set_drill(&mut world, LEA, 4);
        world.advance(&settings, GameMs(day * 12));
        let back = factors(&world, &settings, world.settled, LEA).realm;
        assert!(back > dipped, "{before} {dipped} {back} {:?}", world.pricing.incomes);
    }

    #[test]
    fn how_often_the_world_is_advanced_does_not_change_the_prices() {
        let (mut once, settings) = founded();
        for player in [LEA, TOM] {
            set_drill(&mut once, player, 2);
        }
        set_drill(&mut once, LEA, 5);
        let mut often = once.clone();
        let end = period(&settings) * 30;
        once.advance(&settings, GameMs(end));
        for step in (1..=end).step_by(usize::try_from(period(&settings) / 7).unwrap()) {
            often.advance(&settings, GameMs(step));
        }
        often.advance(&settings, GameMs(end));
        assert_eq!(once.pricing, often.pricing);
        assert!(once.pricing.incomes[&LEA] > once.pricing.incomes[&TOM]);
    }

    #[test]
    fn a_lost_realm_leaves_the_measurement() {
        let (mut world, settings) = founded();
        world.pricing.incomes.insert(PlayerId(9), 1000);
        world.advance(&settings, GameMs(period(&settings)));
        assert!(!world.pricing.incomes.contains_key(&PlayerId(9)));
        assert_eq!(world.pricing.incomes.len(), 2);
    }

    fn sources(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, found);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                found.push(path);
            }
        }
    }

    /// Architecture: a scaled price is read through this module only, so no
    /// window shows or no rule takes the bare base.
    #[test]
    fn no_rule_and_no_window_reads_a_scaled_base_directly() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        sources(&root.join("src"), &mut files);
        sources(&root.join("../../server/src"), &mut files);
        assert!(files.len() > 50, "{}", files.len());
        let mut offenders = Vec::new();
        for file in files.iter().filter(|file| !file.ends_with("pricing.rs")) {
            let text = std::fs::read_to_string(file).unwrap();
            let production = text.split("#[cfg(test)]").next().unwrap_or_default();
            for param in SCALED {
                if production.contains(&format!("value(Param::{param:?})"))
                    || production.contains(&format!("value(Param::{param:?},"))
                {
                    offenders.push(format!("{} {param:?}", file.display()));
                }
            }
        }
        assert_eq!(offenders, Vec::<String>::new());
    }

    #[test]
    fn the_first_measurement_of_a_round_running_long_falls_on_the_next_full_period() {
        let (mut world, settings) = founded();
        let span = period(&settings);
        world.settled = GameMs(span * 5 / 2);
        assert_eq!(next_due(&world, &settings), GameMs(span * 3));
    }

    #[test]
    fn the_index_follows_the_median_realm_not_the_richest() {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Lea", "Tom", "Ida", "Max"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        for (seat, amount) in [(1, 1000), (2, 5000), (3, 900_000), (4, 8000)] {
            set_adamant(&mut world, PlayerId(seat), amount);
        }
        measure(&mut world, &settings, GameMs(0));
        assert_eq!(world.pricing.reference, 8_000_000, "the upper middle of four");
    }
}
