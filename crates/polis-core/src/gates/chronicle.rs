//! What the Herold tells and the chronicle keeps of the gates and of Ordal:
//! facts that happen in a pulse, without a command of a player.

use polis_config::GameMs;

use super::GateId;
use crate::universe::SystemRef;
use crate::world::PlayerId;

/// A fact of the chronicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Entry {
    /// When it happened.
    pub happened: GameMs,
    /// What.
    pub what: What,
}

/// What happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum What {
    /// The wear of a side became visible.
    Visible {
        /// The gate.
        gate: GateId,
        /// The side.
        side: SystemRef,
    },
    /// A side became risky: jumps may lose ships.
    Risky {
        /// The gate.
        gate: GateId,
        /// The side.
        side: SystemRef,
    },
    /// A gate broke; it stays as a wreck.
    Collapsed {
        /// The gate.
        gate: GateId,
    },
    /// A gate was finished.
    Opened {
        /// The gate.
        gate: GateId,
    },
    /// A stream of dark matter is mined out and carries no route.
    StreamDry {
        /// One galaxy.
        first: u32,
        /// The other.
        second: u32,
    },
    /// A lock was hacked.
    Hacked {
        /// The gate.
        gate: GateId,
        /// Who.
        player: PlayerId,
    },
    /// A hack met a fleet of the guild.
    Clash {
        /// The gate.
        gate: GateId,
        /// Who.
        player: PlayerId,
    },
    /// Ordal seethes.
    Seethes,
    /// The miners of Ordal rise.
    Rises,
    /// The uprising ended.
    Calmed,
    /// The uprising won: Ordal belongs to the Schürferbund, a wave of
    /// uprisings goes out.
    Won,
    /// The main guild went on strike: its gates are shut.
    Strike,
    /// The strike of the main guild is over.
    StrikeEnded,
    /// Ordal changed hands.
    Taken {
        /// The new holder; `None` is the Schürferbund.
        player: Option<PlayerId>,
    },
}
