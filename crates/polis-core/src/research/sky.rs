//! The sun of a system: the Dyson swarm that one realm builds around it
//! (§3, §12) and the astrophages that eat its light (§3, §51). Both change
//! the light the Sonnenkathedralen of the system's worlds work with.

use polis_config::{GameMs, Param, Settings};

use std::collections::BTreeMap;

use super::tree::Tech;
use crate::friends::Friends;
use crate::guilds::{Guild, GuildId};
use crate::rng::Rng;
use crate::universe::{PER_MILLE, Price, SystemRef};
use crate::world::{PlayerId, World};

/// To whom the owner of a swarm releases its energy (§12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Group {
    /// The members of the own guild.
    Guild,
    /// The friends.
    Friends,
    /// Whoever buys a share: a realm with a world in the system pays
    /// `dyson.share_adamant` per level for `dyson.share_ms` of energy.
    Sale,
}

/// Every group, in the order of the window.
pub const GROUPS: &[Group] = &[Group::Guild, Group::Friends, Group::Sale];

impl Group {
    /// The code of the window action.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Group::Guild => "gilde",
            Group::Friends => "freunde",
            Group::Sale => "verkauf",
        }
    }

    /// The group with this code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        GROUPS.iter().copied().find(|group| group.code() == code)
    }
}

/// A Dyson swarm: a monument, one per star.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Swarm {
    /// The realm that built it.
    pub owner: PlayerId,
    /// The level done (0 while the first is built).
    pub level: i64,
    /// When the level being built is done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub building: Option<GameMs>,
    /// Released to the guild.
    #[serde(default)]
    pub guild: bool,
    /// Released to the friends.
    #[serde(default)]
    pub friends: bool,
    /// Shares for sale.
    #[serde(default)]
    pub sale: bool,
}

impl Swarm {
    /// A swarm of `owner` before its first level.
    #[must_use]
    pub fn new(owner: PlayerId) -> Self {
        Self {
            owner,
            level: 0,
            building: None,
            guild: false,
            friends: false,
            sale: false,
        }
    }

    /// What level `level` costs.
    #[must_use]
    pub fn price(settings: &Settings, moment: GameMs, level: i64) -> Price {
        Price {
            adamant: settings.value(Param::DysonCostAdamant, moment).saturating_mul(level),
            psikristall: settings
                .value(Param::DysonCostPsikristall, moment)
                .saturating_mul(level),
        }
    }

    /// How long level `level` takes, in ms of game time.
    #[must_use]
    pub fn duration(settings: &Settings, moment: GameMs, level: i64) -> i64 {
        settings.value(Param::DysonDurationMs, moment).saturating_mul(level)
    }

    /// Whether the energy is released to `group`.
    #[must_use]
    pub fn shares(&self, group: Group) -> bool {
        match group {
            Group::Guild => self.guild,
            Group::Friends => self.friends,
            Group::Sale => self.sale,
        }
    }

    /// Releases the energy to `group`, or takes it back.
    pub fn set_share(&mut self, group: Group, released: bool) {
        match group {
            Group::Guild => self.guild = released,
            Group::Friends => self.friends = released,
            Group::Sale => self.sale = released,
        }
    }

    /// What a share of `dyson.share_ms` costs at this level.
    #[must_use]
    pub fn share_price(&self, settings: &Settings, moment: GameMs) -> Price {
        Price {
            adamant: settings
                .value(Param::DysonShareAdamant, moment)
                .saturating_mul(self.level),
            psikristall: 0,
        }
    }

    /// Whether the worlds of `other` around `system` get the energy: the
    /// owner's always, a group's while released to it, a buyer's while its
    /// share runs.
    #[must_use]
    pub fn feeds(&self, system: SystemRef, other: PlayerId, bonds: &Bonds<'_>) -> bool {
        other == self.owner
            || bonds.bought(system, other).is_some()
            || [Group::Guild, Group::Friends]
                .into_iter()
                .any(|group| self.shares(group) && bonds.bonded(group, self.owner, other))
    }
}

/// The shares bought: per system, until when each buyer gets the energy.
pub type Sold = BTreeMap<SystemRef, BTreeMap<PlayerId, GameMs>>;

/// What ties realms together for a swarm: guilds, friends and bought
/// shares, read at `moment`.
#[derive(Clone, Copy, Debug)]
pub struct Bonds<'world> {
    guilds: &'world BTreeMap<GuildId, Guild>,
    friends: &'world Friends,
    sold: &'world Sold,
    moment: GameMs,
}

impl<'world> Bonds<'world> {
    /// The bonds of `world` at `moment`.
    #[must_use]
    pub fn within(world: &'world World, moment: GameMs) -> Self {
        Self {
            guilds: &world.guilds,
            friends: &world.friends,
            sold: &world.research.sold,
            moment,
        }
    }

    fn guild_of(&self, player: PlayerId) -> Option<GuildId> {
        self.guilds
            .iter()
            .find(|(_, guild)| guild.members.contains_key(&player))
            .map(|(id, _)| *id)
    }

    /// Whether `other` belongs to the `group` of `owner`: the same guild, a
    /// friend; nobody belongs to a sale.
    #[must_use]
    pub fn bonded(&self, group: Group, owner: PlayerId, other: PlayerId) -> bool {
        match group {
            Group::Guild => self
                .guild_of(owner)
                .is_some_and(|guild| self.guild_of(other) == Some(guild)),
            Group::Friends => self.friends.befriended(owner, other),
            Group::Sale => false,
        }
    }

    /// Until when the share `buyer` bought around `system` runs, while it
    /// runs.
    #[must_use]
    pub fn bought(&self, system: SystemRef, buyer: PlayerId) -> Option<GameMs> {
        self.sold
            .get(&system)
            .and_then(|buyers| buyers.get(&buyer))
            .copied()
            .filter(|until| *until > self.moment)
    }
}

/// The astrophages in a system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Blight {
    /// Since when they eat the light.
    pub since: GameMs,
    /// Whether they have spread from here (once, `astrophage.spread_ms`
    /// after they came).
    #[serde(default)]
    pub grown: bool,
}

impl Blight {
    /// Astrophages that have just come to a sun.
    #[must_use]
    pub fn new(since: GameMs) -> Self {
        Self { since, grown: false }
    }

    /// When they spread, if they still can.
    #[must_use]
    pub fn spreads_at(&self, settings: &Settings) -> Option<GameMs> {
        if self.grown {
            return None;
        }
        let when = GameMs(
            self.since
                .0
                .saturating_add(settings.value(Param::AstrophageSpreadMs, self.since)),
        );
        (settings.value(Param::AstrophageSpread, when) != 0).then_some(when)
    }
}

/// The light of each owned world in ‰: full light, more with Machina-Energetik
/// and a swarm that feeds it, less in the shadow of a foreign swarm and where
/// the astrophages eat.
pub fn relight(world: &mut World, settings: &Settings, moment: GameMs) {
    let value = |param| settings.value(param, moment);
    let World {
        research,
        universe,
        guilds,
        friends,
        ..
    } = world;
    let bonds = Bonds {
        guilds,
        friends,
        sold: &research.sold,
        moment,
    };
    for (place, planet) in &mut universe.planets {
        let Some(owner) = planet.owner else {
            planet.light_permille = PER_MILLE;
            continue;
        };
        let system = place.system_ref();
        let mut light = PER_MILLE;
        if research
            .realms
            .get(&owner)
            .is_some_and(|studies| studies.knows(Tech::Energetics))
        {
            light += value(Param::ResearchEnergeticsPermille);
        }
        if let Some(swarm) = research.swarms.get(&system) {
            if swarm.feeds(system, owner, &bonds) {
                light += value(Param::DysonEnergyPermille).saturating_mul(swarm.level);
            } else {
                light -= value(Param::DysonShadowPermille).saturating_mul(swarm.level);
            }
        }
        let shielded = research
            .realms
            .get(&owner)
            .is_some_and(|studies| studies.knows(Tech::Antidote));
        if research.blights.contains_key(&system) && !shielded {
            light -= value(Param::AstrophageEnergyLossPermille);
        }
        planet.light_permille = light.max(0);
    }
}

/// The astrophages come: they eat the sun of one capital, drawn from the
/// seed of the universe, so every machine draws the same.
pub(crate) fn strike(world: &mut World, settings: &Settings, moment: GameMs) {
    world.research.struck = true;
    let capitals: Vec<SystemRef> = world
        .players
        .values()
        .filter_map(|player| player.capital.map(crate::universe::Place::system_ref))
        .collect();
    let seed = u64::try_from(settings.value(Param::UniverseSeed, moment)).unwrap_or(0);
    let mut random = Rng::new(seed.wrapping_add(u64::try_from(moment.0).unwrap_or(0)));
    let pick = usize::try_from(random.below(u64::try_from(capitals.len()).unwrap_or(0))).unwrap_or(0);
    if let Some(system) = capitals.get(pick) {
        world.research.blights.insert(*system, Blight::new(moment));
    }
}

/// The astrophages spread: every blight whose time has come infests the
/// nearest system with an owned world that is not eaten yet and not
/// protected (all its owners know the antidote), at the moment its time came.
/// The new blight spreads again after the same time; the old one only once.
pub(crate) fn spread(world: &mut World, settings: &Settings, moment: GameMs) {
    loop {
        let soonest = world
            .research
            .blights
            .iter()
            .filter_map(|(system, blight)| blight.spreads_at(settings).map(|when| (when, *system)))
            .filter(|(when, _)| *when <= moment)
            .min();
        let Some((when, from)) = soonest else {
            return;
        };
        let target = target_of(world, from);
        if let Some(blight) = world.research.blights.get_mut(&from) {
            blight.grown = true;
        }
        if let Some(system) = target {
            world.research.blights.insert(system, Blight::new(when));
        }
    }
}

fn target_of(world: &World, from: SystemRef) -> Option<SystemRef> {
    let spot = |system: SystemRef| world.universe.systems.get(&system).map(|star| (star.east, star.south));
    let (east, south) = spot(from)?;
    let reach = |system: SystemRef| {
        spot(system).map(|(across, down)| {
            let (gap_east, gap_south) = (across - east, down - south);
            gap_east
                .saturating_mul(gap_east)
                .saturating_add(gap_south.saturating_mul(gap_south))
        })
    };
    let mut open: BTreeMap<SystemRef, bool> = BTreeMap::new();
    for (place, planet) in &world.universe.planets {
        let Some(owner) = planet.owner else {
            continue;
        };
        let unprotected = !world
            .research
            .realms
            .get(&owner)
            .is_some_and(|studies| studies.knows(Tech::Antidote));
        let system = place.system_ref();
        *open.entry(system).or_insert(false) |= unprotected;
    }
    open.into_iter()
        .filter(|(system, unprotected)| *unprotected && !world.research.blights.contains_key(system))
        .filter_map(|(system, _)| reach(system).map(|span| (span, system)))
        .min()
        .map(|(_, system)| system)
}
