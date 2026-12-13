//! The power from outside (§43, okf/features/power-from-outside.md): late in
//! the round it comes from beyond the border of the known and rolls on the
//! galaxies from the east. Every world that falls makes it stronger. It is a
//! target on the map (`thing:macht`); all numbers are `outside.*` [V].

use polis_config::{GameMs, Param, Settings};

use crate::chart::{ChartObject, Kind};
use crate::world::{PlayerId, World};

/// The art of the power on the map.
pub const ART: &str = "thing";
/// Its path on the map: `thing:macht`.
pub const PATH: &str = "macht";

/// The power from outside, once it has appeared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Storm {
    /// When it appeared beyond the border.
    pub appeared: GameMs,
    /// How many worlds it has taken.
    pub fallen: u32,
}

/// The east edge of the known universe (map units), none without galaxies.
fn border(world: &World) -> Option<i64> {
    world
        .universe
        .galaxies
        .values()
        .map(|galaxy| galaxy.east.saturating_add(galaxy.width))
        .max()
}

/// Where its front stands at `moment` (map units east): it starts
/// `outside.distance` beyond the border and moves `outside.step_units` every
/// `outside.step_ms`.
#[must_use]
pub fn front(world: &World, settings: &Settings, moment: GameMs) -> Option<i64> {
    let storm = world.storm?;
    let value = |param| settings.value(param, storm.appeared);
    let start = border(world)?.saturating_add(value(Param::OutsideDistance));
    let elapsed = moment.0.saturating_sub(storm.appeared.0).max(0);
    let travelled = elapsed.saturating_mul(value(Param::OutsideStepUnits)) / value(Param::OutsideStepMs).max(1);
    Some(start.saturating_sub(travelled))
}

/// Its strength in % of a great realm: `outside.base_percent` and
/// `outside.fallen_percent` for every world that fell.
#[must_use]
pub fn strength(world: &World, settings: &Settings, moment: GameMs) -> Option<i64> {
    let storm = world.storm?;
    let fallen = i64::from(storm.fallen);
    Some(
        settings
            .value(Param::OutsideBasePercent, moment)
            .saturating_add(fallen.saturating_mul(settings.value(Param::OutsideFallenPercent, moment))),
    )
}

/// When its front reaches the capital system of `player`: `moment` when it
/// is already there.
#[must_use]
pub fn reaches(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> Option<GameMs> {
    let storm = world.storm?;
    let home = world.players.get(&player)?.capital?.system_ref();
    let target = world.universe.systems.get(&home)?.east;
    let ahead = front(world, settings, moment)?.saturating_sub(target).max(0);
    let value = |param| settings.value(param, storm.appeared);
    let wait = ahead.saturating_mul(value(Param::OutsideStepMs)) / value(Param::OutsideStepUnits).max(1);
    Some(GameMs(moment.0.saturating_add(wait)))
}

/// The power as a target on the map, for every viewer once it appeared.
#[must_use]
pub fn marks(world: &World, settings: &Settings, moment: GameMs, _viewer: Option<PlayerId>) -> Vec<ChartObject> {
    let Some(east) = front(world, settings, moment) else {
        return Vec::new();
    };
    let galaxies = || world.universe.galaxies.values();
    let north = galaxies().map(|galaxy| galaxy.south).min().unwrap_or_default();
    let south = galaxies()
        .map(|galaxy| galaxy.south.saturating_add(galaxy.height))
        .max()
        .unwrap_or_default();
    let radius = settings.value(Param::OutsideRadius, moment);
    vec![ChartObject {
        kind: Kind::Mark(ART.to_owned()),
        path: PATH.to_owned(),
        parent: None,
        pos_x: east,
        pos_y: i64::midpoint(north, south),
        radius,
        extent: radius,
        orbit: 0,
        angle_step: 0,
        name: "Die Macht von außen".to_owned(),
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
    fn nothing_before_it_appears() {
        let (world, settings) = joined();
        assert_eq!(front(&world, &settings, GameMs(0)), None);
        assert_eq!(strength(&world, &settings, GameMs(0)), None);
        assert_eq!(reaches(&world, &settings, GameMs(0), PlayerId(1)), None);
        assert_eq!(marks(&world, &settings, GameMs(0), None).len(), 0);
        assert_eq!(border(&World::default()), None);
    }

    #[test]
    fn it_rolls_in_from_the_east_and_grows_with_every_fallen_world() {
        let (mut world, settings) = joined();
        let value = |param| settings.value(param, GameMs(0));
        let (step, units) = (value(Param::OutsideStepMs), value(Param::OutsideStepUnits));
        let appeared = GameMs(step);
        world.storm = Some(Storm { appeared, fallen: 2 });
        let edge = border(&world).unwrap();
        let start = edge + value(Param::OutsideDistance);
        assert_eq!(front(&world, &settings, appeared), Some(start));
        assert_eq!(front(&world, &settings, GameMs(0)), Some(start), "never before it came");
        assert_eq!(front(&world, &settings, GameMs(step * 3)), Some(start - units * 2));
        assert_eq!(
            strength(&world, &settings, appeared),
            Some(value(Param::OutsideBasePercent) + 2 * value(Param::OutsideFallenPercent))
        );
        let home = world.players[&PlayerId(1)].capital.unwrap().system_ref();
        let target = world.universe.systems[&home].east;
        let arrival = reaches(&world, &settings, appeared, PlayerId(1)).unwrap();
        assert_eq!(arrival.0, appeared.0 + (start - target) * step / units);
        let late = GameMs(arrival.0 + step);
        assert_eq!(
            reaches(&world, &settings, late, PlayerId(1)),
            Some(late),
            "already there"
        );
        assert_eq!(reaches(&world, &settings, appeared, PlayerId(2)), None);
        let mark = &marks(&world, &settings, appeared, Some(PlayerId(1)))[0];
        assert_eq!(
            (mark.kind.clone(), mark.path.as_str()),
            (Kind::Mark(ART.to_owned()), PATH)
        );
        assert_eq!(mark.pos_x, start);
        let north = world
            .universe
            .galaxies
            .values()
            .map(|galaxy| galaxy.south)
            .min()
            .unwrap();
        let south = world
            .universe
            .galaxies
            .values()
            .map(|galaxy| galaxy.south + galaxy.height)
            .max()
            .unwrap();
        assert_eq!(mark.pos_y, i64::midpoint(north, south));
        assert_eq!(mark.radius, value(Param::OutsideRadius));
        assert_eq!(mark.name, "Die Macht von außen");
    }
}
