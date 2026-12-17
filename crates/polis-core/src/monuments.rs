//! Monuments on the map (§12, okf/features/monuments.md): a Dyson swarm is a
//! target `monument` at its star once the viewer knows the system, and says
//! where its energy goes. Building, the one swarm per star and the release
//! to guild and friends are in [`crate::research::sky`] (B8).

use polis_config::{GameMs, Param, Settings};

use crate::chart::{ChartObject, Kind};
use crate::universe::{Place, SystemRef};
use crate::world::{PlayerId, World};

/// The art of a monument's mark; its path is the system `<g>:<s>`.
pub const ART: &str = "monument";

/// What a swarm does to one owned world of its system.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Yield {
    /// The world.
    pub place: Place,
    /// Its realm.
    pub owner: PlayerId,
    /// Light in ‰ the swarm adds; less than zero in its shadow.
    pub permille: i64,
}

/// Whether `viewer` sees the swarm at `system`: its own, or a system it
/// knows; a probe that explores the system or a star chart makes it known
/// (`crate::intel`).
#[must_use]
pub fn sees(world: &World, viewer: PlayerId, system: SystemRef) -> bool {
    world
        .research
        .swarms
        .get(&system)
        .is_some_and(|swarm| swarm.level > 0 && (swarm.owner == viewer || world.universe.knows(viewer, system)))
}

/// Where the energy of the swarm at `system` goes: every owned world of the
/// system, fed or in the shadow, in the order of the places.
#[must_use]
pub fn yields(world: &World, settings: &Settings, moment: GameMs, system: SystemRef) -> Vec<Yield> {
    let Some(swarm) = world.research.swarms.get(&system) else {
        return Vec::new();
    };
    let gain = settings
        .value(Param::DysonEnergyPermille, moment)
        .saturating_mul(swarm.level);
    let shadow = settings
        .value(Param::DysonShadowPermille, moment)
        .saturating_mul(swarm.level);
    let bonds = crate::research::sky::Bonds::within(world, moment);
    world
        .universe
        .planets
        .iter()
        .filter(|(place, _)| place.system_ref() == system)
        .filter_map(|(place, planet)| {
            let owner = planet.owner?;
            let permille = if swarm.feeds(system, owner, &bonds) {
                gain
            } else {
                -shadow
            };
            Some(Yield {
                place: *place,
                owner,
                permille,
            })
        })
        .collect()
}

/// The swarms `viewer` sees, as targets at their stars.
#[must_use]
pub fn marks(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
    let Some(player) = viewer else {
        return Vec::new();
    };
    let radius = settings.value(Param::DysonMapRadius, moment);
    let offset = settings.value(Param::DysonMarkOffset, moment);
    world
        .research
        .swarms
        .iter()
        .filter(|(system, _)| sees(world, player, **system))
        .filter_map(|(system, swarm)| {
            let star = world.universe.systems.get(system)?;
            Some(ChartObject {
                kind: Kind::Mark(ART.to_owned()),
                path: system.to_string(),
                parent: Some(system.to_string()),
                pos_x: star.east.saturating_sub(offset),
                pos_y: star.south,
                radius,
                extent: radius,
                orbit: 0,
                angle_step: 0,
                name: format!("Dyson-Schwarm, Stufe {}", swarm.level),
                owned: swarm.owner == player,
                known: true,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::sky::Swarm;
    use crate::universe::PlanetKind;
    use crate::world::Command;

    const LEVEL: i64 = 2;

    /// Lea with a swarm of [`LEVEL`] at her capital, Mira with a world in
    /// the same system and an unclaimed world there.
    fn shared_star() -> (World, Settings, Place, Place) {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Lea", "Mira"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let neighbour = Place {
            position: 98,
            ..capital
        };
        let empty = Place {
            position: 99,
            ..capital
        };
        for place in [neighbour, empty] {
            world.universe.planets.insert(
                place,
                crate::Planet::unclaimed(format!("Welt {}", place.position), PlanetKind::Normal, 0, 0),
            );
        }
        world.universe.grant(neighbour, Some(PlayerId(1 + 1)));
        let mut swarm = Swarm::new(PlayerId(1));
        swarm.level = LEVEL;
        world.research.swarms.insert(capital.system_ref(), swarm);
        (world, settings, capital, neighbour)
    }

    #[test]
    fn the_owner_sees_the_swarm_at_its_star() {
        let (world, settings, capital, _) = shared_star();
        let system = capital.system_ref();
        let marks = marks(&world, &settings, GameMs(0), Some(PlayerId(1)));
        let star = &world.universe.systems[&system];
        assert_eq!(
            marks,
            vec![ChartObject {
                kind: Kind::Mark(ART.to_owned()),
                path: system.to_string(),
                parent: Some(system.to_string()),
                pos_x: star.east - settings.value(Param::DysonMarkOffset, GameMs(0)),
                pos_y: star.south,
                radius: settings.value(Param::DysonMapRadius, GameMs(0)),
                extent: settings.value(Param::DysonMapRadius, GameMs(0)),
                orbit: 0,
                angle_step: 0,
                name: "Dyson-Schwarm, Stufe 2".to_owned(),
                owned: true,
                known: true,
            }]
        );
        assert_eq!(super::marks(&world, &settings, GameMs(0), None).len(), 0, "no viewer");
    }

    #[test]
    fn others_see_it_only_in_a_system_they_know() {
        let (mut world, settings, capital, _) = shared_star();
        let system = capital.system_ref();
        let mira = PlayerId(1 + 1);
        world.universe.knowledge.entry(mira).or_default().remove(&system);
        assert!(!sees(&world, mira, system));
        assert_eq!(marks(&world, &settings, GameMs(0), Some(mira)).len(), 0);
        world.universe.knowledge.entry(mira).or_default().insert(system);
        assert!(sees(&world, mira, system));
        let marks = marks(&world, &settings, GameMs(0), Some(mira));
        assert_eq!(marks.len(), 1);
        assert!(!marks[0].owned);
    }

    #[test]
    fn a_probe_that_explores_the_system_finds_the_swarm() {
        use crate::intel::{IntelCommand, Target};
        let (mut world, settings, capital, neighbour) = shared_star();
        let system = capital.system_ref();
        let mira = PlayerId(1 + 1);
        world.universe.grant(neighbour, None);
        world.universe.knowledge.entry(mira).or_default().remove(&system);
        assert_eq!(marks(&world, &settings, GameMs(0), Some(mira)).len(), 0);
        world
            .apply(
                &settings,
                GameMs(0),
                &Command::Intel(IntelCommand::Send {
                    player: mira,
                    target: Target::System(system),
                }),
            )
            .unwrap();
        let month = 30 * 24 * 60 * 60 * 1000;
        world.advance(&settings, GameMs(month));
        assert!(sees(&world, mira, system), "the probe made the system known");
        assert_eq!(marks(&world, &settings, GameMs(month), Some(mira)).len(), 1);
    }

    #[test]
    fn a_swarm_before_its_first_level_is_not_shown() {
        let (mut world, settings, capital, _) = shared_star();
        let system = capital.system_ref();
        world.research.swarms.get_mut(&system).unwrap().level = 0;
        assert!(!sees(&world, PlayerId(1), system));
        assert_eq!(marks(&world, &settings, GameMs(0), Some(PlayerId(1))).len(), 0);
        world.research.swarms.clear();
        assert!(!sees(&world, PlayerId(1), system));
    }

    #[test]
    fn the_energy_feeds_the_owner_and_shadows_the_others() {
        let (world, settings, capital, neighbour) = shared_star();
        let gain = settings.value(Param::DysonEnergyPermille, GameMs(0)) * LEVEL;
        let shadow = settings.value(Param::DysonShadowPermille, GameMs(0)) * LEVEL;
        let mut found = yields(&world, &settings, GameMs(0), capital.system_ref());
        found.sort_by_key(|given| given.place);
        let mut wanted = vec![
            Yield {
                place: capital,
                owner: PlayerId(1),
                permille: gain,
            },
            Yield {
                place: neighbour,
                owner: PlayerId(1 + 1),
                permille: -shadow,
            },
        ];
        wanted.sort_by_key(|given| given.place);
        assert_eq!(found, wanted, "the unclaimed world gets nothing");
        let elsewhere = SystemRef {
            galaxy: capital.galaxy,
            system: capital.system + 1,
        };
        assert_eq!(yields(&world, &settings, GameMs(0), elsewhere), Vec::new());
    }

    #[test]
    fn the_map_carries_the_swarm() {
        let (world, settings, capital, _) = shared_star();
        let map = crate::chart::chart(&world, &settings, GameMs(0), Some(PlayerId(1)));
        assert!(
            map.objects
                .iter()
                .any(|object| object.kind == Kind::Mark(ART.to_owned())
                    && object.path == capital.system_ref().to_string())
        );
    }
}
