//! The sun of a system: the Dyson swarm that one realm builds around it
//! (§3, §12) and the astrophages that eat its light (§3, §51). Both change
//! the light the Sonnenkathedralen of the system's worlds work with.

use polis_config::{GameMs, Param, Settings};

use super::Research;
use super::tree::Tech;
use crate::rng::Rng;
use crate::universe::{PER_MILLE, Price, SystemRef, Universe};
use crate::world::{PlayerId, World};

/// To whom the owner of a swarm releases its energy (§12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Group {
    /// The members of the own guild.
    Guild,
    /// The friends.
    Friends,
}

impl Group {
    /// The code of the window action.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Group::Guild => "gilde",
            Group::Friends => "freunde",
        }
    }

    /// The group with this code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        [Group::Guild, Group::Friends]
            .into_iter()
            .find(|group| group.code() == code)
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
        }
    }

    pub(crate) fn set_share(&mut self, group: Group, released: bool) {
        match group {
            Group::Guild => self.guild = released,
            Group::Friends => self.friends = released,
        }
    }

    /// Whether the worlds of `other` in the system get the energy.
    #[must_use]
    pub fn feeds(&self, other: PlayerId) -> bool {
        other == self.owner
            || [Group::Guild, Group::Friends]
                .into_iter()
                .any(|group| self.shares(group) && bonded(group, self.owner, other))
    }
}

/// Whether `other` belongs to the `group` of `owner`. Guilds (B6) and
/// friends do not exist yet, so nobody does [U]; they hook in here.
#[must_use]
pub fn bonded(_group: Group, _owner: PlayerId, _other: PlayerId) -> bool {
    false
}

/// The astrophages in a system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Blight {
    /// Since when they eat the light.
    pub since: GameMs,
}

/// The light of each owned world in ‰: full light, more with Machina-Energetik
/// and a swarm that feeds it, less in the shadow of a foreign swarm and where
/// the astrophages eat.
pub fn relight(research: &Research, universe: &mut Universe, settings: &Settings, moment: GameMs) {
    let value = |param| settings.value(param, moment);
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
        if let Some(swarm) = research.swarms.get(&system).filter(|swarm| swarm.level > 0) {
            if swarm.feeds(owner) {
                light += value(Param::DysonEnergyPermille).saturating_mul(swarm.level);
            } else {
                light -= value(Param::DysonShadowPermille).saturating_mul(swarm.level);
            }
        }
        if research.blights.contains_key(&system) {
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
    let mut random = Rng::new(seed ^ u64::try_from(moment.0).unwrap_or(0));
    let pick = usize::try_from(random.below(u64::try_from(capitals.len()).unwrap_or(0))).unwrap_or(0);
    if let Some(system) = capitals.get(pick) {
        world.research.blights.insert(*system, Blight { since: moment });
    }
}
