//! The targets of the fleets on the map (register `chart::MARKS`): the
//! defence ring beside every own world (`dring:<g:s:p>`) and every battle
//! the viewer can see (`battle:<g:s:p>`), beside its star, at every level of
//! the map.

use polis_config::{GameMs, Param, Settings};

use crate::chart::{ChartObject, Kind, orbit_of};
use crate::universe::PER_MILLE;
use crate::world::{PlayerId, World};

/// The art of the mark of a ring.
pub const RING: &str = "dring";
/// The art of the mark of a battle.
pub const BATTLE: &str = "battle";

/// The marks of the fleets for `viewer`; a guest sees none.
#[must_use]
pub fn marks(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
    let Some(viewer) = viewer else {
        return Vec::new();
    };
    let value = |param: Param| settings.value(param, moment);
    let universe = &world.universe;
    let mut found = Vec::new();
    for (place, planet) in universe.worlds_of(viewer) {
        let Some(star) = universe.systems.get(&place.system_ref()) else {
            continue;
        };
        found.push(ChartObject {
            kind: Kind::Mark(RING.to_owned()),
            path: place.to_string(),
            parent: Some(place.system_ref().to_string()),
            pos_x: star.east,
            pos_y: star.south,
            radius: value(Param::ChartPlanetRadius),
            extent: value(Param::ChartPlanetRadius),
            orbit: orbit_of(settings, moment, place.position),
            angle_step: (planet.turn_permille + value(Param::FleetsRingMarkTurn)).rem_euclid(PER_MILLE),
            name: format!("Verteidigungsring {}", planet.name),
            owned: false,
            known: true,
        });
    }
    for fight in world.navy.battles.values() {
        let system = fight.place.system_ref();
        let path = fight.place.to_string();
        let shown = found
            .iter()
            .any(|mark| mark.path == path && mark.kind == Kind::Mark(BATTLE.to_owned()));
        let (Some(star), true, false) = (universe.systems.get(&system), universe.knows(viewer, system), shown) else {
            continue;
        };
        let name = universe
            .planets
            .get(&fight.place)
            .map_or_else(|| fight.place.to_string(), |planet| planet.name.clone());
        found.push(ChartObject {
            kind: Kind::Mark(BATTLE.to_owned()),
            path,
            parent: None,
            pos_x: star.east.saturating_add(value(Param::FleetsBattleMarkOffset)),
            pos_y: star.south,
            radius: value(Param::ChartStarRadius),
            extent: value(Param::ChartStarRadius),
            orbit: 0,
            angle_step: 0,
            name: format!("Schlacht um {name}"),
            owned: false,
            known: true,
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::fleets::{Battle, Losses};
    use crate::world::Command;

    fn two() -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Lea", "Tom"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        (world, settings)
    }

    fn fight(world: &World, attacker: PlayerId) -> Battle {
        Battle {
            place: world.players[&PlayerId(2)].capital.unwrap(),
            attacker,
            defender: Some(PlayerId(2)),
            begun: GameMs(0),
            round: 0,
            next: GameMs(0),
            start: BTreeMap::new(),
            lances: 0,
            wear: BTreeMap::new(),
            lost: Losses::default(),
            orders: BTreeMap::new(),
            ledger: crate::fleets::ledger::Ledger::default(),
        }
    }

    #[test]
    fn every_own_world_has_its_ring_beside_it() {
        let (mut world, settings) = two();
        let lea = world.players[&PlayerId(1)].capital.unwrap();
        world.universe.planets.get_mut(&lea).unwrap().turn_permille = 980;
        let found = marks(&world, &settings, GameMs(0), Some(PlayerId(1)));
        assert_eq!(found.len(), 1);
        let ring = &found[0];
        let star = &world.universe.systems[&lea.system_ref()];
        assert_eq!(ring.kind, Kind::Mark("dring".to_owned()));
        assert_eq!(ring.path, lea.to_string());
        assert_eq!(ring.parent, Some(lea.system_ref().to_string()));
        assert_eq!((ring.pos_x, ring.pos_y), (star.east, star.south));
        assert_eq!(ring.orbit, orbit_of(&settings, GameMs(0), lea.position));
        assert_eq!(ring.angle_step, 40, "980 + 60 around the turn");
        assert_eq!((ring.radius, ring.extent), (4, 4));
        assert!(!ring.owned && ring.known);
        assert_eq!(
            ring.name,
            format!("Verteidigungsring {}", world.universe.planets[&lea].name)
        );
        assert_eq!(marks(&world, &settings, GameMs(0), None), Vec::new());
    }

    #[test]
    fn a_battle_shows_once_where_the_viewer_knows_the_system() {
        let (mut world, settings) = two();
        let first = fight(&world, PlayerId(1));
        let place = first.place;
        world.navy.battles.insert(1, first);
        world.navy.battles.insert(2, fight(&world, PlayerId(3)));
        let star = world.universe.systems[&place.system_ref()];
        let of_battles = |world: &World, viewer| {
            marks(world, &settings, GameMs(0), Some(viewer))
                .into_iter()
                .filter(|mark| mark.kind == Kind::Mark("battle".to_owned()))
                .collect::<Vec<_>>()
        };
        let seen = of_battles(&world, PlayerId(2));
        assert_eq!(seen.len(), 1);
        let mark = &seen[0];
        assert_eq!(mark.path, place.to_string());
        assert_eq!(mark.parent, None);
        assert_eq!((mark.pos_x, mark.pos_y), (star.east + 24, star.south));
        assert_eq!((mark.radius, mark.extent, mark.orbit, mark.angle_step), (12, 12, 0, 0));
        assert_eq!(
            mark.name,
            format!("Schlacht um {}", world.universe.planets[&place].name)
        );
        assert!(!mark.owned && mark.known);
        world.universe.knowledge.clear();
        assert_eq!(of_battles(&world, PlayerId(2)).len(), 0, "in the fog");
        world
            .universe
            .knowledge
            .insert(PlayerId(2), [place.system_ref()].into());
        world.universe.planets.remove(&place);
        assert_eq!(of_battles(&world, PlayerId(2))[0].name, format!("Schlacht um {place}"));
        world.universe.systems.remove(&place.system_ref());
        assert_eq!(of_battles(&world, PlayerId(2)).len(), 0, "no star");
        assert_eq!(
            marks(&world, &settings, GameMs(0), Some(PlayerId(2)))
                .iter()
                .filter(|mark| mark.kind == Kind::Mark("dring".to_owned()))
                .count(),
            0,
            "a world without a star has no ring on the map"
        );
    }
}
