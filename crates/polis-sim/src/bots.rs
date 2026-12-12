//! The strategies of the bots. Each bot picks a command of the systems its
//! strategy cares about; a refusal of a system that is not built is counted.

use polis_config::{GameMs, Settings};
use polis_core::rng::Rng;
use polis_core::{Act, Command, PlayerId, System, World};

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
                System::GroundWar,
            ],
            Strategy::Diplomat => &[System::Influence, System::Relations, System::Court, System::Succession],
            Strategy::Miner => &[System::Ordal, System::Gates, System::Trade, System::Fleets],
        }
    }

    /// The command of this step: a real order in a built system, else a
    /// placeholder that the rules refuse as not built.
    pub fn decide(
        self,
        world: &World,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        random: &mut Rng,
    ) -> Command {
        let systems = self.systems();
        let pick = usize::try_from(random.below(systems.len() as u64)).unwrap_or_default();
        let system = systems[pick];
        let real = match system {
            System::GroundWar => crate::ground::order(world, settings, moment, player, random).map(Command::Ground),
            _ => None,
        };
        real.unwrap_or_else(|| {
            Command::Act(Act {
                system,
                verb: "act".to_owned(),
            })
        })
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
        let settings = Settings::defaults();
        let world = World::default();
        let mut ground = 0;
        for strategy in Strategy::ALL {
            for _ in 0..20 {
                let command = strategy.decide(&world, &settings, GameMs(0), PlayerId(1), &mut rng);
                let system = command.system().unwrap();
                assert!(strategy.systems().contains(&system));
                if let Command::Ground(_) = command {
                    ground += 1;
                    assert_eq!(*strategy, Strategy::Warlord);
                } else {
                    assert!(!system.built(), "a built system gets real orders");
                }
            }
        }
        assert!(ground > 0, "the warlord goes to war");
    }
}
