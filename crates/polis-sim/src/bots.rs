//! The strategies of the bots. Each bot picks a command of the systems its
//! strategy cares about; a refusal of a system that is not built is counted.

use polis_core::rng::Rng;
use polis_core::{Act, Command, GameMs, PlayerId, Settings, System, World};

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

    /// The system and command of this step: a real order where the system is
    /// built (mood and politics, court), else a bare act that counts as not built.
    pub fn decide(
        self,
        world: &World,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        random: &mut Rng,
    ) -> Option<(System, Command)> {
        let systems = self.systems();
        let pick = usize::try_from(random.below(systems.len() as u64)).unwrap_or_default();
        let system = systems[pick];
        if matches!(system, System::MoodPolitics | System::Court) {
            return crate::politics::command(world, settings, moment, player, system, random)
                .map(|command| (system, command));
        }
        Some((
            system,
            Command::Act(Act {
                system,
                verb: "act".to_owned(),
            }),
        ))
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
        for strategy in Strategy::ALL {
            for _ in 0..20 {
                if let Some((system, command)) = strategy.decide(&world, &settings, GameMs(0), PlayerId(1), &mut rng) {
                    assert!(strategy.systems().contains(&system));
                    if let Command::Act(act) = command {
                        assert_eq!(act.system, system);
                    }
                }
            }
        }
    }
}
