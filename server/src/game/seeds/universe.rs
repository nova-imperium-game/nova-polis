//! The scenarios of the worlds: the realm of the study (Aurelia, Kestrel,
//! Nox) in the situation of each scenario. The worlds are test data in
//! `server/seeds/universe.json`, not numbers of the game.

use std::collections::BTreeMap;

use polis_core::universe::{Facility, Good, PER_MILLE, PlanetKind};
use polis_core::{Place, PlayerId, World};
use serde::Deserialize;

use super::Seed;

/// The scenarios of the worlds.
pub const SCENARIOS: &[&str] = &[
    "mine-ausbauen",
    "energie",
    "ware-fehlt",
    "werkstatt-bauen",
    "lager-voll",
];

/// The worlds of the scenarios, by scenario.
const DATA: &str = include_str!("../../../seeds/universe.json");

/// One world of a scenario.
#[derive(Clone, Debug, Deserialize)]
pub struct WorldSpec {
    /// The name.
    pub name: String,
    /// Whether it is the capital (the world the realm was founded on).
    #[serde(default)]
    pub capital: bool,
    /// The kind.
    pub kind: PlanetKind,
    /// The workshop slots.
    pub slots: i64,
    /// The stock.
    #[serde(default)]
    pub stock: BTreeMap<Good, i64>,
    /// The facilities by level.
    #[serde(default)]
    pub facilities: BTreeMap<Facility, i64>,
    /// The workshops.
    #[serde(default)]
    pub workshops: Vec<Good>,
    /// What the people want per tick.
    #[serde(default)]
    pub wants: BTreeMap<Good, i64>,
}

/// The worlds of `scenario`.
///
/// # Errors
///
/// Fails when the data file does not read or lacks the scenario.
pub fn worlds(scenario: &str) -> laravel::Result<Vec<WorldSpec>> {
    let mut scenarios: BTreeMap<String, serde_json::Value> = serde_json::from_str(DATA)?;
    let entry = scenarios
        .remove(scenario)
        .ok_or_else(|| laravel::Error::msg(format!("no worlds for {scenario}")))?;
    Ok(serde_json::from_value(entry)?)
}

/// Gives `player` the worlds of `specs`: the capital keeps its place, every
/// other world is the free world nearest to it.
pub fn furnish(world: &mut World, player: PlayerId, specs: &[WorldSpec]) {
    let Some(capital) = world.players.get(&player).and_then(|seat| seat.capital) else {
        return;
    };
    for spec in specs {
        let place = if spec.capital {
            Some(capital)
        } else {
            nearest_free(world, capital)
        };
        let Some(place) = place else {
            return;
        };
        world.universe.grant(place, Some(player));
        if let Some(planet) = world.universe.planets.get_mut(&place) {
            planet.name.clone_from(&spec.name);
            planet.kind = spec.kind;
            planet.slots = spec.slots;
            planet.stock.clone_from(&spec.stock);
            planet.facilities.clone_from(&spec.facilities);
            planet.workshops.clone_from(&spec.workshops);
            planet.wants.clone_from(&spec.wants);
            // The numbers of the scenarios are counted without a star's plus or minus.
            planet.star_energy_permille = PER_MILLE;
            planet.star_mine_permille = PER_MILLE;
        }
        // No belt under the worlds of a scenario; the scenario of the belts sets its own.
        if let Some(entry) = world.universe.sky.get_mut(&place.system_ref()) {
            entry.belt = false;
        }
    }
}

fn nearest_free(world: &World, capital: Place) -> Option<Place> {
    let centre = world.universe.systems.get(&capital.system_ref()).copied()?;
    world
        .universe
        .planets
        .iter()
        .filter(|(place, planet)| planet.owner.is_none() && place.galaxy == capital.galaxy)
        .min_by_key(|(place, _)| {
            world
                .universe
                .systems
                .get(&place.system_ref())
                .map_or(i64::MAX, |star| {
                    let (east, south) = (star.east - centre.east, star.south - centre.south);
                    east.saturating_mul(east).saturating_add(south.saturating_mul(south))
                })
        })
        .map(|(place, _)| *place)
}

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let specs = worlds(scenario)?;
    let player = seed.player;
    seed.edit(move |world| furnish(world, player, &specs)).await
}

#[cfg(test)]
mod tests {
    use polis_core::{Command, GameMs, Settings};

    use super::*;

    #[test]
    fn every_scenario_has_its_worlds() {
        for scenario in SCENARIOS {
            let specs = worlds(scenario).unwrap();
            assert_eq!(specs.iter().filter(|spec| spec.capital).count(), 1, "{scenario}");
            assert!(specs.iter().any(|spec| spec.name == "Aurelia"), "{scenario}");
        }
        assert!(worlds("gibt-es-nicht").is_err());
    }

    #[test]
    fn the_realm_of_the_study_lies_together() {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        furnish(&mut world, PlayerId(1), &worlds("lager-voll").unwrap());
        let names: Vec<String> = world
            .universe
            .worlds_of(PlayerId(1))
            .map(|(_, planet)| planet.name.clone())
            .collect();
        assert_eq!(names.len(), 3);
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        assert_eq!(world.universe.planets[&capital].name, "Aurelia");
        let kestrel = world.universe.by_handle(PlayerId(1), "kes").unwrap();
        assert_eq!(kestrel.galaxy, capital.galaxy);
        assert_eq!(world.universe.planets[&kestrel].stock_of(Good::Promethium), 58_800);
        assert!(world.universe.by_handle(PlayerId(1), "nox").is_some());
        furnish(&mut world, PlayerId(9), &worlds("lager-voll").unwrap());
        assert_eq!(world.universe.worlds_of(PlayerId(9)).count(), 0, "no seat, no worlds");
    }
}
