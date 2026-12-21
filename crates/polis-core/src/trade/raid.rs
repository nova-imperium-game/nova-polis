//! Raiding a pirate nest and the regard of realms for each other
//! (okf/features/trade-convoys-pirates.md, issue #220 „Geklärt“).
//!
//! Fighters (interceptors and hunters of fleets that stand idle) clear a
//! nest; the area is gone, the ships are not lost. Whoever held its hand over
//! it takes it ill, the guild of the gates thanks it. An escort costs no
//! regard at all.

use polis_config::{GameMs, Param, Settings};

use super::{Terms, Trade};
use crate::fleets::design::Hull;
use crate::fleets::{Fleet, Task};
use crate::gates::guild;
use crate::world::{PlayerId, Refusal, World};

/// The highest regard.
pub const FULL: i64 = super::PERCENT;

/// How `holder` regards `subject`, from 0 to 100: `trade.regard_start` until
/// it was moved, then what it was moved to.
#[must_use]
pub fn regard(world: &World, settings: &Settings, moment: GameMs, holder: PlayerId, subject: PlayerId) -> i64 {
    world
        .trade
        .regard
        .get(&holder)
        .and_then(|about| about.get(&subject))
        .copied()
        .unwrap_or_else(|| settings.value(Param::TradeRegardStart, moment))
}

impl Trade {
    /// Moves how `holder` regards `subject` by `change`, kept from 0 to 100.
    pub(super) fn shift_regard(&mut self, before: i64, holder: PlayerId, subject: PlayerId, change: i64) {
        self.regard
            .entry(holder)
            .or_default()
            .insert(subject, (before + change).clamp(0, FULL));
    }
}

/// How far east of the star of its centre the nest of a pirate area sits:
/// half its radius (the orbit of its mark on the map).
#[must_use]
pub const fn offset(radius: i64) -> i64 {
    radius / (1 + 1)
}

/// The map position of the nest of `area`; none for an unknown area or a
/// centre without a star.
#[must_use]
pub fn nest(world: &World, area: u32) -> Option<(i64, i64)> {
    let found = world.trade.areas.get(&area)?;
    let (east, south) = super::star(world, found.centre)?;
    Some((east.saturating_add(offset(found.radius)), south))
}

/// The fighters of one fleet: interceptors and hunters (standard or of an
/// own design).
fn fighters_of(world: &World, fleet: &Fleet) -> i64 {
    fleet
        .ships
        .iter()
        .filter(|(model, _)| matches!(world.navy.hull(**model), Some(Hull::Interceptor | Hull::Hunter)))
        .map(|(_, count)| (*count).max(0))
        .fold(0, i64::saturating_add)
}

/// The fighters of `player`: interceptors and hunters (standard or of an own
/// design) of fleets standing idle, anywhere: only the tests count them so;
/// a raid takes those in range ([`readiness`]).
#[cfg(test)]
#[must_use]
pub fn fighters(world: &World, player: PlayerId) -> i64 {
    world
        .navy
        .fleets
        .values()
        .filter(|fleet| fleet.owner == player && fleet.task == Task::Idle)
        .map(|fleet| fighters_of(world, fleet))
        .fold(0, i64::saturating_add)
}

/// Whether the star of the fleet is at most `range` map units (whole units,
/// floored) from `nest`.
fn within(world: &World, fleet: &Fleet, nest: (i64, i64), range: i64) -> bool {
    let Some((east, south)) = super::star(world, fleet.place.system_ref()) else {
        return false;
    };
    let across = (i128::from(east) - i128::from(nest.0)).unsigned_abs();
    let down = (i128::from(south) - i128::from(nest.1)).unsigned_abs();
    let squared = across.saturating_mul(across).saturating_add(down.saturating_mul(down));
    i64::try_from(squared.isqrt()).is_ok_and(|apart| apart <= range)
}

/// The idle fleets of `player` with fighters within `range` of `nest`, by
/// number, with their fighters.
fn in_reach(world: &World, player: PlayerId, nest: (i64, i64), range: i64) -> Squadrons {
    world
        .navy
        .fleets
        .iter()
        .filter(|(_, fleet)| fleet.owner == player && fleet.task == Task::Idle && within(world, fleet, nest, range))
        .map(|(id, fleet)| (*id, fighters_of(world, fleet)))
        .filter(|(_, count)| *count > 0)
        .collect()
}

/// The fighters it takes to raid the nest of `area`.
#[must_use]
pub fn fighters_needed(terms: &Terms<'_>, pressure: i64) -> i64 {
    terms.value(if pressure >= terms.value(Param::TradeRaidStrongPermille) {
        Param::TradeRaidFightersHigh
    } else {
        Param::TradeRaidFightersLow
    })
}

/// Fleets by number with their fighters.
type Squadrons = Vec<(u32, i64)>;

fn total(fleets: &[(u32, i64)]) -> i64 {
    fleets.iter().map(|(_, count)| *count).fold(0, i64::saturating_add)
}

/// The fleets of `player` with fighters in range of the nest of `area`, the
/// rested ones and the tired ones, each with its fighters.
fn readiness(world: &World, terms: &Terms<'_>, player: PlayerId, area: u32) -> (Squadrons, Squadrons) {
    let moment = terms.moment();
    let reach = match nest(world, area) {
        Some(spot) => in_reach(world, player, spot, terms.value(Param::TradeRaidRange)),
        None => Vec::new(),
    };
    reach
        .into_iter()
        .partition(|(id, _)| world.trade.tired.get(id).is_none_or(|until| *until <= moment))
}

/// The fighters of `player` in range of the nest of `area`: the rested ones
/// and the ones of tired fleets.
#[must_use]
pub fn ready(world: &World, terms: &Terms<'_>, player: PlayerId, area: u32) -> (i64, i64) {
    let (rested, tired) = readiness(world, terms, player, area);
    (total(&rested), total(&tired))
}

/// Raids the nest of `area`; returns its patron.
///
/// # Errors
///
/// Refuses an unknown area and too few rested fighters in range of the nest;
/// the fleets whose fighters counted are tired for `trade.raid_cooldown_ms`.
pub fn raid(world: &mut World, terms: &Terms<'_>, player: PlayerId, area: u32) -> Result<Option<PlayerId>, Refusal> {
    let found = world.trade.areas.get(&area).ok_or(Refusal::UnknownArea)?;
    let (pressure, patron) = (found.pressure, found.patron);
    let needed = fighters_needed(terms, pressure);
    let moment = terms.moment();
    let (rested, tired) = readiness(world, terms, player, area);
    let have = total(&rested);
    let tired = total(&tired);
    if have < needed {
        return Err(if have.saturating_add(tired) >= needed {
            Refusal::FleetsTired { needed, have, tired }
        } else {
            Refusal::FewFighters { needed, have }
        });
    }
    let until = GameMs(moment.0.saturating_add(terms.value(Param::TradeRaidCooldownMs)));
    // forget fleets rested again or gone, so the list never outgrows the navy
    let fleets = &world.navy.fleets;
    world
        .trade
        .tired
        .retain(|id, rest| *rest > moment && fleets.contains_key(id));
    for (id, _) in rested {
        world.trade.tired.insert(id, until);
    }
    world.trade.areas.remove(&area);
    // whoever raids a nest under his own hand takes nothing ill of himself
    if let Some(holder) = patron.filter(|holder| *holder != player) {
        let before = regard(world, terms.settings(), terms.moment(), holder, player);
        world
            .trade
            .shift_regard(before, holder, player, -terms.value(Param::TradeRaidPatronRegard));
    }
    world.gates.shift_standing(
        terms.settings(),
        terms.moment(),
        guild::MAIN,
        player,
        terms.value(Param::TradeRaidGuildStanding),
    );
    Ok(patron)
}
