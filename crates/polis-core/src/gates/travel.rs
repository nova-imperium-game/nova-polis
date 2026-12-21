//! How long a flight takes with and without a gate (sections 35 and 39):
//! slow inside a system, nine times the cruise between two gates, a charge
//! by mass before the jump and a cool-down after it.

use polis_config::{GameMs, Param, Settings};

use super::{Gate, GateId, Gates, drift, guild, milli, share_of};
use crate::universe::{PER_MILLE, SystemRef, Universe};
use crate::world::PlayerId;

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

/// A way between two galaxies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// A bridge that carries `player`; `hacked` when the lock was broken.
    Bridge {
        /// The bridge.
        gate: GateId,
        /// Whether `player` passes by a hacked lock.
        hacked: bool,
    },
    /// A stream of dark matter between the galaxies.
    Stream {
        /// The smaller galaxy.
        first: u32,
        /// The other.
        second: u32,
    },
}

/// The ways between the galaxies `first` and `second` that `player` may use:
/// open bridges (a locked one only for its guild or after a hack) and streams
/// that still carry; a collapsed bridge or a dry stream is no way.
#[must_use]
pub fn ways(gates: &Gates, moment: GameMs, first: u32, second: u32, player: PlayerId) -> Vec<Way> {
    let pair = (first.min(second), first.max(second));
    let mut found: Vec<Way> = gates
        .gates
        .iter()
        .filter(|(_, gate)| gate.span.needs_quartz() && gate.is_open() && gate.galaxies() == pair)
        .filter(|(_, gate)| gates.strike_at(moment).is_none() || gate.keeper != guild::MAIN)
        .filter_map(|(id, gate)| {
            let member = gates
                .guilds
                .get(&gate.keeper)
                .is_some_and(|kept| kept.members.contains(&player));
            let hacked = gate.locked && gate.hackers.contains(&player);
            (!gate.locked || member || hacked).then_some(Way::Bridge {
                gate: *id,
                hacked: hacked && !member,
            })
        })
        .collect();
    found.extend(
        gates
            .streams
            .iter()
            .filter(|stream| {
                stream.carries() && (stream.first.min(stream.second), stream.first.max(stream.second)) == pair
            })
            .map(|_| Way::Stream {
                first: pair.0,
                second: pair.1,
            }),
    );
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gates::tests::{LEA, TOM, fixture};

    #[test]
    fn a_dry_stream_and_a_collapsed_or_locked_bridge_are_no_way() {
        let (mut world, _) = fixture();
        let bridge = world
            .gates
            .gates
            .iter()
            .find(|(_, gate)| gate.span.needs_quartz())
            .map(|(id, gate)| (*id, gate.galaxies()))
            .unwrap();
        let (id, (first, second)) = bridge;
        assert!(
            ways(&world.gates, GameMs(0), first, second, LEA).contains(&Way::Bridge {
                gate: id,
                hacked: false
            })
        );
        assert!(
            ways(&world.gates, GameMs(0), first, 3, LEA)
                .iter()
                .all(|step| !matches!(step, Way::Bridge { .. })),
            "a bridge between other galaxies is no way"
        );
        world.gates.gates.get_mut(&id).unwrap().locked = true;
        assert!(
            !ways(&world.gates, GameMs(0), first, second, LEA).contains(&Way::Bridge {
                gate: id,
                hacked: false
            })
        );
        world.gates.gates.get_mut(&id).unwrap().hackers.insert(TOM);
        assert!(ways(&world.gates, GameMs(0), second, first, TOM).contains(&Way::Bridge { gate: id, hacked: true }));
        world.gates.gates.get_mut(&id).unwrap().locked = false;
        assert!(
            ways(&world.gates, GameMs(0), first, second, TOM).contains(&Way::Bridge {
                gate: id,
                hacked: false
            })
        );
        world.gates.strike = Some(crate::gates::Strike {
            ends: GameMs(1),
            voted: 1,
            members: 1,
        });
        assert!(
            ways(&world.gates, GameMs(0), first, second, TOM)
                .iter()
                .all(|step| !matches!(step, Way::Bridge { .. })),
            "no bridge of the main guild during a strike"
        );
        assert!(
            ways(&world.gates, GameMs(1), first, second, TOM).contains(&Way::Bridge {
                gate: id,
                hacked: false
            }),
            "the strike is over at its end"
        );
        world.gates.gates.get_mut(&id).unwrap().keeper = guild::PILOTS;
        assert!(
            ways(&world.gates, GameMs(0), first, second, TOM).contains(&Way::Bridge {
                gate: id,
                hacked: false
            })
        );
        world.gates.gates.get_mut(&id).unwrap().keeper = guild::MAIN;
        world.gates.strike = None;
        world.gates.gates.get_mut(&id).unwrap().stage = crate::gates::Stage::Wreck;
        assert!(
            ways(&world.gates, GameMs(0), first, second, TOM)
                .iter()
                .all(|way| !matches!(way, Way::Bridge { .. }))
        );
        world.gates.streams.push(crate::gates::Stream {
            first: 1,
            second: 3,
            matter: 1,
        });
        assert_eq!(
            ways(&world.gates, GameMs(0), 3, 1, LEA),
            vec![Way::Stream { first: 1, second: 3 }]
        );
        world.gates.streams[0].matter = 0;
        assert_eq!(ways(&world.gates, GameMs(0), 1, 3, LEA), Vec::new());
    }
}
