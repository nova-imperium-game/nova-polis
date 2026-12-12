//! How long a flight takes with and without a gate (sections 35 and 39):
//! slow inside a system, nine times the cruise between two gates, a charge
//! by mass before the jump and a cool-down after it.

use polis_config::{GameMs, Param, Settings};

use super::{Gate, drift, milli, share_of};
use crate::universe::{PER_MILLE, SystemRef, Universe};

/// The legs of a passage through a gate, in ms of game time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Passage {
    /// The whole flight without the gate, at cruise.
    pub cruise: i64,
    /// Planet to gate and gate to planet together.
    pub system: i64,
    /// Charging by mass.
    pub charge: i64,
    /// Between the gates.
    pub jump: i64,
    /// After the exit.
    pub cooldown: i64,
}

impl Passage {
    /// The whole flight with the gate.
    #[must_use]
    pub fn with_gate(&self) -> i64 {
        self.system + self.charge + self.jump + self.cooldown
    }
}

/// The time of a cruise over `distance` map units.
#[must_use]
pub fn cruise(settings: &Settings, moment: GameMs, distance: i64) -> i64 {
    distance.saturating_mul(settings.value(Param::GatesCruiseMs, moment)) / PER_MILLE
}

/// A passage of `mass` tonnes from `from` through `gate`; `None` when the
/// gate does not start there. A slow gate (below `gates.slow_below`) charges
/// longer; a hacked passage is slower still.
#[must_use]
pub fn passage(
    universe: &Universe,
    settings: &Settings,
    moment: GameMs,
    gate: &Gate,
    from: SystemRef,
    mass: i64,
    hacked: bool,
) -> Option<Passage> {
    let value = |param| settings.value(param, moment);
    let side = gate.side(from)?;
    let target = gate.other_end(from)?;
    let distance = drift::distance(universe, settings, moment, from, target)?;
    let full = cruise(settings, moment, distance);
    let slow = side.condition < milli(value(Param::GatesSlowBelow));
    let mut charge = mass.saturating_mul(value(Param::GatesChargeMsPerTon));
    if slow {
        charge = share_of(charge, value(Param::GatesSlowCharge));
    }
    let mut jump = full / value(Param::GatesGateSpeed).max(1);
    if hacked {
        charge = share_of(charge, value(Param::GatesHackSlowdown));
        jump = share_of(jump, value(Param::GatesHackSlowdown));
    }
    Some(Passage {
        cruise: full,
        system: value(Param::GatesSystemLegMs) + value(Param::GatesSystemLegMs),
        charge,
        jump,
        cooldown: value(Param::GatesCooldownMs),
    })
}
