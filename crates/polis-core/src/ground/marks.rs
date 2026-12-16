//! The fronts of the ground war on the map (okf/features/ground-war.md): one
//! mark `front` for every world where the viewer fights or is attacked, in
//! the system of the world on the orbit of the world, a little ahead of it
//! (`ground.front_mark_turn_permille`), so both stay targets of their own.

use polis_config::{GameMs, Param, Settings};

use crate::chart::{ChartObject, Kind, orbit_of};
use crate::universe::{PER_MILLE, Place};
use crate::world::{PlayerId, World};

/// The kind of the mark of a front (`data-ziel="front:<g:s:p>:front"`).
pub const FRONT: &str = "front";

/// The path of the mark of the front on `place`.
#[must_use]
pub fn path_of(place: Place) -> String {
    format!("{place}:{FRONT}")
}

/// The world of the mark of a front, from its path.
#[must_use]
pub fn place_of(path: &str) -> Option<Place> {
    path.strip_suffix(FRONT)?.strip_suffix(':')?.parse().ok()
}

/// The fronts `viewer` takes part in, as marks of the map.
#[must_use]
pub fn fronts(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
    let Some(player) = viewer else {
        return Vec::new();
    };
    let radius = settings.value(Param::ChartPlanetRadius, moment);
    let ahead = settings.value(Param::GroundFrontMarkTurnPermille, moment);
    world
        .ground
        .fronts
        .iter()
        .filter_map(|(place, front)| {
            let planet = world.universe.planets.get(place)?;
            let lord = planet.owner == Some(player);
            let fighting = world
                .ground
                .on_field(*place)
                .any(|(_, troops, _)| troops.owner == Some(player));
            if !(lord || fighting) {
                return None;
            }
            let system = world.universe.systems.get(&place.system_ref())?;
            Some(ChartObject {
                kind: Kind::Mark(FRONT.to_owned()),
                path: path_of(*place),
                parent: Some(place.system_ref().to_string()),
                pos_x: system.east,
                pos_y: system.south,
                radius,
                extent: radius,
                orbit: orbit_of(settings, moment, place.position),
                angle_step: (planet.turn_permille + ahead).rem_euclid(PER_MILLE),
                name: format!("Feldzug um {}, Zug {}", planet.name, front.turn),
                owned: lord,
                known: true,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::chart;
    use crate::ground::{Armour, ArmyId, DesignId, Gear, GroundOrder, TroopClass, Weapon};
    use crate::universe::Good;
    use crate::world::Command;

    const LEA: PlayerId = PlayerId(1);
    const TOM: PlayerId = PlayerId(2);

    /// Lea lands one regiment on the nearest foreign world; Tom holds it when `lord`.
    fn landed(lord: bool) -> (World, Settings, crate::Place) {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Lea", "Tom"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let capital = world.players[&LEA].capital.unwrap();
        let stock = &mut world.universe.planets.get_mut(&capital).unwrap().stock;
        stock.insert(Good::Adamant, 1_000_000);
        stock.insert(Good::Psikristall, 1_000_000);
        let target = world.landing_targets(LEA)[0];
        if lord {
            world.universe.grant(target, Some(TOM));
            world.universe.reveal(TOM, target.system_ref());
        }
        let orders = [
            GroundOrder::Design {
                player: LEA,
                name: "Linie".to_owned(),
                class: TroopClass::Infantry,
                weapon: Weapon::Standard,
                armour: Armour::Standard,
                gear: Gear::Banner,
            },
            GroundOrder::Raise {
                player: LEA,
                world: capital,
                design: DesignId(1),
                army: None,
            },
            GroundOrder::Land {
                player: LEA,
                army: ArmyId(1),
                target,
            },
        ];
        for order in orders {
            world.apply(&settings, GameMs(0), &Command::Ground(order)).unwrap();
        }
        (world, settings, target)
    }

    #[test]
    fn the_attacker_sees_the_front_on_the_orbit_of_the_world() {
        let (world, settings, target) = landed(false);
        let marks = fronts(&world, &settings, GameMs(0), Some(LEA));
        assert_eq!(marks.len(), 1);
        let mark = &marks[0];
        let map = chart(&world, &settings, GameMs(0), Some(LEA));
        let planet = map
            .objects
            .iter()
            .find(|object| object.kind == Kind::Planet && object.path == target.to_string())
            .unwrap();
        assert_eq!(mark.kind, Kind::Mark("front".to_owned()));
        assert_eq!(mark.path, format!("{}:front", planet.path));
        assert_eq!(place_of(&mark.path), Some(target));
        assert_eq!(mark.parent, planet.parent);
        assert_eq!(
            (mark.pos_x, mark.pos_y, mark.orbit, mark.radius, mark.extent),
            (planet.pos_x, planet.pos_y, planet.orbit, planet.radius, planet.extent)
        );
        assert_eq!(
            mark.angle_step,
            (planet.angle_step + 60) % 1000,
            "a little ahead on the orbit"
        );
        assert_eq!(mark.name, format!("Feldzug um {}, Zug 1", planet.name));
        assert!(!mark.owned && mark.known);
        assert!(map.objects.contains(mark), "the register hangs the fronts onto the map");
        assert_eq!(
            fronts(&world, &settings, GameMs(0), Some(TOM)).len(),
            0,
            "not Tom's war"
        );
        assert_eq!(fronts(&world, &settings, GameMs(0), None).len(), 0);
    }

    #[test]
    fn the_lord_sees_the_front_on_the_own_world() {
        let (world, settings, target) = landed(true);
        let marks = fronts(&world, &settings, GameMs(0), Some(TOM));
        assert_eq!(marks.len(), 1);
        assert_eq!(marks[0].path, path_of(target));
        assert!(marks[0].owned);
        assert!(!fronts(&world, &settings, GameMs(0), Some(LEA))[0].owned);
    }

    #[test]
    fn the_path_of_a_mark_names_its_world() {
        let place = crate::Place {
            galaxy: 1,
            system: 2,
            position: 3,
        };
        assert_eq!(path_of(place), "1:2:3:front");
        assert_eq!(place_of("1:2:3:front"), Some(place));
        assert_eq!(place_of("1:2:3"), None);
        assert_eq!(place_of("1:2:3front"), None);
        assert_eq!(place_of("x:front"), None);
    }

    #[test]
    fn the_mark_turns_round_past_the_full_turn() {
        let (mut world, settings, target) = landed(false);
        world.universe.planets.get_mut(&target).unwrap().turn_permille = 980;
        assert_eq!(fronts(&world, &settings, GameMs(0), Some(LEA))[0].angle_step, 40);
    }
}
