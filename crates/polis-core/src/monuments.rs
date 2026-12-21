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

/// The art of the mark of an asteroid belt; its path is the system `<g>:<s>`
/// (§12, E/v3-politics/6, belts part 2).
pub const BELT_ART: &str = "gurtel";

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

/// The asteroid belts `viewer` sees, as targets beside their stars: every
/// belt of a system it knows ([`crate::universe::Universe::knows`]) and every
/// belt it holds; named „Asteroidengürtel“, `owned` when the viewer holds
/// the claim.
#[must_use]
pub fn belt_marks(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
    let Some(player) = viewer else {
        return Vec::new();
    };
    let radius = settings.value(Param::SkyBeltMapRadius, moment);
    let offset = settings.value(Param::SkyBeltMarkOffset, moment);
    world
        .universe
        .sky
        .iter()
        .filter(|(_, entry)| entry.belt)
        .filter(|(system, _)| {
            world.universe.belt_claims.get(*system) == Some(&player) || world.universe.knows(player, **system)
        })
        .filter_map(|(system, _)| {
            let star = world.universe.systems.get(system)?;
            Some(ChartObject {
                kind: Kind::Mark(BELT_ART.to_owned()),
                path: system.to_string(),
                parent: Some(system.to_string()),
                pos_x: star.east,
                pos_y: star.south.saturating_add(offset),
                radius,
                extent: radius,
                orbit: 0,
                angle_step: 0,
                name: "Asteroidengürtel".to_owned(),
                owned: world.universe.belt_claims.get(system) == Some(&player),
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

    // Belts part 2 (red until built): a belt is a target `gurtel` beside
    // its star for whoever knows the system or holds the belt.

    use crate::universe::{StarKind, SystemSky};

    /// [`shared_star`] with an asteroid belt at Lea's capital.
    fn belted_star() -> (World, Settings, SystemRef) {
        let (mut world, settings, capital, _) = shared_star();
        world.research.swarms.clear();
        let system = capital.system_ref();
        for entry in world.universe.sky.values_mut() {
            entry.belt = false;
        }
        world.universe.sky.insert(
            system,
            SystemSky {
                kind: StarKind::YellowDwarf,
                belt: true,
            },
        );
        (world, settings, system)
    }

    fn belts_seen(world: &World, settings: &Settings, viewer: Option<PlayerId>) -> Vec<ChartObject> {
        belt_marks(world, settings, GameMs(0), viewer)
    }

    #[test]
    fn a_known_belt_is_a_target_beside_its_star() {
        let (world, settings, system) = belted_star();
        let marks = belts_seen(&world, &settings, Some(PlayerId(1)));
        assert_eq!(marks.len(), 1, "{marks:?}");
        let mark = &marks[0];
        assert_eq!(mark.kind, Kind::Mark(BELT_ART.to_owned()));
        assert_eq!(mark.path, system.to_string());
        assert_eq!(mark.parent, Some(system.to_string()));
        assert_eq!(mark.name, "Asteroidengürtel");
        assert!(mark.known);
        assert!(!mark.owned, "nobody holds it yet");
        assert!(mark.radius > 0);
        let star = &world.universe.systems[&system];
        assert_ne!(
            (mark.pos_x, mark.pos_y),
            (star.east, star.south),
            "beside the star, so a click picks the belt and not the star"
        );
        assert_eq!(belts_seen(&world, &settings, None).len(), 0, "no viewer");
    }

    #[test]
    fn a_belt_in_the_fog_is_not_shown() {
        let (mut world, settings, system) = belted_star();
        let mira = PlayerId(1 + 1);
        world.universe.knowledge.entry(mira).or_default().remove(&system);
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        world.universe.grant(
            Place {
                position: 98,
                ..capital
            },
            None,
        );
        assert_eq!(belts_seen(&world, &settings, Some(mira)).len(), 0);
        world.universe.knowledge.entry(mira).or_default().insert(system);
        assert_eq!(belts_seen(&world, &settings, Some(mira)).len(), 1);
        world.universe.sky.get_mut(&system).unwrap().belt = false;
        assert!(
            belts_seen(&world, &settings, Some(PlayerId(1))).is_empty(),
            "no belt, no mark"
        );
    }

    #[test]
    fn the_holder_owns_the_mark_and_always_sees_it() {
        let (mut world, settings, system) = belted_star();
        world.universe.belt_claims.insert(system, PlayerId(1));
        let lea = belts_seen(&world, &settings, Some(PlayerId(1)));
        assert_eq!(lea.len(), 1);
        assert!(lea[0].owned);
        let mira = PlayerId(1 + 1);
        world.universe.knowledge.entry(mira).or_default().insert(system);
        let seen = belts_seen(&world, &settings, Some(mira));
        assert_eq!(seen.len(), 1);
        assert!(!seen[0].owned, "Mira does not hold it");
        world.universe.knowledge.entry(PlayerId(1)).or_default().remove(&system);
        assert_eq!(
            belts_seen(&world, &settings, Some(PlayerId(1))).len(),
            1,
            "the holder sees it"
        );
    }

    #[test]
    fn the_map_carries_the_belt() {
        let (world, settings, system) = belted_star();
        let map = crate::chart::chart(&world, &settings, GameMs(0), Some(PlayerId(1)));
        assert!(
            map.objects
                .iter()
                .any(|object| object.kind == Kind::Mark(BELT_ART.to_owned()) && object.path == system.to_string())
        );
    }
}
