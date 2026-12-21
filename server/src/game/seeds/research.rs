//! The scenarios of research: the realm of the study with what it has
//! researched and what stands in its sky. The data are test data in
//! `server/seeds/research.json`, not numbers of the game.

use std::collections::BTreeMap;

use polis_core::research::{Blight, Group, Swarm, Tech};
use polis_core::universe::{Good, Planet, PlanetKind};
use polis_core::{Command, Place, PlayerId, World};
use serde::Deserialize;

use super::Seed;
use super::universe::{furnish, worlds};

/// The scenarios of research.
pub const SCENARIOS: &[&str] = &[
    "forschung",
    "astronomie",
    "dyson-freigabe",
    "astrophagen",
    "schieber-universum",
    "erster-schritt",
    "runde-und-zeit",
    "freunde",
    "schwarm-anteil",
    "kommunikation-gesperrt",
];

const DATA: &str = include_str!("../../../seeds/research.json");

/// Another realm with a world in the player's system.
#[derive(Clone, Debug, Deserialize)]
struct Neighbour {
    realm: String,
    world: String,
}

/// Another realm with a swarm around its own sun.
#[derive(Clone, Debug, Deserialize)]
struct RivalSwarm {
    realm: String,
    level: i64,
}

/// The situation of one scenario.
#[derive(Clone, Debug, Default, Deserialize)]
struct Situation {
    /// The worlds of the realm, by scenario of `universe.json`.
    #[serde(default)]
    worlds: Option<String>,
    #[serde(default)]
    done: Vec<String>,
    #[serde(default)]
    astronomy: i64,
    #[serde(default)]
    goal: Option<String>,
    #[serde(default)]
    swarm: Option<i64>,
    #[serde(default)]
    stock: BTreeMap<Good, i64>,
    #[serde(default)]
    neighbour: Option<Neighbour>,
    #[serde(default)]
    blight: bool,
    #[serde(default)]
    rival_swarm: Option<RivalSwarm>,
    /// The neighbour has named the player as a friend.
    #[serde(default)]
    befriended: bool,
    /// The groups the player's swarm is released to.
    #[serde(default)]
    released: Vec<String>,
    /// The neighbour's swarm of this level around the player's sun, its
    /// shares for sale.
    #[serde(default)]
    neighbour_swarm: Option<i64>,
}

fn situation(scenario: &str) -> laravel::Result<Situation> {
    let mut every: BTreeMap<String, serde_json::Value> = serde_json::from_str(DATA)?;
    let entry = every
        .remove(scenario)
        .ok_or_else(|| laravel::Error::msg(format!("no situation for {scenario}")))?;
    Ok(serde_json::from_value(entry)?)
}

fn tech(code: &str) -> laravel::Result<Tech> {
    Tech::from_code(code).ok_or_else(|| laravel::Error::msg(format!("no research {code}")))
}

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let wanted = situation(scenario)?;
    let specs = match &wanted.worlds {
        Some(name) => worlds(name)?,
        None => Vec::new(),
    };
    let done = wanted
        .done
        .iter()
        .map(String::as_str)
        .map(tech)
        .collect::<laravel::Result<Vec<_>>>()?;
    let goal = wanted.goal.as_deref().map(tech).transpose()?;
    let rival_name = wanted
        .neighbour
        .as_ref()
        .map(|neighbour| neighbour.realm.clone())
        .or_else(|| wanted.rival_swarm.as_ref().map(|rival| rival.realm.clone()));
    if let Some(name) = rival_name {
        seed.play(Command::Join { name })
            .await?
            .map_err(|refusal| laravel::Error::msg(refusal.to_string()))?;
    }
    let player = seed.player;
    seed.edit(move |world| {
        furnish(world, player, &specs);
        set_up(world, player, &wanted, done, goal);
    })
    .await?;
    // The council of the study (fixed traits), so a test that wears a seat
    // down does not depend on drawn traits.
    if scenario == "forschung" {
        Box::pin(super::politics::seed("flut-leer", seed)).await?;
    }
    Ok(())
}

fn set_up(world: &mut World, player: PlayerId, wanted: &Situation, done: Vec<Tech>, goal: Option<Tech>) {
    let Some(capital) = world.players.get(&player).and_then(|seat| seat.capital) else {
        return;
    };
    let rival = PlayerId(player.0 + 1);
    let studies = world.research.realms.entry(player).or_default();
    studies.done.extend(done);
    studies.astronomy = wanted.astronomy;
    studies.goal = goal;
    if let Some(planet) = world.universe.planets.get_mut(&capital) {
        for (good, amount) in &wanted.stock {
            planet.stock.insert(*good, *amount);
        }
    }
    let system = capital.system_ref();
    if let Some(level) = wanted.swarm {
        world.research.swarms.insert(
            system,
            Swarm {
                level,
                ..Swarm::new(player)
            },
        );
    }
    if let Some(neighbour) = &wanted.neighbour {
        let position = world
            .universe
            .planets
            .keys()
            .filter(|place| place.system_ref() == system)
            .map(|place| place.position)
            .max()
            .unwrap_or(0)
            + 1;
        let place = Place {
            galaxy: system.galaxy,
            system: system.system,
            position,
        };
        world.universe.planets.insert(
            place,
            Planet::unclaimed(neighbour.world.clone(), PlanetKind::Normal, 0, 0),
        );
        world.universe.grant(place, Some(rival));
    }
    if wanted.befriended {
        world.friends.named.entry(rival).or_default().insert(player);
    }
    if let Some(swarm) = world.research.swarms.get_mut(&system) {
        for code in &wanted.released {
            if let Some(group) = Group::from_code(code) {
                swarm.set_share(group, true);
            }
        }
    }
    if let Some(level) = wanted.neighbour_swarm {
        world.research.swarms.insert(
            system,
            Swarm {
                level,
                sale: true,
                ..Swarm::new(rival)
            },
        );
    }
    if wanted.blight {
        world.research.struck = true;
        world.research.blights.insert(system, Blight::new(world.settled));
    }
    if let Some(swarm) = &wanted.rival_swarm
        && let Some(home) = world.players.get(&rival).and_then(|seat| seat.capital)
    {
        world.research.swarms.insert(
            home.system_ref(),
            Swarm {
                level: swarm.level,
                ..Swarm::new(rival)
            },
        );
        world.universe.reveal(player, home.system_ref());
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use polis_core::{GameMs, Settings};

    use super::*;
    use crate::game::Round;

    /// A round frozen at the start with Lea (seat 1) set up as `scenario`
    /// seeds her, for the tests of the windows.
    pub(crate) fn round_of(scenario: &str) -> Round {
        let settings = Settings::defaults();
        let wanted = situation(scenario).unwrap();
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        let rival = wanted
            .neighbour
            .as_ref()
            .map(|neighbour| neighbour.realm.clone())
            .or_else(|| wanted.rival_swarm.as_ref().map(|swarm| swarm.realm.clone()));
        for name in std::iter::once("Lea".to_owned()).chain(rival) {
            round
                .world
                .apply(&settings, GameMs(0), &Command::Join { name })
                .unwrap();
        }
        let specs = wanted
            .worlds
            .as_deref()
            .map_or_else(Vec::new, |name| worlds(name).unwrap());
        furnish(&mut round.world, PlayerId(1), &specs);
        let done = wanted.done.iter().map(|code| tech(code).unwrap()).collect();
        let goal = wanted.goal.as_deref().map(|code| tech(code).unwrap());
        set_up(&mut round.world, PlayerId(1), &wanted, done, goal);
        round
    }

    #[test]
    fn every_scenario_has_its_situation_and_its_research_exists() {
        for scenario in SCENARIOS {
            let wanted = situation(scenario).unwrap();
            for code in &wanted.done {
                assert!(Tech::from_code(code).is_some(), "{scenario}: {code}");
            }
        }
        assert!(situation("gibt-es-nicht").is_err());
    }

    #[test]
    fn the_neighbour_stands_in_the_shadow_of_the_swarm() {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Lea", "Kaltmark"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let wanted = situation("dyson-freigabe").unwrap();
        set_up(&mut world, PlayerId(1), &wanted, vec![Tech::DysonSwarm], None);
        world.advance(&settings, GameMs(1));
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let brandstatt = world
            .universe
            .planets
            .iter()
            .find(|(_, planet)| planet.name == "Brandstatt")
            .map(|(place, planet)| (*place, planet.clone()))
            .unwrap();
        assert_eq!(brandstatt.0.system_ref(), capital.system_ref());
        assert_eq!(brandstatt.1.owner, Some(PlayerId(2)));
        assert!(brandstatt.1.light_permille < 1000);
        assert!(world.universe.planets[&capital].light_permille > 1000);
    }
}
