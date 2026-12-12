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
            Strategy::Trader => &[
                System::Trade,
                System::Gates,
                System::Pirates,
                System::Supply,
                System::Guilds,
            ],
            Strategy::Warlord => &[System::Fleets, System::Pirates, System::Missions, System::Relations],
            Strategy::Diplomat => &[
                System::Influence,
                System::Relations,
                System::Court,
                System::Succession,
                System::Guilds,
            ],
            Strategy::Miner => &[System::Ordal, System::Gates, System::Trade, System::Fleets],
        }
    }

    /// The command of this step: a system of the strategy, drawn, and what
    /// the bot does in it; `None` when a built system offers nothing to do.
    pub fn decide(
        self,
        random: &mut Rng,
        world: &World,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
    ) -> Option<Command> {
        let systems = self.systems();
        let pick = usize::try_from(random.below(systems.len() as u64)).unwrap_or_default();
        match systems[pick] {
            System::Missions => crate::guilds::mission(world, settings, moment, player, random),
            System::Guilds => crate::guilds::guild(world, moment, player, random),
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
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Bot".to_owned() })
            .unwrap();
        for strategy in Strategy::ALL {
            for _ in 0..20 {
                let Some(command) = strategy.decide(&mut rng, &world, &settings, GameMs(0), PlayerId(1)) else {
                    continue;
                };
                assert!(strategy.systems().contains(&command.system().unwrap()));
            }
        }
    }
}
