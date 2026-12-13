//! The border of the known on the map (okf/features/intel.md): one mark
//! halfway between the capital and the nearest system the realm does not
//! know yet, in the galaxy of that system. Its selection says what the
//! next level of Astronomie shows and what it costs.

use polis_config::{GameMs, Param, Settings};

use crate::chart::{ChartObject, Kind};
use crate::universe::SystemRef;
use crate::world::{PlayerId, World};

/// The kind of the mark (`data-ziel="astro:grenze"`).
pub const ART: &str = "astro";
/// The id of the mark; one per map.
pub const PATH: &str = "grenze";

/// The nearest system from the capital of `player` that the realm does not
/// know; ties go to the lower id.
#[must_use]
pub fn nearest_unknown(world: &World, player: PlayerId) -> Option<SystemRef> {
    let home = world.players.get(&player)?.capital?.system_ref();
    world
        .universe
        .systems
        .keys()
        .filter(|system| !world.universe.knows(player, **system))
        .filter_map(|system| super::distance(world, home, *system).map(|length| (length, *system)))
        .min()
        .map(|(_, system)| system)
}

/// The mark of the border for `viewer`: none without a viewer, without a
/// capital or when the realm knows every system.
#[must_use]
pub fn marks(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
    let Some(system) = viewer.and_then(|player| nearest_unknown(world, player)) else {
        return Vec::new();
    };
    let home = viewer
        .and_then(|player| world.players.get(&player))
        .and_then(|seat| seat.capital)
        .map(crate::universe::Place::system_ref);
    let (Some(star), Some(origin)) = (
        world.universe.systems.get(&system),
        home.and_then(|known| world.universe.systems.get(&known)),
    ) else {
        return Vec::new();
    };
    let radius = settings.value(Param::ChartStarRadius, moment);
    vec![ChartObject {
        kind: Kind::Mark(ART.to_owned()),
        path: PATH.to_owned(),
        parent: Some(system.galaxy.to_string()),
        pos_x: i64::midpoint(origin.east, star.east),
        pos_y: i64::midpoint(origin.south, star.south),
        radius,
        extent: radius,
        orbit: 0,
        angle_step: 0,
        name: "Grenze des Bekannten".to_owned(),
        owned: false,
        known: true,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Command;

    fn joined() -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        (world, settings)
    }

    #[test]
    fn the_border_lies_on_the_nearest_unknown_system() {
        let (world, settings) = joined();
        let player = PlayerId(1);
        let found = nearest_unknown(&world, player).expect("a fresh realm does not know everything");
        assert!(!world.universe.knows(player, found));
        let home = world.players[&player].capital.unwrap().system_ref();
        let length = super::super::distance(&world, home, found).unwrap();
        let nearer = world
            .universe
            .systems
            .keys()
            .filter(|system| !world.universe.knows(player, **system))
            .filter(|system| super::super::distance(&world, home, **system).unwrap() < length)
            .count();
        assert_eq!(nearer, 0, "no unknown system is nearer");
        let marks = marks(&world, &settings, GameMs(0), Some(player));
        assert_eq!(marks.len(), 1);
        let (star, origin) = (&world.universe.systems[&found], &world.universe.systems[&home]);
        assert_eq!(
            (marks[0].pos_x, marks[0].pos_y),
            (
                i64::midpoint(origin.east, star.east),
                i64::midpoint(origin.south, star.south)
            ),
            "halfway between the capital and the fog"
        );
        assert_eq!(marks[0].radius, settings.value(Param::ChartStarRadius, GameMs(0)));
        assert_eq!(marks[0].parent, Some(found.galaxy.to_string()));
        assert_eq!(marks[0].kind, Kind::Mark("astro".to_owned()));
        assert_eq!(marks[0].path, "grenze");
    }

    #[test]
    fn no_border_without_a_viewer_a_capital_or_anything_unknown() {
        let (mut world, settings) = joined();
        assert_eq!(marks(&world, &settings, GameMs(0), None), Vec::new());
        assert_eq!(marks(&world, &settings, GameMs(0), Some(PlayerId(9))), Vec::new());
        let every: Vec<SystemRef> = world.universe.systems.keys().copied().collect();
        for system in every {
            world.universe.reveal(PlayerId(1), system);
        }
        assert_eq!(nearest_unknown(&world, PlayerId(1)), None);
        assert_eq!(marks(&world, &settings, GameMs(0), Some(PlayerId(1))), Vec::new());
    }
}
