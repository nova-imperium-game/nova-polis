//! Hunger on the mood of a world (L01 of the interplay matrix, decided in
//! issue #331): the share of the food a world got in a week of politics
//! decides whether it remembers [`Cause::Hunger`]. Every number is a
//! [`Param`] of the group `politics`.
//!
//! The planets count the food wanted and eaten ([`crate::universe::planet::Meal`]);
//! at the end of every week (`k × politics.week_ms`) [`settle`] reads that
//! count, clears it and moves the one Hunger memory of the world: a world fed
//! under the line gets deeper by a step (a bigger one under the bad line, down
//! to the floor), a fed world keeps a part of it, and a world that wants no
//! food is fed. The memory fades only so, not with time.

use polis_config::{GameMs, Param, Settings};

use super::{Cause, Memory};
use crate::universe::planet::Meal;
use crate::universe::{PER_MILLE, Place};
use crate::world::{PlayerId, World};

/// The length of a week of politics.
fn week(settings: &Settings, moment: GameMs) -> i64 {
    settings.value(Param::PoliticsWeekMs, moment).max(1)
}

/// The end of the next week that is not settled yet: the first end of a
/// week (a multiple of the week of now) after both the end of the last
/// settled week and the time the world was settled to. Weeks that lie before
/// that time are not caught up. The end is kept as a moment, not as an index,
/// so a week made longer or shorter live neither stalls nor repeats it.
#[must_use]
pub fn next_week(world: &World, settings: &Settings) -> GameMs {
    let length = week(settings, world.settled);
    let from = world.politics.hunger_settled.max(world.settled).0;
    GameMs((from / length).saturating_add(1).saturating_mul(length))
}

/// Ends the week that ends at `moment`: moves the Hunger memory of every own
/// world by what it ate.
pub fn settle(world: &mut World, settings: &Settings, moment: GameMs) {
    let value = |param| settings.value(param, moment);
    let places: Vec<Place> = world
        .universe
        .planets
        .iter()
        .filter(|(_, planet)| planet.owner.is_some())
        .map(|(place, _)| *place)
        .collect();
    for place in places {
        let meal = world
            .universe
            .planets
            .get_mut(&place)
            .map_or_else(Meal::default, |planet| std::mem::take(&mut planet.meal));
        let kept = world.politics.worlds.get(&place);
        let busy = kept.is_some_and(|polity| {
            polity.fed_weeks > 0
                || polity.hunger_share.is_some()
                || polity.memories.iter().any(|memory| memory.cause == Cause::Hunger)
        });
        let under = |line: i64| meal.eaten.saturating_mul(PER_MILLE) < line.saturating_mul(meal.wanted);
        let waiting = kept.is_some_and(|polity| polity.fed_weeks > 0);
        let hungry = meal.wanted > 0 && !waiting && under(value(Param::PoliticsHungerFedPermille));
        if !hungry && !busy {
            continue;
        }
        let step = if under(value(Param::PoliticsHungerBadPermille)) {
            value(Param::PoliticsHungerStepBad)
        } else {
            value(Param::PoliticsHungerStep)
        };
        let polity = world.politics.make_mut().worlds.entry(place).or_default();
        let held = polity.memories.iter().position(|memory| memory.cause == Cause::Hunger);
        let before = held.map_or(0, |slot| polity.memories[slot].weight);
        let after = if hungry {
            polity.hunger_share = Some(meal.eaten.saturating_mul(PER_MILLE) / meal.wanted);
            before.saturating_sub(step).max(-value(Param::PoliticsHungerFloor))
        } else {
            polity.hunger_share = None;
            polity.fed_weeks = (polity.fed_weeks - 1).max(0);
            before.saturating_mul(value(Param::PoliticsHungerRecoverPermille)) / PER_MILLE
        };
        match (held, after) {
            (Some(slot), 0) => {
                polity.memories.remove(slot);
            }
            (Some(slot), weight) => polity.memories[slot].weight = weight,
            (None, 0) => {}
            (None, weight) => polity.memories.push(Memory {
                cause: Cause::Hunger,
                weight,
                since: moment,
            }),
        }
    }
    world.politics.make_mut().hunger_settled = moment;
}

/// The own worlds of `player` that were fed under the line in the last full
/// week, with their fed share in ‰, the hungriest first (ties by place).
#[must_use]
pub fn hungry(world: &World, _settings: &Settings, _moment: GameMs, player: PlayerId) -> Vec<(Place, i64)> {
    let mut found: Vec<(Place, i64)> = world
        .universe
        .planets
        .iter()
        .filter(|(_, planet)| planet.owner == Some(player))
        .filter_map(|(place, _)| {
            world
                .politics
                .worlds
                .get(place)
                .and_then(|polity| polity.hunger_share)
                .map(|share| (*place, share))
        })
        .collect();
    found.sort_by_key(|(place, share)| (*share, *place));
    found
}

/// Feeds the hungriest own world of `player`: it loses its Hunger memory,
/// remembers [`Cause::Fed`] with the weight `mood` and does not hunger at
/// the next `weeks` steps. Returns the world, if any hungered.
pub fn feed(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    mood: i64,
    weeks: i64,
) -> Option<Place> {
    let (place, _) = *hungry(world, settings, moment, player).first()?;
    let polity = world.politics.make_mut().worlds.entry(place).or_default();
    polity.memories.retain(|memory| memory.cause != Cause::Hunger);
    polity.hunger_share = None;
    polity.fed_weeks = weeks.max(0);
    super::remember(world, settings, place, Cause::Fed, mood, moment);
    Some(place)
}
