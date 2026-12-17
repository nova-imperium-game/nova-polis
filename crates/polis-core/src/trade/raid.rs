//! Raiding a pirate nest and the regard of realms for each other
//! (okf/features/trade-convoys-pirates.md, issue #220 „Geklärt“).
//!
//! Fighters (interceptors and hunters of fleets that stand idle) clear a
//! nest; the area is gone, the ships are not lost. Whoever held its hand over
//! it takes it ill, the guild of the gates thanks it. An escort costs no
//! regard at all.

use polis_config::{GameMs, Param, Settings};

use super::{Terms, Trade};
use crate::fleets::Task;
use crate::fleets::design::Hull;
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

/// The fighters of `player`: interceptors and hunters (standard or of an own
/// design) of fleets standing idle.
#[must_use]
pub fn fighters(world: &World, player: PlayerId) -> i64 {
    world
        .navy
        .fleets
        .values()
        .filter(|fleet| fleet.owner == player && fleet.task == Task::Idle)
        .flat_map(|fleet| fleet.ships.iter())
        .filter(|(model, _)| matches!(world.navy.hull(**model), Some(Hull::Interceptor | Hull::Hunter)))
        .map(|(_, count)| (*count).max(0))
        .fold(0, i64::saturating_add)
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

/// Raids the nest of `area`; returns its patron.
///
/// # Errors
///
/// Refuses an unknown area and too few idle fighters.
pub fn raid(world: &mut World, terms: &Terms<'_>, player: PlayerId, area: u32) -> Result<Option<PlayerId>, Refusal> {
    let found = world.trade.areas.get(&area).ok_or(Refusal::UnknownArea)?;
    let (pressure, patron) = (found.pressure, found.patron);
    let needed = fighters_needed(terms, pressure);
    let have = fighters(world, player);
    if have < needed {
        return Err(Refusal::FewFighters { needed, have });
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
