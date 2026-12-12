//! The strategies of the bots. Each bot picks a command of the systems its
//! strategy cares about; a refusal of a system that is not built is counted.

use polis_core::research::{Order, Project, TREE};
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
            Strategy::Warlord => &[System::Fleets, System::Pirates, System::Missions, System::Relations],
            Strategy::Diplomat => &[System::Influence, System::Relations, System::Court, System::Succession],
            Strategy::Miner => &[System::Ordal, System::Gates, System::Trade, System::Fleets],
        }
    }

    /// The command of this step for `player` in `world`.
    pub fn decide(self, random: &mut Rng, player: PlayerId, world: &World) -> Command {
        let systems = self.systems();
        let pick = usize::try_from(random.below(systems.len() as u64)).unwrap_or_default();
        match systems[pick] {
            System::Research => research(player, world),
            system => Command::Act(Act {
                system,
                verb: "act".to_owned(),
            }),
        }
    }
}

/// The system a command belongs to.
#[must_use]
pub fn system_of(command: &Command) -> Option<System> {
    match command {
        Command::Act(act) => Some(act.system),
        Command::Research(_) => Some(System::Research),
        _ => None,
    }
}

/// A researcher: the first research of the tree that is ready, else the next
/// level of Astronomie.
fn research(player: PlayerId, world: &World) -> Command {
    let ready = TREE
        .iter()
        .map(|node| node.tech)
        .find(|tech| world.research.ready(&world.universe, player, *tech).is_ok());
    let project = ready.map_or_else(
        || Project::Astronomy(polis_core::research::astronomy(world, player) + 1),
        Project::Tech,
    );
    Command::Research(Order::Start { player, project })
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
                let command = strategy.decide(&mut rng, PlayerId(1), &world);
                assert!(strategy.systems().contains(&system_of(&command).unwrap()));
            }
        }
    }
}
