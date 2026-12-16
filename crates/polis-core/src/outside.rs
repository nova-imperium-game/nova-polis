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

/// The power appears beyond the border at `outside.onset_ms` of the round,
/// once (§43). Called whenever time passes; a seeded storm stays.
pub fn arrive(world: &mut World, settings: &Settings, until: GameMs) {
    if world.storm.is_some() {
        return;
    }
    let onset = GameMs(settings.value(Param::OutsideOnsetMs, until));
    if onset <= until {
        world.storm = Some(Storm {
            appeared: onset,
            fallen: 0,
        });
    }
}

/// The owned worlds the front has rolled over by `moment`: their system lies
/// at the front or east of it.
#[must_use]
pub fn passed(world: &World, settings: &Settings, moment: GameMs) -> u32 {
    let Some(east) = front(world, settings, moment) else {
        return 0;
    };
    let count = world
        .universe
        .planets
        .iter()
        .filter(|(place, planet)| {
            planet.owner.is_some()
                && world
                    .universe
                    .systems
                    .get(&place.system_ref())
                    .is_some_and(|star| star.east >= east)
        })
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Its strength in % of a great realm: `outside.base_percent` and
/// `outside.fallen_percent` for every world that fell: the seeded ones and
/// every owned world the front has passed.
#[must_use]
pub fn strength(world: &World, settings: &Settings, moment: GameMs) -> Option<i64> {
    let storm = world.storm?;
    let fallen = i64::from(storm.fallen.saturating_add(passed(world, settings, moment)));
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

    #[test]
    fn it_appears_once_at_its_onset_in_a_real_round() {
        let (mut world, settings) = joined();
        let onset = settings.value(Param::OutsideOnsetMs, GameMs(0));
        world.advance(&settings, GameMs(onset - 1));
        assert_eq!(world.storm, None, "not yet");
        let last = crate::research::ages::STAGES.len() - 1;
        let stage = |world: &World| crate::research::ages::stage(world, PlayerId(1), &settings, GameMs(onset + 1));
        assert!(stage(&world) < last, "the last stage waits for the storm");
        world.advance(&settings, GameMs(onset + 1));
        assert_eq!(
            world.storm,
            Some(Storm {
                appeared: GameMs(onset),
                fallen: 0
            })
        );
        assert_eq!(crate::research::ages::STAGES[last].name, "Der Sturm");
        assert_eq!(stage(&world), last, "the storm opens the last stage");
        let seeded = Some(Storm {
            appeared: GameMs(onset + 1),
            fallen: 3,
        });
        world.storm = seeded;
        arrive(&mut world, &settings, GameMs(onset + 2));
        assert_eq!(world.storm, seeded, "a storm stays as it is");
    }

    #[test]
    fn every_owned_world_the_front_passes_makes_it_stronger() {
        let (mut world, settings) = joined();
        let value = |param| settings.value(param, GameMs(0));
        let (step, units) = (value(Param::OutsideStepMs), value(Param::OutsideStepUnits));
        assert_eq!(passed(&world, &settings, GameMs(0)), 0, "no storm");
        world.storm = Some(Storm {
            appeared: GameMs(0),
            fallen: 0,
        });
        assert_eq!(passed(&world, &settings, GameMs(0)), 0, "still beyond the border");
        let home = world.players[&PlayerId(1)].capital.unwrap().system_ref();
        let target = world.universe.systems[&home].east;
        let start = border(&world).unwrap() + value(Param::OutsideDistance);
        let over = GameMs((start - target) * step / units);
        let owned = world.universe.worlds_of(PlayerId(1)).count();
        assert!(passed(&world, &settings, over) >= u32::try_from(owned).unwrap());
        assert!(owned > 0, "Lea owns her capital");
        assert!(passed(&world, &settings, GameMs(over.0 - step)) < passed(&world, &settings, over));
        assert_eq!(
            strength(&world, &settings, over),
            Some(
                value(Param::OutsideBasePercent)
                    + i64::from(passed(&world, &settings, over)) * value(Param::OutsideFallenPercent)
            )
        );
    }
}
