//! The strategies of the bots. Each bot picks a command of the systems its
//! strategy cares about; a refusal of a system that is not built is counted.

pub mod intel;

use polis_core::rng::Rng;
use polis_core::{Act, Command, GameMs, PlayerId, System, World};

/// A way to play.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Strategy {
    /// Grows worlds and research.
    Builder,
    /// Lives from routes and markets.
    Trader,
    /// Takes by force.
    Warlord,
    /// Wins by influence and court.
    Diplomat,
    /// Goes for Ordal and its Richtquarz.
    Miner,
}

impl Strategy {
    /// Every strategy; the seats of a round take them in turn.
    pub const ALL: &[Strategy] = &[
        Strategy::Builder,
        Strategy::Trader,
        Strategy::Warlord,
        Strategy::Diplomat,
        Strategy::Miner,
    ];

    /// The systems this strategy acts in.
    #[must_use]
    pub fn systems(self) -> &'static [System] {
        match self {
            Strategy::Builder => &[System::Research, System::Energy, System::Supply, System::MoodPolitics],
            Strategy::Trader => &[System::Trade, System::Gates, System::Pirates, System::Supply],
            Strategy::Warlord => &[
                System::Fleets,
                System::Pirates,
                System::Missions,
                System::Relations,
                System::Intel,
            ],
            Strategy::Diplomat => &[
                System::Influence,
                System::Relations,
                System::Court,
                System::Succession,
                System::Intel,
            ],
            Strategy::Miner => &[System::Ordal, System::Gates, System::Trade, System::Fleets],
        }
    }

    /// The command of this step: the bot of the picked system, or a bare
    /// act of a system that has no bot yet. `None` when the bot of a built
    /// system sees nothing to do.
    pub fn decide(self, world: &World, player: PlayerId, moment: GameMs, random: &mut Rng) -> Option<Command> {
        let systems = self.systems();
        let pick = usize::try_from(random.below(systems.len() as u64)).unwrap_or_default();
        match systems[pick] {
            System::Intel => intel::decide(world, player, moment, random),
            system => Some(Command::Act(Act {
                system,
                verb: "act".to_owned(),
            })),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_system_has_a_strategy_that_uses_it() {
        for system in System::ALL {
            assert!(
                Strategy::ALL.iter().any(|strategy| strategy.systems().contains(system)),
                "{system:?} has no bot"
            );
        }
    }

    #[test]
    fn a_bot_acts_in_its_own_systems() {
        let mut rng = Rng::new(3);
        let world = World::default();
        for strategy in Strategy::ALL {
            for _ in 0..20 {
                match strategy.decide(&world, PlayerId(1), GameMs(0), &mut rng) {
                    Some(Command::Act(act)) => assert!(strategy.systems().contains(&act.system)),
                    Some(Command::Intel(_)) | None => assert!(strategy.systems().contains(&System::Intel)),
                    Some(other) => panic!("{other:?}"),
                }
            }
        }
    }
}
