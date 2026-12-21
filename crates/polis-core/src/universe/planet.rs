//! A world of the universe: its stock of goods and the store it fits in, its
//! facilities (extractors, the Sonnenkathedrale, the Gewölbe), its workshops
//! on a fixed number of slots, and the energy that throttles the extractors.
//!
//! One tick, in this order: the extractors mine (throttled by energy, never
//! beyond the store), the workshops make their goods in the order of
//! [`Good::ALL`] from what is in stock, then the people take what they want.
//! [`Planet::run`] lets many ticks pass in stretches of constant flow, so a
//! fast-forward of a year costs a handful of steps; a test holds it equal to
//! ticking one by one.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use polis_config::{GameMs, Param, Settings};

use super::PER_MILLE;
use super::goods::{Good, PlanetKind};
use crate::world::PlayerId;

/// A facility of a world; it has a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Facility {
    /// Mines Adamant.
    AdamantDrill,
    /// Mines Psikristall.
    PsiQuarry,
    /// Mines Promethium.
    PromethiumRefinery,
    /// Makes energy.
    SunCathedral,
    /// Raises the store of the raw resources.
    Vault,
}

impl Facility {
    /// Every facility, in a fixed order.
    pub const ALL: &[Facility] = &[
        Facility::AdamantDrill,
        Facility::PsiQuarry,
        Facility::PromethiumRefinery,
        Facility::SunCathedral,
        Facility::Vault,
    ];

    /// The German name (study jsA, `BLD`).
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Facility::AdamantDrill => "Adamant-Tiefbohrung",
            Facility::PsiQuarry => "Psikristall-Steinbruch",
            Facility::PromethiumRefinery => "Promethium-Raffinerie",
            Facility::SunCathedral => "Sonnenkathedrale",
            Facility::Vault => "Gewölbe",
        }
    }

    /// The stable code used by the server and the frontend.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Facility::AdamantDrill => "tiefbohrung",
            Facility::PsiQuarry => "steinbruch",
            Facility::PromethiumRefinery => "raffinerie",
            Facility::SunCathedral => "sonnenkathedrale",
            Facility::Vault => "gewoelbe",
        }
    }

    /// The facility with this code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|facility| facility.code() == code)
    }

    /// The raw resource the facility mines, if it is an extractor.
    #[must_use]
    pub fn mines(self) -> Option<Good> {
        match self {
            Facility::AdamantDrill => Some(Good::Adamant),
            Facility::PsiQuarry => Some(Good::Psikristall),
            Facility::PromethiumRefinery => Some(Good::Promethium),
            Facility::SunCathedral | Facility::Vault => None,
        }
    }

    /// The extractor of a raw resource.
    #[must_use]
    pub fn extractor_of(good: Good) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|facility| facility.mines() == Some(good))
    }
}

/// The numbers of the worlds valid at one moment (`worlds.*` in crates/polis-config/params/).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rates {
    /// Adamant per level of the drill and tick.
    pub adamant: i64,
    /// Psikristall per level of the quarry and tick.
    pub psikristall: i64,
    /// Promethium per level of the refinery and tick.
    pub promethium: i64,
    /// Energy per level of the Sonnenkathedrale.
    pub cathedral_energy: i64,
    /// Energy an extractor needs per level.
    pub extractor_energy: i64,
    /// Store of each raw resource without a Gewölbe.
    pub store_base: i64,
    /// More store per level of the Gewölbe.
    pub vault_store: i64,
    /// Store of each made good.
    pub goods_store: i64,
    /// Goods a workshop makes per tick.
    pub workshop_output: i64,
    /// Units of each input one made good uses.
    pub workshop_input: i64,
    /// What the world keeps of its extractors' yield, in ‰ (1000 = all).
    pub kept: i64,
}

impl Rates {
    /// The numbers valid at `moment`.
    #[must_use]
    pub fn valid_at(settings: &Settings, moment: GameMs) -> Self {
        let value = |param| settings.value(param, moment);
        Self {
            adamant: value(Param::WorldsAdamantOutput),
            psikristall: value(Param::WorldsPsikristallOutput),
            promethium: value(Param::WorldsPromethiumOutput),
            cathedral_energy: value(Param::WorldsCathedralEnergy),
            extractor_energy: value(Param::WorldsExtractorEnergy),
            store_base: value(Param::WorldsStoreBase),
            vault_store: value(Param::WorldsVaultStore),
            goods_store: value(Param::WorldsGoodsStore),
            workshop_output: value(Param::WorldsWorkshopOutput),
            workshop_input: value(Param::WorldsWorkshopInput),
            kept: PER_MILLE,
        }
    }

    /// These numbers when a world keeps `share` ‰ of what its extractors
    /// yield (the council and the sector decide it, §48, §87).
    #[must_use]
    pub fn kept(&self, share: i64) -> Self {
        Self {
            kept: share.clamp(0, PER_MILLE),
            ..*self
        }
    }

    fn per_level(&self, good: Good) -> i64 {
        match good {
            Good::Adamant => self.adamant,
            Good::Psikristall => self.psikristall,
            Good::Promethium => self.promethium,
            _ => 0,
        }
    }
}

/// The energy of a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Energy {
    /// What the Sonnenkathedrale makes.
    pub made: i64,
    /// What the extractors need.
    pub needed: i64,
    /// The share the extractors run with, in ‰ (1000 when enough).
    pub share: i64,
}

impl Energy {
    /// Whether the extractors are throttled.
    #[must_use]
    pub fn is_short(&self) -> bool {
        self.made < self.needed
    }
}

/// What one tick did on a world.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tick {
    /// Added to the stock: mined or made.
    pub made: BTreeMap<Good, i64>,
    /// Taken by the workshops as input.
    pub used: BTreeMap<Good, i64>,
    /// Taken by the people.
    pub eaten: BTreeMap<Good, i64>,
    /// Goods whose stock or store held something back this tick: an input a
    /// workshop or the people could not get in full, or a store that was full.
    pub limited: BTreeSet<Good>,
}

impl Tick {
    /// The change of the stock of `good` in this tick.
    #[must_use]
    pub fn change_of(&self, good: Good) -> i64 {
        let read = |map: &BTreeMap<Good, i64>| map.get(&good).copied().unwrap_or(0);
        read(&self.made) - read(&self.used) - read(&self.eaten)
    }
}

/// A world of the universe.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Planet {
    /// The name.
    pub name: String,
    /// The kind; decides which goods may be made here.
    pub kind: PlanetKind,
    /// Where on its orbit it stands, in ‰ of a full turn (for the map).
    pub turn_permille: i64,
    /// The realm that holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<PlayerId>,
    /// The workshop slots.
    pub slots: i64,
    /// The goods in stock.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stock: BTreeMap<Good, i64>,
    /// The facilities by level.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub facilities: BTreeMap<Facility, i64>,
    /// The workshops, one per used slot, by the good they make.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub workshops: Vec<Good>,
    /// What the people of the world want per tick.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub wants: BTreeMap<Good, i64>,
    /// The light the Sonnenkathedralen work with, in ‰: research, a Dyson
    /// swarm and the astrophages change it (`polis_core::research::sky`).
    #[serde(default = "full_light", skip_serializing_if = "is_full_light")]
    pub light_permille: i64,
    /// What the star of its system does to the Sonnenkathedralen, in ‰
    /// (`sky.<kind>_energy`, okf/features/v3-study-ideas.md §2).
    #[serde(default = "full_light", skip_serializing_if = "is_full_light")]
    pub star_energy_permille: i64,
    /// What the star of its system does to the extractors, in ‰
    /// (`sky.<kind>_mine`).
    #[serde(default = "full_light", skip_serializing_if = "is_full_light")]
    pub star_mine_permille: i64,
    /// Whether it is the first world of its realm (the first hours): its
    /// kind is no hurdle, every workshop may stand on its slots
    /// (okf/features/v3-first-hours.md, part 2 of „Einstieg und Tutorial“).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub first_world: bool,
}

fn full_light() -> i64 {
    PER_MILLE
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "the signature serde asks for")]
fn is_full_light(light: &i64) -> bool {
    *light == PER_MILLE
}

impl Planet {
    /// An unclaimed world.
    #[must_use]
    pub fn unclaimed(name: String, kind: PlanetKind, turn_permille: i64, slots: i64) -> Self {
        Self {
            name,
            kind,
            turn_permille,
            owner: None,
            slots,
            stock: BTreeMap::new(),
            facilities: BTreeMap::new(),
            workshops: Vec::new(),
            wants: BTreeMap::new(),
            light_permille: PER_MILLE,
            star_energy_permille: PER_MILLE,
            star_mine_permille: PER_MILLE,
            first_world: false,
        }
    }

    /// Whether a workshop for `good` may stand here: the kind of the world
    /// decides ([`Good::can_be_made_on`]), except on the first world of a
    /// realm, which has no such hurdle; a raw good is mined, never made.
    #[must_use]
    pub fn may_make(&self, good: Good) -> bool {
        if self.first_world {
            return !good.is_raw();
        }
        good.can_be_made_on(self.kind)
    }

    /// The stock of `good`.
    #[must_use]
    pub fn stock_of(&self, good: Good) -> i64 {
        self.stock.get(&good).copied().unwrap_or(0)
    }

    /// The level of `facility` (0 when not built).
    #[must_use]
    pub fn level(&self, facility: Facility) -> i64 {
        self.facilities.get(&facility).copied().unwrap_or(0)
    }

    /// The store of `good`.
    #[must_use]
    pub fn store(&self, good: Good, rates: &Rates) -> i64 {
        if good.is_raw() {
            rates
                .store_base
                .saturating_add(rates.vault_store.saturating_mul(self.level(Facility::Vault)))
        } else {
            rates.goods_store
        }
    }

    /// The free workshop slots.
    #[must_use]
    pub fn free_slots(&self) -> i64 {
        self.slots - i64::try_from(self.workshops.len()).unwrap_or(i64::MAX)
    }

    /// The workshops that make `good`.
    #[must_use]
    pub fn workshops_of(&self, good: Good) -> i64 {
        i64::try_from(self.workshops.iter().filter(|made| **made == good).count()).unwrap_or(i64::MAX)
    }

    /// The energy of the world.
    #[must_use]
    pub fn energy(&self, rates: &Rates) -> Energy {
        let made = rates
            .cathedral_energy
            .saturating_mul(self.level(Facility::SunCathedral))
            .saturating_mul(self.light_permille)
            / PER_MILLE;
        let made = made.saturating_mul(self.star_energy_permille) / PER_MILLE;
        let levels: i64 = Facility::ALL
            .iter()
            .filter(|facility| facility.mines().is_some())
            .map(|facility| self.level(*facility))
            .sum();
        let needed = rates.extractor_energy.saturating_mul(levels);
        let share = if needed <= made {
            PER_MILLE
        } else {
            made.saturating_mul(PER_MILLE) / needed
        };
        Energy { made, needed, share }
    }

    /// What the extractor of `good` mines per tick at full energy, by level.
    #[must_use]
    pub fn full_output(&self, good: Good, rates: &Rates) -> i64 {
        Facility::extractor_of(good).map_or(0, |facility| {
            rates
                .per_level(good)
                .saturating_mul(self.level(facility))
                .saturating_mul(self.star_mine_permille)
                / PER_MILLE
        })
    }

    /// What the extractor of `good` mines per tick with the energy there is.
    #[must_use]
    pub fn output(&self, good: Good, rates: &Rates) -> i64 {
        let base = self.full_output(good, rates).saturating_mul(self.energy(rates).share) / PER_MILLE;
        let kept = base.saturating_mul(rates.kept) / PER_MILLE;
        // A small yield is cut by its share but never to nothing.
        if kept == 0 && base > 0 && rates.kept > 0 {
            1
        } else {
            kept
        }
    }

    /// One tick; returns what it did.
    pub fn step(&mut self, rates: &Rates) -> Tick {
        let mut tick = Tick::default();
        for good in Good::RAW {
            let gross = self.output(*good, rates);
            let room = (self.store(*good, rates) - self.stock_of(*good)).max(0);
            if gross > room {
                tick.limited.insert(*good);
            }
            self.store_up(&mut tick.made, *good, gross.min(room));
        }
        for good in Good::ALL.iter().copied().filter(|good| !good.is_raw()) {
            let wanted = rates.workshop_output.saturating_mul(self.workshops_of(good));
            if wanted == 0 {
                continue;
            }
            let mut units = wanted;
            for input in good.inputs() {
                if rates.workshop_input > 0 {
                    let possible = self.stock_of(*input) / rates.workshop_input;
                    if possible < units {
                        tick.limited.insert(*input);
                        units = possible;
                    }
                }
            }
            let room = (self.store(good, rates) - self.stock_of(good)).max(0);
            if room < units {
                tick.limited.insert(good);
                units = room;
            }
            for input in good.inputs() {
                self.take(&mut tick.used, *input, units.saturating_mul(rates.workshop_input));
            }
            self.store_up(&mut tick.made, good, units);
        }
        let wants: Vec<(Good, i64)> = self.wants.iter().map(|(good, amount)| (*good, *amount)).collect();
        for (good, wanted) in wants {
            let stock = self.stock_of(good);
            if stock < wanted {
                tick.limited.insert(good);
            }
            self.take(&mut tick.eaten, good, wanted.min(stock));
        }
        tick
    }

    /// Lets `ticks` ticks pass with the numbers `rates`; returns the
    /// stretches it took.
    pub fn pass(&mut self, rates: &Rates, ticks: i64) -> usize {
        let mut left = ticks;
        let mut stretches = 0;
        while left > 0 {
            let before = self.stock.clone();
            let tick = self.step(rates);
            let stretch = self.stretch(&before, &tick, rates).min(left);
            for good in Good::ALL {
                let change = tick.change_of(*good);
                if change != 0 {
                    let start = before.get(good).copied().unwrap_or(0);
                    self.stock
                        .insert(*good, start.saturating_add(change.saturating_mul(stretch)));
                }
            }
            left -= stretch;
            stretches += 1;
        }
        stretches
    }

    /// How many ticks from `before` on do exactly what `tick` did.
    fn stretch(&self, before: &BTreeMap<Good, i64>, tick: &Tick, rates: &Rates) -> i64 {
        let mut stretch = i64::MAX;
        for good in Good::ALL {
            let change = tick.change_of(*good);
            if change != 0 && tick.limited.contains(good) {
                return 1;
            }
            let start = before.get(good).copied().unwrap_or(0);
            let ticks = match change.cmp(&0) {
                Ordering::Equal => continue,
                // Every taker gets the same while the stock after the tick stays at or above zero.
                Ordering::Less => start / -change,
                // Nothing is cut while the gross gain still fits the store.
                Ordering::Greater => {
                    let gross = tick.made.get(good).copied().unwrap_or(0);
                    (self.store(*good, rates) - start - gross) / change + 1
                }
            };
            stretch = stretch.min(ticks.max(1));
        }
        stretch
    }

    fn store_up(&mut self, record: &mut BTreeMap<Good, i64>, good: Good, amount: i64) {
        if amount != 0 {
            *self.stock.entry(good).or_insert(0) += amount;
            *record.entry(good).or_insert(0) += amount;
        }
    }

    fn take(&mut self, record: &mut BTreeMap<Good, i64>, good: Good, amount: i64) {
        if amount != 0 {
            *self.stock.entry(good).or_insert(0) -= amount;
            *record.entry(good).or_insert(0) += amount;
        }
    }

    /// The Adamant and Psikristall the next level of `facility` costs.
    #[must_use]
    pub fn cost(&self, facility: Facility, settings: &Settings, moment: GameMs) -> Price {
        let growth = settings.value(Param::WorldsFacilityCostGrowth, moment);
        let grown = |base: i64| {
            (0..self.level(facility)).fold(base, |cost, _| {
                cost.saturating_mul(PER_MILLE.saturating_add(growth)) / PER_MILLE
            })
        };
        Price {
            adamant: grown(settings.value(Param::WorldsFacilityCostAdamant, moment)),
            psikristall: grown(settings.value(Param::WorldsFacilityCostPsikristall, moment)),
        }
    }

    /// The Adamant and Psikristall all built levels of all facilities cost:
    /// the price of every level from the first up to the one standing, each
    /// at the prices of `moment` (the score, `crate::score`).
    #[must_use]
    pub fn invested(&self, settings: &Settings, moment: GameMs) -> Price {
        let growth = settings.value(Param::WorldsFacilityCostGrowth, moment);
        let base_adamant = settings.value(Param::WorldsFacilityCostAdamant, moment);
        let base_psikristall = settings.value(Param::WorldsFacilityCostPsikristall, moment);
        let mut price = Price::default();
        for level in self.facilities.values() {
            let (mut adamant, mut psikristall) = (base_adamant, base_psikristall);
            for _ in 0..*level {
                price.adamant = price.adamant.saturating_add(adamant);
                price.psikristall = price.psikristall.saturating_add(psikristall);
                adamant = adamant.saturating_mul(PER_MILLE.saturating_add(growth)) / PER_MILLE;
                psikristall = psikristall.saturating_mul(PER_MILLE.saturating_add(growth)) / PER_MILLE;
            }
        }
        price
    }

    /// Whether the stock pays `price`.
    #[must_use]
    pub fn affords(&self, price: Price) -> bool {
        self.stock_of(Good::Adamant) >= price.adamant && self.stock_of(Good::Psikristall) >= price.psikristall
    }

    pub(crate) fn pay_price(&mut self, price: Price) {
        *self.stock.entry(Good::Adamant).or_insert(0) -= price.adamant;
        *self.stock.entry(Good::Psikristall).or_insert(0) -= price.psikristall;
    }

    /// The ticks until the store of `good` is full at the flow of one tick
    /// now; `None` when it does not fill.
    #[must_use]
    pub fn ticks_until_full(&self, good: Good, rates: &Rates) -> Option<i64> {
        let change = self.clone().step(rates).change_of(good);
        let room = self.store(good, rates) - self.stock_of(good);
        if room <= 0 {
            return Some(0);
        }
        (change > 0).then(|| (room + change - 1) / change)
    }
}

/// A price in the two building resources.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Price {
    /// Adamant.
    pub adamant: i64,
    /// Psikristall.
    pub psikristall: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    fn rates() -> Rates {
        Rates::valid_at(&Settings::defaults(), GameMs(0))
    }

    fn world() -> Planet {
        Planet::unclaimed("Aurelia".to_owned(), PlanetKind::Normal, 0, 5)
    }

    #[test]
    fn the_first_world_takes_every_workshop_whatever_its_kind() {
        for kind in PlanetKind::ALL {
            let mut first = Planet::unclaimed("Aurelia".to_owned(), *kind, 0, 5);
            first.first_world = true;
            let mut other = first.clone();
            other.first_world = false;
            for good in Good::ALL {
                assert_eq!(
                    first.may_make(*good),
                    !good.is_raw(),
                    "{good:?} on a first world of kind {kind:?}: no hurdle of the kind"
                );
                assert_eq!(
                    other.may_make(*good),
                    good.can_be_made_on(*kind),
                    "{good:?} on another world of kind {kind:?}: the kind decides"
                );
            }
        }
    }

    #[test]
    fn the_codes_read_back() {
        for facility in Facility::ALL {
            assert_eq!(Facility::from_code(facility.code()), Some(*facility));
        }
        assert_eq!(Facility::from_code("turm"), None);
        assert_eq!(Facility::Vault.label(), "Gewölbe");
        assert_eq!(
            Facility::extractor_of(Good::Promethium),
            Some(Facility::PromethiumRefinery)
        );
        assert_eq!(Facility::extractor_of(Good::Tools), None);
        assert_eq!(Facility::SunCathedral.mines(), None);
    }

    #[test]
    fn a_world_keeps_a_share_of_its_yield_but_never_loses_all_of_it() {
        let rates = rates();
        let mut planet = world();
        planet.facilities.insert(Facility::AdamantDrill, 1);
        planet.facilities.insert(Facility::SunCathedral, 4);
        let full = planet.output(Good::Adamant, &rates);
        assert_eq!(full, 3);
        assert_eq!(planet.output(Good::Adamant, &rates.kept(PER_MILLE)), full);
        assert_eq!(planet.output(Good::Adamant, &rates.kept(PER_MILLE / 2)), 1);
        assert_eq!(
            planet.output(Good::Adamant, &rates.kept(PER_MILLE / 10)),
            1,
            "never cut to nothing"
        );
        assert_eq!(
            planet.output(Good::Adamant, &rates.kept(0)),
            0,
            "nothing kept is nothing"
        );
        assert_eq!(
            planet.output(Good::Adamant, &rates.kept(-5)),
            0,
            "a negative share is none"
        );
        planet.facilities.insert(Facility::AdamantDrill, 10);
        assert_eq!(planet.output(Good::Adamant, &rates.kept(PER_MILLE / 2)), 15);
        assert_eq!(
            world().output(Good::Adamant, &rates.kept(PER_MILLE / 2)),
            0,
            "no drill, no yield"
        );
    }

    #[test]
    fn energy_throttles_the_extractors() {
        let rates = rates();
        let mut planet = world();
        planet.facilities.insert(Facility::AdamantDrill, 10);
        assert_eq!(
            planet.energy(&rates),
            Energy {
                made: 0,
                needed: 140,
                share: 0
            }
        );
        assert_eq!(planet.output(Good::Adamant, &rates), 0);
        planet.facilities.insert(Facility::SunCathedral, 2);
        let energy = planet.energy(&rates);
        assert_eq!(energy.share, 571);
        assert!(energy.is_short());
        assert_eq!(planet.full_output(Good::Adamant, &rates), 30);
        assert_eq!(planet.output(Good::Adamant, &rates), 17);
        planet.facilities.insert(Facility::SunCathedral, 4);
        assert_eq!(planet.energy(&rates).share, 1000);
        assert!(!planet.energy(&rates).is_short());
        assert_eq!(planet.output(Good::Adamant, &rates), 30);
        assert_eq!(world().energy(&rates).share, 1000, "nothing needs energy");
        planet.facilities.insert(Facility::AdamantDrill, 0);
        planet.facilities.insert(Facility::PsiQuarry, 2);
        planet.facilities.insert(Facility::PromethiumRefinery, 1);
        planet.facilities.insert(Facility::SunCathedral, 1);
        assert_eq!(planet.energy(&rates).needed, 42);
        assert_eq!(planet.full_output(Good::Psikristall, &rates), 4);
        assert_eq!(planet.full_output(Good::Promethium, &rates), 1);
        assert_eq!(planet.full_output(Good::Tools, &rates), 0);
        let mut even = rates;
        even.cathedral_energy = 42;
        assert!(!planet.energy(&even).is_short(), "just enough is enough");
    }

    #[test]
    fn the_store_grows_with_the_vault() {
        let rates = rates();
        let mut planet = world();
        assert_eq!(planet.store(Good::Promethium, &rates), 60_000);
        assert_eq!(planet.store(Good::Tools, &rates), 20_000);
        planet.facilities.insert(Facility::Vault, 2);
        assert_eq!(planet.store(Good::Promethium, &rates), 140_000);
        assert_eq!(planet.store(Good::Tools, &rates), 20_000);
    }

    #[test]
    fn a_full_store_takes_no_more() {
        let rates = rates();
        let mut planet = world();
        planet.facilities.insert(Facility::PromethiumRefinery, 5);
        planet.facilities.insert(Facility::SunCathedral, 5);
        planet.stock.insert(Good::Promethium, 59_998);
        assert_eq!(planet.ticks_until_full(Good::Promethium, &rates), Some(1));
        let tick = planet.step(&rates);
        assert_eq!(planet.stock_of(Good::Promethium), 60_000);
        assert!(tick.limited.contains(&Good::Promethium));
        assert_eq!(tick.change_of(Good::Promethium), 2);
        assert_eq!(planet.ticks_until_full(Good::Promethium, &rates), Some(0));
        planet.stock.insert(Good::Promethium, 50_000);
        assert_eq!(planet.ticks_until_full(Good::Promethium, &rates), Some(2000));
        assert_eq!(planet.ticks_until_full(Good::Adamant, &rates), None);
    }

    #[test]
    fn workshops_make_goods_from_their_inputs() {
        let rates = rates();
        let mut planet = world();
        planet.workshops = vec![Good::Steel, Good::Steel, Good::Cells, Good::Tools];
        planet.stock.insert(Good::Adamant, 3);
        planet.stock.insert(Good::Promethium, 1);
        assert_eq!(planet.free_slots(), 1);
        assert_eq!(planet.workshops_of(Good::Steel), 2);
        let tick = planet.step(&rates);
        assert_eq!(tick.made.get(&Good::Steel), Some(&2));
        assert_eq!(tick.made.get(&Good::Cells), Some(&1));
        assert_eq!(tick.made.get(&Good::Tools), Some(&1));
        assert_eq!(planet.stock_of(Good::Adamant), 1);
        assert_eq!(planet.stock_of(Good::Steel), 1);
        assert_eq!(planet.stock_of(Good::Tools), 1);
        assert!(tick.limited.is_empty());
        let second = planet.step(&rates);
        assert_eq!(second.made.get(&Good::Steel), Some(&1), "one Adamant left");
        assert!(second.limited.contains(&Good::Adamant));
        assert!(second.limited.contains(&Good::Promethium));
        assert!(second.limited.contains(&Good::Cells));
        assert_eq!(second.made.get(&Good::Tools), None);
    }

    #[test]
    fn a_full_store_of_a_made_good_stops_its_workshop() {
        let rates = rates();
        let mut planet = world();
        planet.workshops = vec![Good::Food];
        planet.stock.insert(Good::Food, 20_000);
        let tick = planet.step(&rates);
        assert!(tick.limited.contains(&Good::Food));
        assert_eq!(planet.stock_of(Good::Food), 20_000);
    }

    #[test]
    fn the_people_take_what_there_is() {
        let rates = rates();
        let mut planet = world();
        planet.wants.insert(Good::Food, 3);
        planet.stock.insert(Good::Food, 4);
        let tick = planet.step(&rates);
        assert_eq!(tick.eaten.get(&Good::Food), Some(&3));
        assert!(tick.limited.is_empty());
        let short = planet.step(&rates);
        assert_eq!(short.eaten.get(&Good::Food), Some(&1));
        assert!(short.limited.contains(&Good::Food));
        assert_eq!(planet.stock_of(Good::Food), 0);
    }

    #[test]
    fn a_free_input_needs_no_stock() {
        let mut rates = rates();
        rates.workshop_input = 0;
        let mut planet = world();
        planet.workshops = vec![Good::Steel];
        let tick = planet.step(&rates);
        assert_eq!(tick.made.get(&Good::Steel), Some(&1));
    }

    #[test]
    fn levels_raise_the_price() {
        let settings = Settings::defaults();
        let mut planet = world();
        let first = planet.cost(Facility::AdamantDrill, &settings, GameMs(0));
        assert_eq!(
            first,
            Price {
                adamant: 1000,
                psikristall: 500
            }
        );
        planet.facilities.insert(Facility::AdamantDrill, 2);
        assert_eq!(
            planet.cost(Facility::AdamantDrill, &settings, GameMs(0)),
            Price {
                adamant: 1322,
                psikristall: 661
            }
        );
        assert!(!planet.affords(first));
        planet.stock.insert(Good::Adamant, 1000);
        assert!(!planet.affords(first));
        planet.stock.insert(Good::Psikristall, 500);
        assert!(planet.affords(first));
        planet.pay_price(first);
        assert_eq!(planet.stock_of(Good::Adamant), 0);
        assert_eq!(planet.stock_of(Good::Psikristall), 0);
    }

    fn random_world(rng: &mut Rng) -> Planet {
        let mut planet = world();
        planet.slots = 8;
        for facility in Facility::ALL {
            let level = i64::try_from(rng.below(6)).unwrap();
            planet.facilities.insert(*facility, level);
        }
        for good in Good::ALL {
            let amount = i64::try_from(rng.below(300)).unwrap();
            planet.stock.insert(*good, amount);
        }
        for _ in 0..rng.below(9) {
            let made: Vec<Good> = Good::ALL.iter().copied().filter(|good| !good.is_raw()).collect();
            let pick = made[usize::try_from(rng.below(made.len() as u64)).unwrap()];
            planet.workshops.push(pick);
        }
        for good in Good::ALL {
            if rng.below(3) == 0 {
                planet.wants.insert(*good, i64::try_from(rng.below(4)).unwrap());
            }
        }
        planet
    }

    #[test]
    fn running_in_stretches_equals_ticking_one_by_one() {
        let mut rng = Rng::new(11);
        let mut rates = rates();
        rates.store_base = 2_000;
        rates.goods_store = 400;
        for case in 0..300 {
            let start = random_world(&mut rng);
            let ticks = i64::try_from(rng.below(900)).unwrap();
            let mut stepped = start.clone();
            for _ in 0..ticks {
                stepped.step(&rates);
            }
            let mut fast = start.clone();
            fast.pass(&rates, ticks);
            let read = |planet: &Planet| -> Vec<i64> { Good::ALL.iter().map(|good| planet.stock_of(*good)).collect() };
            assert_eq!(read(&fast), read(&stepped), "case {case}, {ticks} ticks");
        }
    }

    #[test]
    fn a_long_run_takes_few_steps() {
        let rates = rates();
        let mut planet = world();
        planet.facilities.insert(Facility::AdamantDrill, 1);
        planet.facilities.insert(Facility::SunCathedral, 1);
        assert_eq!(planet.pass(&rates, 30_000), 2, "fill to the brim, then rest");
        assert_eq!(planet.stock_of(Good::Adamant), 60_000);
        let mut eaten = world();
        eaten.stock.insert(Good::Food, 3000);
        eaten.wants.insert(Good::Food, 3);
        assert_eq!(eaten.pass(&rates, 1000), 1, "eat down to nothing in one stretch");
        assert_eq!(eaten.stock_of(Good::Food), 0);
        assert_eq!(eaten.pass(&rates, 1000), 1, "nothing left, nothing changes");
        let mut chain = world();
        chain.facilities.insert(Facility::AdamantDrill, 3);
        chain.facilities.insert(Facility::SunCathedral, 3);
        chain.workshops = vec![Good::Steel];
        assert!(chain.pass(&rates, 31_536_000) < 10, "a year in a few steps");
        assert_eq!(chain.stock_of(Good::Adamant), 60_000);
        assert_eq!(chain.stock_of(Good::Steel), 20_000);
    }

    #[test]
    fn exactly_enough_holds_nothing_back() {
        let mut rates = rates();
        let mut planet = world();
        planet.facilities.insert(Facility::PromethiumRefinery, 5);
        planet.facilities.insert(Facility::SunCathedral, 5);
        planet.stock.insert(Good::Promethium, 59_995);
        planet.workshops = vec![Good::Steel];
        planet.stock.insert(Good::Adamant, 2);
        planet.stock.insert(Good::Steel, 19_999);
        planet.wants.insert(Good::Steel, 20_000);
        rates.workshop_input = 2;
        let tick = planet.step(&rates);
        assert_eq!(planet.stock_of(Good::Promethium), 60_000);
        assert_eq!(planet.stock_of(Good::Adamant), 0);
        assert_eq!(tick.made.get(&Good::Steel), Some(&1));
        assert!(tick.limited.is_empty(), "{:?}", tick.limited);
        planet.stock.insert(Good::Adamant, 3);
        planet.stock.insert(Good::Steel, 0);
        planet.workshops = vec![Good::Steel, Good::Steel];
        let short = planet.step(&rates);
        assert_eq!(
            short.made.get(&Good::Steel),
            Some(&1),
            "3 Adamant make one plate at 2 each"
        );
        assert_eq!(planet.stock_of(Good::Adamant), 1);
    }
}
