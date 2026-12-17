//! The scenarios of politics: the realm of the study (Aurelia, Kestrel, Nox,
//! Golgatha, Vesper) with the mood, forms, demands, uprisings, laws and
//! sectors of each scenario. The data are test data in
//! `server/seeds/politics.json`, not numbers of the game.

use std::collections::BTreeMap;

use laravel::time::SignedDuration;
use polis_core::politics::{self, Advisor, Enactment, Focus, Form, Law, Sector, Situation, Trait};
use polis_core::universe::Facility;
use polis_core::{GameMs, Param, Place, PlayerId, Settings, World};
use serde::Deserialize;

use super::Seed;
use super::universe::{WorldSpec, furnish};
use crate::game;

/// The scenarios of politics.
pub const SCENARIOS: &[&str] = &[
    "aufstand",
    "forderung",
    "gesetzesflut",
    "gesetz-verwaltung",
    "rat",
    "sektor-statthalter",
    "herrschersitz",
    "fest",
    "reich-vergleich",
    "meldungen",
    "schieber-spaeter",
    "schieber-liste",
    "schieber-handy",
    "hunderte-welten",
];

/// The data of every scenario.
const DATA: &str = include_str!("../../../seeds/politics.json");

/// The file of the scenarios.
#[derive(Clone, Debug, Deserialize)]
struct Data {
    realm: Vec<WorldSpec>,
    people: BTreeMap<String, i64>,
    traits: BTreeMap<String, Vec<Trait>>,
    scenarios: BTreeMap<String, Scenario>,
}

/// One scenario.
#[derive(Clone, Debug, Default, Deserialize)]
struct Scenario {
    #[serde(default)]
    worlds: BTreeMap<String, Politics>,
    #[serde(default)]
    laws: BTreeMap<String, usize>,
    #[serde(default)]
    sectors: Vec<SectorSpec>,
    /// A realm of hundreds of worlds, cut into sectors by the seed.
    hundreds: Option<Hundreds>,
}

/// A realm of hundreds of worlds (Kat/L-16): the seat, `loose` worlds outside
/// every sector, the rest in sectors of the largest size the numbers allow,
/// every governor with a free hand. Every world but the seat lies at `mood`
/// (under the line of demands); the loose worlds have a demand and the first
/// world of the first sector an uprising: the exceptions.
#[derive(Clone, Copy, Debug, Deserialize)]
struct Hundreds {
    worlds: usize,
    loose: usize,
    mood: i64,
    demand_hours: i64,
    uprising_hours: i64,
    strength: i64,
}

/// The politics of one world in a scenario.
#[derive(Clone, Debug, Default, Deserialize)]
struct Politics {
    form: Option<String>,
    mood: Option<i64>,
    demand_hours: Option<i64>,
    uprising_hours: Option<i64>,
    #[serde(default)]
    strength: i64,
    #[serde(default)]
    garrison: i64,
    #[serde(default)]
    facilities: BTreeMap<Facility, i64>,
}

/// A sector of a scenario.
#[derive(Clone, Debug, Deserialize)]
struct SectorSpec {
    name: String,
    worlds: Vec<String>,
}

fn data() -> laravel::Result<Data> {
    Ok(serde_json::from_str(DATA)?)
}

fn hours(count: i64) -> i64 {
    i64::try_from(SignedDuration::from_hours(count).as_millis()).unwrap_or(i64::MAX)
}

fn by_name(world: &World, player: PlayerId, name: &str) -> Option<Place> {
    world
        .universe
        .worlds_of(player)
        .find(|(_, planet)| planet.name == name)
        .map(|(place, _)| *place)
}

/// Sets the mood of `place` to `target` through its base.
pub(crate) fn tune(world: &mut World, settings: &Settings, moment: GameMs, place: Place, target: i64) {
    let current = politics::mood(world, settings, moment, place);
    let entry = world.politics.make_mut().worlds.entry(place).or_default();
    let base = entry
        .base
        .unwrap_or_else(|| settings.value(Param::PoliticsBaseMood, moment));
    entry.base = Some(base + target - current);
}

/// Builds the politics of `scenario` into `world`.
fn shape(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId, data: &Data, scenario: &Scenario) {
    if let Some(hundreds) = scenario.hundreds {
        found_hundreds(world, settings, moment, player, hundreds);
        return;
    }
    furnish(world, player, &data.realm);
    for (name, people) in &data.people {
        if let Some(place) = by_name(world, player, name) {
            world.politics.make_mut().worlds.entry(place).or_default().people = *people;
        }
    }
    for (name, traits) in &data.traits {
        if let Some(place) = by_name(world, player, name) {
            world
                .politics
                .make_mut()
                .worlds
                .entry(place)
                .or_default()
                .traits
                .clone_from(traits);
        }
    }
    for (code, option) in &scenario.laws {
        if let Some(statute) = Law::from_code(code) {
            let entry = world.politics.make_mut().realms.entry(player).or_default();
            entry.laws.insert(statute, *option);
            entry.enacted.push(Enactment {
                statute,
                option: *option,
                moment,
                cost: 0,
                repeal: false,
            });
        }
    }
    for (name, spec) in &scenario.worlds {
        let Some(place) = by_name(world, player, name) else {
            continue;
        };
        if let Some(planet) = world.universe.planets.get_mut(&place) {
            planet.facilities.extend(spec.facilities.clone());
        }
        let entry = world.politics.make_mut().worlds.entry(place).or_default();
        if let Some(form) = spec.form.as_deref().and_then(Form::from_code) {
            entry.form = form;
        }
        entry.garrison = spec.garrison;
        entry.situation = match (spec.demand_hours, spec.uprising_hours) {
            (_, Some(count)) => Some(Situation::Uprising {
                since: moment,
                deadline: GameMs(moment.0 + hours(count)),
                strength: spec.strength,
            }),
            (Some(count), None) => Some(Situation::Demand {
                since: moment,
                deadline: GameMs(moment.0 + hours(count)),
            }),
            (None, None) => None,
        };
    }
    for spec in &scenario.sectors {
        let worlds: Vec<Place> = spec
            .worlds
            .iter()
            .filter_map(|name| by_name(world, player, name))
            .collect();
        let loyalty = settings.value(Param::PoliticsLoyaltyStart, moment);
        let seed = u64::try_from(world.politics.worlds.len()).unwrap_or(0);
        world
            .politics
            .make_mut()
            .realms
            .entry(player)
            .or_default()
            .sectors
            .push(Sector {
                name: spec.name.clone(),
                worlds,
                governor: Some(Advisor::governor(seed, loyalty, moment)),
                focus: Focus::default(),
                free_hand: false,
            });
    }
    for (name, spec) in &scenario.worlds {
        if let (Some(place), Some(target)) = (by_name(world, player, name), spec.mood) {
            tune(world, settings, moment, place, target);
        }
    }
}

/// Gives `player` a realm of hundreds of worlds (see [`Hundreds`]).
fn found_hundreds(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId, spec: Hundreds) {
    let free: Vec<Place> = world
        .universe
        .planets
        .iter()
        .filter(|(_, planet)| planet.owner.is_none())
        .map(|(place, _)| *place)
        .take(spec.worlds.saturating_sub(1))
        .collect();
    for place in &free {
        world.universe.grant(*place, Some(player));
    }
    let (outside, inside) = free.split_at(spec.loose.min(free.len()));
    let size = usize::try_from(settings.value(Param::PoliticsSectorMaxWorlds, moment))
        .unwrap_or(1)
        .max(1);
    let loyalty = settings.value(Param::PoliticsLoyaltyStart, moment);
    for (index, chunk) in inside.chunks(size).enumerate() {
        world
            .politics
            .make_mut()
            .realms
            .entry(player)
            .or_default()
            .sectors
            .push(Sector {
                name: format!("Sektor {}", index + 1),
                worlds: chunk.to_vec(),
                governor: Some(Advisor::governor(u64::try_from(index).unwrap_or(0), loyalty, moment)),
                focus: Focus::default(),
                free_hand: true,
            });
    }
    for place in &free {
        tune(world, settings, moment, *place, spec.mood);
    }
    for place in outside {
        world.politics.make_mut().worlds.entry(*place).or_default().situation = Some(Situation::Demand {
            since: moment,
            deadline: GameMs(moment.0 + hours(spec.demand_hours)),
        });
    }
    if let Some(place) = inside.first() {
        world.politics.make_mut().worlds.entry(*place).or_default().situation = Some(Situation::Uprising {
            since: moment,
            deadline: GameMs(moment.0 + hours(spec.uprising_hours)),
            strength: spec.strength,
        });
    }
}

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let data = data()?;
    let spec = data
        .scenarios
        .get(scenario)
        .cloned()
        .ok_or_else(|| laravel::Error::msg(format!("no politics for {scenario}")))?;
    let round = game::load(seed.round).await?;
    let settings = round.settings.clone();
    let moment = round.game_time();
    let player = seed.player;
    seed.edit(move |world| shape(world, &settings, moment, player, &data, &spec))
        .await
}

/// A round for the tests of the windows, seeded with `scenario`.
#[cfg(test)]
#[must_use]
pub fn round_for_tests(scenario: &str) -> crate::game::Round {
    let mut round = crate::game::Round::for_tests();
    round.clock.frozen = Some(GameMs(0));
    round
        .world
        .apply(
            &round.settings,
            GameMs(0),
            &polis_core::Command::Join { name: "Lea".to_owned() },
        )
        .unwrap_or_default();
    if let Ok(data) = data()
        && let Some(spec) = data.scenarios.get(scenario).cloned()
    {
        let settings = round.settings.clone();
        shape(&mut round.world, &settings, GameMs(0), PlayerId(1), &data, &spec);
    }
    round
}

#[cfg(test)]
mod tests {
    use polis_core::Command;
    use polis_core::politics::Office;
    use polis_core::politics::orders::{self, Proposed};

    use super::*;

    fn seeded(scenario: &str) -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let data = data().unwrap();
        let spec = data.scenarios[scenario].clone();
        shape(&mut world, &settings, GameMs(0), PlayerId(1), &data, &spec);
        (world, settings)
    }

    fn place(world: &World, name: &str) -> Place {
        by_name(world, PlayerId(1), name).unwrap()
    }

    #[test]
    fn every_scenario_has_its_politics() {
        let data = data().unwrap();
        for scenario in SCENARIOS {
            assert!(data.scenarios.contains_key(*scenario), "{scenario}");
        }
    }

    #[test]
    fn golgatha_demands_with_a_mood_of_38() {
        let (world, settings) = seeded("forderung");
        let golgatha = place(&world, "Golgatha");
        assert_eq!(politics::mood(&world, &settings, GameMs(0), golgatha), 38);
        assert!(matches!(
            politics::polity(&world, golgatha).situation,
            Some(Situation::Demand { .. })
        ));
        assert_eq!(world.universe.worlds_of(PlayerId(1)).count(), 5);
    }

    #[test]
    fn the_treasurer_proposes_in_the_council() {
        let (world, settings) = seeded("rat");
        let proposal = orders::proposal(&world, &settings, GameMs(0), PlayerId(1), Office::Treasurer).unwrap();
        assert_eq!(proposal.kind, Proposed::Cathedral);
    }

    #[test]
    fn the_sector_is_overloaded_and_the_seat_can_move() {
        let (world, settings) = seeded("sektor-statthalter");
        let golgatha = place(&world, "Golgatha");
        assert!(politics::overload_of(&world, &settings, GameMs(0), PlayerId(1), golgatha).unwrap() > 0);
        let (world, settings) = seeded("herrschersitz");
        let aurelia = place(&world, "Aurelia");
        let price = orders::seat_price(&settings, GameMs(0));
        assert!(world.universe.planets[&aurelia].affords(price));
    }

    #[test]
    fn hundreds_of_worlds_have_four_exceptions() {
        let (world, settings) = seeded("hunderte-welten");
        let owned: Vec<Place> = world.universe.worlds_of(PlayerId(1)).map(|(place, _)| *place).collect();
        assert_eq!(owned.len(), 300);
        let names: std::collections::BTreeSet<_> =
            world.universe.worlds_of(PlayerId(1)).map(|(_, p)| &p.name).collect();
        assert_eq!(names.len(), 300);
        let realm = politics::realm(&world, PlayerId(1));
        assert_eq!(realm.sectors.len(), 6);
        assert!(
            realm
                .sectors
                .iter()
                .all(|sector| sector.free_hand && sector.governor.is_some())
        );
        assert_eq!(
            realm.sectors.iter().map(|sector| sector.worlds.len()).sum::<usize>(),
            296
        );
        let line = settings.value(Param::PoliticsDemandMood, GameMs(0));
        let asking: Vec<Place> = owned
            .iter()
            .copied()
            .filter(|place| politics::polity(&world, *place).situation.is_some())
            .collect();
        assert_eq!(asking.len(), 4);
        let seat = politics::seat(&world, PlayerId(1)).unwrap();
        for place in owned.iter().filter(|place| **place != seat) {
            assert!(politics::mood(&world, &settings, GameMs(0), *place) < line);
        }
        let uprisings = asking
            .iter()
            .filter(|place| {
                matches!(
                    politics::polity(&world, **place).situation,
                    Some(Situation::Uprising { .. })
                )
            })
            .count();
        assert_eq!(uprisings, 1);
    }

    #[test]
    fn the_flood_counts_two_laws_before_the_third() {
        let (world, settings) = seeded("gesetzesflut");
        let (_, count, next) = orders::flood(&world, &settings, GameMs(0), PlayerId(1));
        assert_eq!((count, next), (2, 3));
    }
}
