//! The jump gates and Ordal on the map (okf/architecture/map.md): a mark
//! `sprungtor` at each end of a gate in a system the viewer knows, and a mark
//! `ordal` where Ordal lies once the viewer knows its system.

use polis_config::{GameMs, Param, Settings};

use crate::chart::{ChartObject, Kind};
use crate::universe::SystemRef;
use crate::world::{PlayerId, World};

/// The art of a gate's mark; its path is `<gate>:<g>:<s>` of the end.
pub const GATE_MARK: &str = "sprungtor";
/// The art of Ordal's mark; its path is `ordal`.
pub const ORDAL_MARK: &str = "ordal";
/// The art of a stream of dark matter; its path is `<first>-<second>`.
pub const STREAM_MARK: &str = "strom";

fn mark(world: &World, settings: &Settings, moment: GameMs, system: SystemRef, kind: &str) -> Option<ChartObject> {
    let star = world.universe.systems.get(&system)?;
    let radius = settings.value(Param::ChartPlanetRadius, moment);
    Some(ChartObject {
        kind: Kind::Mark(kind.to_owned()),
        path: String::new(),
        parent: Some(system.to_string()),
        pos_x: star.east,
        pos_y: star.south,
        radius,
        extent: radius,
        orbit: 0,
        angle_step: 0,
        name: String::new(),
        owned: false,
        known: true,
    })
}

/// The ends of every gate in the systems `viewer` knows.
#[must_use]
pub fn gate_marks(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
    let Some(player) = viewer else {
        return Vec::new();
    };
    let mut objects = Vec::new();
    for (id, gate) in &world.gates.gates {
        for side in &gate.sides {
            if !world.universe.knows(player, side.from) {
                continue;
            }
            let Some(target) = gate.other_end(side.from) else {
                continue;
            };
            if let Some(mut object) = mark(world, settings, moment, side.from, GATE_MARK) {
                object.path = format!("{}:{}", id.0, side.from);
                object.name = format!("Tor nach {target}");
                object.owned = gate.warden == Some(player);
                objects.push(object);
            }
        }
    }
    objects
}

/// Ordal, once `viewer` knows its system.
#[must_use]
pub fn ordal_mark(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
    let (Some(player), Some(place)) = (viewer, world.ordal.place) else {
        return Vec::new();
    };
    let system = place.system_ref();
    if !world.universe.knows(player, system) {
        return Vec::new();
    }
    mark(world, settings, moment, system, ORDAL_MARK)
        .map(|mut object| {
            ORDAL_MARK.clone_into(&mut object.path);
            "Ordal".clone_into(&mut object.name);
            object.owned = world.ordal.holder == crate::ordal::Holder::Realm(player);
            object
        })
        .into_iter()
        .collect()
}

/// The streams of dark matter between galaxies, halfway between their
/// centres, for every player with a seat.
#[must_use]
pub fn stream_marks(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
    if viewer.is_none() {
        return Vec::new();
    }
    let radius = settings.value(Param::ChartPlanetRadius, moment);
    world
        .gates
        .streams
        .iter()
        .filter_map(|stream| {
            let first = crate::gates::drift::centre(&world.universe, stream.first)?;
            let second = crate::gates::drift::centre(&world.universe, stream.second)?;
            let dried = if stream.carries() { "" } else { ", versiegt" };
            Some(ChartObject {
                kind: Kind::Mark(STREAM_MARK.to_owned()),
                path: format!("{}-{}", stream.first, stream.second),
                parent: None,
                pos_x: i64::midpoint(first.0, second.0),
                pos_y: i64::midpoint(first.1, second.1),
                radius,
                extent: radius,
                orbit: 0,
                angle_step: 0,
                name: format!("Dunkle-Materie-Strom Galaxie {}–{}{dried}", stream.first, stream.second),
                owned: false,
                known: true,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gates::tests::{LEA, fixture, sys};

    #[test]
    fn a_gate_shows_at_each_known_end() {
        let (mut world, settings) = fixture();
        assert_eq!(gate_marks(&world, &settings, GameMs(0), None), Vec::new());
        world.universe.knowledge.insert(LEA, [sys(1, 1)].into_iter().collect());
        let marks = gate_marks(&world, &settings, GameMs(0), Some(LEA));
        assert_eq!(marks.len(), 1);
        let gate = &marks[0];
        assert_eq!(gate.kind, Kind::Mark("sprungtor".to_owned()));
        assert_eq!(gate.path, "1:1:1");
        assert_eq!(gate.parent.as_deref(), Some("1:1"));
        assert_eq!(gate.name, "Tor nach 1:2");
        let star = world.universe.systems[&sys(1, 1)];
        assert_eq!((gate.pos_x, gate.pos_y), (star.east, star.south));
        assert_eq!(gate.radius, settings.value(Param::ChartPlanetRadius, GameMs(0)));
        assert!(!gate.owned);
        world.gates.gates.get_mut(&crate::gates::GateId(1)).unwrap().warden = Some(LEA);
        world
            .universe
            .knowledge
            .insert(LEA, [sys(1, 1), sys(1, 2)].into_iter().collect());
        let marks = gate_marks(&world, &settings, GameMs(0), Some(LEA));
        assert_eq!(marks.len(), 2);
        assert!(marks.iter().all(|mark| mark.owned));
    }

    #[test]
    fn a_stream_lies_halfway_between_its_galaxies() {
        let (mut world, settings) = fixture();
        world.gates.streams.push(crate::gates::Stream {
            first: 1,
            second: 2,
            matter: 0,
        });
        assert_eq!(stream_marks(&world, &settings, GameMs(0), None), Vec::new());
        let marks = stream_marks(&world, &settings, GameMs(0), Some(LEA));
        assert_eq!(marks.len(), 1);
        let first = crate::gates::drift::centre(&world.universe, 1).unwrap();
        let second = crate::gates::drift::centre(&world.universe, 2).unwrap();
        assert_eq!(marks[0].path, "1-2");
        assert_eq!(marks[0].parent, None);
        assert_eq!(
            (marks[0].pos_x, marks[0].pos_y),
            (i64::midpoint(first.0, second.0), i64::midpoint(first.1, second.1))
        );
        assert_eq!(marks[0].name, "Dunkle-Materie-Strom Galaxie 1–2, versiegt");
        world.gates.streams[0].matter = 5000;
        assert_eq!(
            stream_marks(&world, &settings, GameMs(0), Some(LEA))[0].name,
            "Dunkle-Materie-Strom Galaxie 1–2"
        );
        world.gates.streams[0].second = 9;
        assert_eq!(stream_marks(&world, &settings, GameMs(0), Some(LEA)), Vec::new());
    }

    #[test]
    fn ordal_shows_once_its_system_is_known() {
        let (mut world, settings) = fixture();
        let place = world.ordal.place.unwrap();
        assert_eq!(ordal_mark(&world, &settings, GameMs(0), None), Vec::new());
        world.universe.knowledge.insert(LEA, [sys(1, 1)].into_iter().collect());
        assert_eq!(ordal_mark(&world, &settings, GameMs(0), Some(LEA)), Vec::new());
        world
            .universe
            .knowledge
            .insert(LEA, [place.system_ref()].into_iter().collect());
        let marks = ordal_mark(&world, &settings, GameMs(0), Some(LEA));
        assert_eq!(marks.len(), 1);
        assert_eq!(marks[0].path, "ordal");
        assert_eq!(marks[0].name, "Ordal");
        assert_eq!(marks[0].parent, Some(place.system_ref().to_string()));
        assert!(!marks[0].owned);
        world.ordal.holder = crate::ordal::Holder::Realm(LEA);
        assert!(ordal_mark(&world, &settings, GameMs(0), Some(LEA))[0].owned);
        world.ordal.place = None;
        assert_eq!(ordal_mark(&world, &settings, GameMs(0), Some(LEA)), Vec::new());
    }
}
