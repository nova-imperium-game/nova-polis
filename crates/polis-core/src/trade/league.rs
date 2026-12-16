//! The league of ideas section 91 (#144): a guild with the doctrine Hanse.
//! Its cohesion rises with the exclusive rights its members hold and falls
//! where members sell the same good in one market and so undercut each
//! other; from `trade.league_share_cohesion` on, the members share their
//! exclusive rights. The cohesion follows from the state, it keeps no
//! history.

use std::collections::{BTreeMap, BTreeSet};

use polis_config::Param;

use super::hanse::sellers;
use super::{Target, Terms};
use crate::guilds::{Doctrine, GuildId, guild_of};
use crate::universe::{Good, SystemRef};
use crate::world::{PlayerId, World};

/// The cohesion of a league and its parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cohesion {
    /// The cohesion, between 0 and `trade.league_cohesion_max`.
    pub value: i64,
    /// Exclusive rights the members hold now.
    pub rights: i64,
    /// Markets and goods in which two members or more sell.
    pub undercuts: i64,
    /// Whether the members share their rights.
    pub shared: bool,
}

/// The league of `player`: its guild, if that has the doctrine Hanse.
#[must_use]
pub fn league_of(world: &World, player: PlayerId) -> Option<GuildId> {
    guild_of(world, player).filter(|found| {
        world
            .guilds
            .get(found)
            .is_some_and(|guild| guild.doctrine == Doctrine::Hanse)
    })
}

fn members(world: &World, league: GuildId) -> BTreeSet<PlayerId> {
    world
        .guilds
        .get(&league)
        .map_or_else(BTreeSet::new, |guild| guild.members.keys().copied().collect())
}

/// The markets and goods in which two members of `league` or more sell.
#[must_use]
pub fn undercut(world: &World, league: GuildId) -> Vec<(SystemRef, Good)> {
    let members = members(world, league);
    let mut markets: BTreeSet<(SystemRef, Good)> = BTreeSet::new();
    for route in world.trade.routes.values() {
        if let Target::World(place) = &route.target
            && members.contains(&route.owner)
        {
            markets.insert((place.system_ref(), route.good));
        }
    }
    markets
        .into_iter()
        .filter(|(market, good)| {
            sellers(world, *market, *good)
                .iter()
                .filter(|seller| members.contains(seller))
                .count()
                > 1
        })
        .collect()
}

/// The cohesion of `league`.
#[must_use]
pub fn cohesion(world: &World, terms: &Terms<'_>, league: GuildId) -> Cohesion {
    let members = members(world, league);
    let rights = world
        .trade
        .hanse
        .rights
        .iter()
        .filter(|found| members.contains(&found.holder) && found.until > terms.moment())
        .count();
    let rights = i64::try_from(rights).unwrap_or(i64::MAX);
    let undercuts = i64::try_from(undercut(world, league).len()).unwrap_or(i64::MAX);
    let value = (terms.value(Param::TradeLeagueCohesionBase)
        + rights.saturating_mul(terms.value(Param::TradeLeagueCohesionPerRight))
        - undercuts.saturating_mul(terms.value(Param::TradeLeagueCohesionPerUndercut)))
    .clamp(0, terms.value(Param::TradeLeagueCohesionMax));
    Cohesion {
        value,
        rights,
        undercuts,
        shared: value >= terms.value(Param::TradeLeagueShareCohesion),
    }
}

/// Whether `player` may use the exclusive right of `holder`: both are in
/// one league that shares its rights.
#[must_use]
pub fn shares_with(world: &World, terms: &Terms<'_>, player: PlayerId, holder: PlayerId) -> bool {
    let Some(league) = league_of(world, player) else {
        return false;
    };
    league_of(world, holder) == Some(league) && cohesion(world, terms, league).shared
}

/// The rights of the members of `league` per holder, for the window.
#[must_use]
pub fn rights_by_holder(world: &World, terms: &Terms<'_>, league: GuildId) -> BTreeMap<PlayerId, i64> {
    let members = members(world, league);
    let mut counts = BTreeMap::new();
    for found in &world.trade.hanse.rights {
        if members.contains(&found.holder) && found.until > terms.moment() {
            *counts.entry(found.holder).or_insert(0) += 1;
        }
    }
    counts
}
