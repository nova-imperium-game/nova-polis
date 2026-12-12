//! The strategies of the bots. Each bot picks a command of the systems its
//! strategy cares about; a refusal of a system that is not built is counted.

use polis_config::{GameMs, Settings};
use polis_core::rng::Rng;
use polis_core::{Act, Command, PlayerId, System, World};

use crate::gate_bots;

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
            Strategy::Warlord => &[System::Fleets, System::Pirates, System::Missions, System::Relations],
            Strategy::Diplomat => &[System::Influence, System::Relations, System::Court, System::Succession],
            Strategy::Miner => &[System::Ordal, System::Gates, System::Trade, System::Fleets],
        }
    }

    /// The command of this step.
    pub fn decide(self, random: &mut Rng) -> Command {
        let systems = self.systems();
        let pick = usize::try_from(random.below(systems.len() as u64)).unwrap_or_default();
        Command::Act(Act {
            system: systems[pick],
            verb: "act".to_owned(),
        })
    }

    /// The command of this step in `world`: a real order where the system of
    /// the step is built and offers one, else the bare act of [`Self::decide`].
    pub fn command(
        self,
        world: &World,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        random: &mut Rng,
    ) -> Command {
        let bare = self.decide(random);
        let order = match &bare {
            Command::Act(act) if act.system == System::Gates => {
                gate_bots::gates_order(world, settings, moment, player, random)
            }
            Command::Act(act) if act.system == System::Ordal => {
                gate_bots::ordal_order(world, settings, moment, player, random)
            }
            _ => None,
        };
        order.unwrap_or(bare)
    }
}

/// The system a command of a bot belongs to.
#[must_use]
pub fn system_of(command: &Command) -> Option<System> {
    match command {
        Command::Act(act) => Some(act.system),
        Command::Gates(_) => Some(System::Gates),
        Command::Ordal(_) => Some(System::Ordal),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_miner_gives_real_orders_of_ordal_and_the_gates() {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let mut rng = Rng::new(4);
        let mut systems = Vec::new();
        for _ in 0..40 {
            let command = Strategy::Miner.command(&world, &settings, GameMs(0), PlayerId(1), &mut rng);
            let system = system_of(&command).unwrap();
            if matches!(command, Command::Gates(_) | Command::Ordal(_)) && !systems.contains(&system) {
                systems.push(system);
            }
        }
        systems.sort();
        assert_eq!(systems, vec![System::Ordal, System::Gates]);
        assert_eq!(system_of(&Command::Join { name: "Tom".to_owned() }), None);
    }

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
        for strategy in Strategy::ALL {
            for _ in 0..20 {
                let Command::Act(act) = strategy.decide(&mut rng) else {
                    panic!("not an act")
                };
                assert!(strategy.systems().contains(&act.system));
            }
        }
    }
}
