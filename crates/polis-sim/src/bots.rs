//! The strategies of the bots. Each bot picks a command of the systems its
//! strategy cares about; a refusal of a system that is not built is counted.

pub mod intel;

use polis_config::{GameMs, Settings};
use polis_core::research::{Order, Project, TREE, astronomy_stage};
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

    /// The command of this step: the bot of the picked system if it is built
    /// and finds something to do, else a bare act of the system.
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
        if system == System::GroundWar
            && let Some(order) = crate::ground::order(world, settings, moment, player, random)
        {
            return Command::Ground(order);
        }
        if system == System::Research {
            return research(player, world, settings, moment);
        }
        if system == System::Intel {
            return intel::decide(world, player, moment, random).unwrap_or_else(|| {
                Command::Act(Act {
                    system,
                    verb: "act".to_owned(),
                })
            });
        }
        crate::houses::decide(system, world, settings, moment, player, random)
            .or_else(|| crate::gate_bots::decide(system, world, settings, moment, player, random))
            .unwrap_or_else(|| {
                Command::Act(Act {
                    system,
                    verb: "act".to_owned(),
                })
            })
    }
}

/// A researcher: the first research of the tree that is ready, else the next
/// level of Astronomie. While one runs or the capital cannot pay, the bot
/// plans instead: it makes that research its goal, so that no order is
/// refused.
fn research(player: PlayerId, world: &World, settings: &Settings, moment: GameMs) -> Command {
    let ready = TREE
        .iter()
        .map(|node| node.tech)
        .find(|tech| world.research.ready(&world.universe, player, *tech).is_ok());
    let (project, price) = if let Some(tech) = ready {
        (Project::Tech(tech), Some(tech.price(settings, moment)))
    } else {
        let level = polis_core::research::astronomy(world, player) + 1;
        let stage = astronomy_stage(settings, moment, level);
        (Project::Astronomy(level), stage.map(|stage| stage.price))
    };
    let affordable = price.is_some_and(|price| {
        world
            .players
            .get(&player)
            .and_then(|seat| seat.capital)
            .and_then(|capital| world.universe.planets.get(&capital))
            .is_some_and(|planet| planet.affords(price))
    });
    let running = world.research.studies_of(player).running.is_some();
    let order = if running || !affordable {
        Order::Goal { player, tech: ready }
    } else {
        Order::Start { player, project }
    };
    Command::Research(order)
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
                assert!(strategy.systems().contains(&command.system().unwrap()));
                if let Command::Ground(_) = command {
                    ground += 1;
                    assert_eq!(*strategy, Strategy::Warlord);
                }
            }
        }
        assert!(ground > 0, "the warlord goes to war");
    }

    fn realm() -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        (world, settings)
    }

    fn fill(world: &mut World, amount: i64) {
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let planet = world.universe.planets.get_mut(&capital).unwrap();
        planet.stock.insert(polis_core::universe::Good::Adamant, amount);
        planet.stock.insert(polis_core::universe::Good::Psikristall, amount);
    }

    #[test]
    fn the_researcher_starts_when_it_can_and_plans_when_it_cannot() {
        let (mut world, settings) = realm();
        let lea = PlayerId(1);
        fill(&mut world, 0);
        let poor = research(lea, &world, &settings, GameMs(0));
        assert!(
            matches!(poor, Command::Research(Order::Goal { tech: Some(_), .. })),
            "{poor:?}"
        );
        fill(&mut world, i64::MAX / 4);
        let rich = research(lea, &world, &settings, GameMs(0));
        assert!(
            matches!(
                rich,
                Command::Research(Order::Start {
                    project: Project::Tech(_),
                    ..
                })
            ),
            "{rich:?}"
        );
        world.apply(&settings, GameMs(0), &rich).unwrap();
        let busy = research(lea, &world, &settings, GameMs(0));
        assert!(matches!(busy, Command::Research(Order::Goal { .. })), "{busy:?}");
    }

    #[test]
    fn with_the_tree_done_the_researcher_looks_further() {
        let (mut world, settings) = realm();
        let lea = PlayerId(1);
        fill(&mut world, i64::MAX / 4);
        let studies = world.research.realms.entry(lea).or_default();
        studies.done.extend(TREE.iter().map(|node| node.tech));
        studies.astronomy = 2;
        let command = research(lea, &world, &settings, GameMs(0));
        assert_eq!(
            command,
            Command::Research(Order::Start {
                player: lea,
                project: Project::Astronomy(3)
            })
        );
    }
}
