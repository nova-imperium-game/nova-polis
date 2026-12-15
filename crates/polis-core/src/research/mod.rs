//! Research, Astronomie, the Dyson swarm and the astrophages
//! (okf/features/research-astronomy.md, build plan B8).
//!
//! A realm researches one thing at a time and pays it from its capital. What
//! is running is done when its time has come: like the ticks it follows from
//! the time and is no event of its own. The world settles it exactly at that
//! moment (`World::advance`), so the energy a swarm brings counts from then.

use std::collections::{BTreeMap, BTreeSet};

use polis_config::{GameMs, Param, Settings};

pub mod ages;
pub mod astronomy;
pub mod sky;
pub mod tree;

pub use ages::{Era, STAGES, Stage, Step, guide, stage, stardate_tenths};
pub use astronomy::{AstroStage, astronomy_stage, deepest};
pub use sky::{Blight, Group, Swarm};
pub use tree::{Kind, Node, TREE, Tech};

use crate::universe::{Place, Price, SystemRef, Universe};
use crate::world::{Player, PlayerId, World};

/// What a realm researches: a research of the tree or the next level of
/// Astronomie.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Project {
    /// A research of the tree.
    Tech(Tech),
    /// The level of Astronomie.
    Astronomy(i64),
}

impl Project {
    /// The name, such as „Astronomie 2: Sektor“.
    #[must_use]
    pub fn label(self) -> String {
        match self {
            Project::Tech(tech) => tech.name().to_owned(),
            Project::Astronomy(level) => format!(
                "Astronomie {level}: {}",
                astronomy_stage(&Settings::defaults(), GameMs::default(), level).map_or("", |stage| stage.name)
            ),
        }
    }
}

/// A research that runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Running {
    /// What.
    pub project: Project,
    /// When it started.
    pub started: GameMs,
    /// When it is done.
    pub finishes: GameMs,
}

/// What one realm knows.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Studies {
    /// The researches done.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub done: BTreeSet<Tech>,
    /// The level of Astronomie done.
    #[serde(default)]
    pub astronomy: i64,
    /// What runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running: Option<Running>,
    /// The goal the tree leads to (§67).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<Tech>,
}

impl Studies {
    /// Whether `tech` is done.
    #[must_use]
    pub fn knows(&self, tech: Tech) -> bool {
        self.done.contains(&tech)
    }
}

/// The research of a round: every realm, the swarms and the astrophages.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Research {
    /// What each realm knows.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub realms: BTreeMap<PlayerId, Studies>,
    /// The Dyson swarms, one per star at most.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub swarms: BTreeMap<SystemRef, Swarm>,
    /// The suns the astrophages eat.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub blights: BTreeMap<SystemRef, Blight>,
    /// Whether the astrophages have come in this round.
    #[serde(default)]
    pub struck: bool,
}

/// What a player asks of research.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Order {
    /// Start a research or the next level of Astronomie.
    Start {
        /// Who.
        player: PlayerId,
        /// What.
        project: Project,
    },
    /// Set the goal of the tree, or clear it.
    Goal {
        /// Who.
        player: PlayerId,
        /// The goal.
        tech: Option<Tech>,
    },
    /// Build the next level of the Dyson swarm around the own sun.
    RaiseSwarm {
        /// Who.
        player: PlayerId,
    },
    /// Release the energy of the own swarm to a group, or take it back.
    Share {
        /// Who.
        player: PlayerId,
        /// To whom.
        group: Group,
        /// Released or not.
        released: bool,
    },
}

impl Order {
    /// The player who gives the order.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            Order::Start { player, .. }
            | Order::Goal { player, .. }
            | Order::RaiseSwarm { player }
            | Order::Share { player, .. } => *player,
        }
    }
}

/// What research did; the event of an accepted order.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Happened {
    /// A research started and was paid.
    Started {
        /// Who.
        player: PlayerId,
        /// What.
        project: Project,
        /// What it cost.
        price: Price,
        /// When it is done.
        finishes: GameMs,
    },
    /// The goal of the tree changed.
    GoalSet {
        /// Who.
        player: PlayerId,
        /// The goal.
        tech: Option<Tech>,
    },
    /// The next level of a swarm is being built.
    SwarmRaising {
        /// Whose.
        player: PlayerId,
        /// Around which star.
        system: SystemRef,
        /// The level when done.
        level: i64,
        /// What it cost.
        price: Price,
        /// When it is done.
        finishes: GameMs,
    },
    /// The energy of a swarm was released to a group or taken back.
    Shared {
        /// Whose.
        player: PlayerId,
        /// To whom.
        group: Group,
        /// Released or not.
        released: bool,
    },
}

impl Happened {
    /// The player who acted.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            Happened::Started { player, .. }
            | Happened::GoalSet { player, .. }
            | Happened::SwarmRaising { player, .. }
            | Happened::Shared { player, .. } => *player,
        }
    }
}

/// Why research refused an order.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Denied {
    /// The realm has no capital to pay from.
    #[error("Dein Reich hat keine Hauptwelt")]
    NoCapital,
    /// Something runs already.
    #[error("Es läuft schon eine Forschung: {0}")]
    Busy(String),
    /// Done already.
    #[error("Schon erforscht")]
    Done,
    /// A need is missing.
    #[error("Braucht zuerst: {0}")]
    Needs(String),
    /// Not the next level.
    #[error("Als Nächstes kommt Astronomie {0}")]
    NotNext(i64),
    /// No sun of the realm is eaten.
    #[error("Keine deiner Sonnen ist von Astrophagen befallen")]
    NoBlight,
    /// The capital does not pay.
    #[error("Zu teuer: {} Adamant und {} Psikristall nötig", .0.adamant, .0.psikristall)]
    CannotPay(Price),
    /// Another realm holds the monument of this star.
    #[error("Um diese Sonne steht schon ein Monument eines anderen Reiches")]
    Monument,
    /// The sphere is closed.
    #[error("Die Sphäre ist geschlossen")]
    Closed,
    /// The realm has no swarm.
    #[error("Du hast keinen Dyson-Schwarm")]
    NoSwarm,
}

/// The level of Astronomie of `player` (0 to [`deepest`]).
#[must_use]
pub fn astronomy(world: &World, player: PlayerId) -> i64 {
    world
        .research
        .realms
        .get(&player)
        .map_or(0, |studies| studies.astronomy)
}

/// Whether `player` has researched `tech`: what other systems ask before
/// they offer a ship, a building or a guild.
#[must_use]
pub fn knows(world: &World, player: PlayerId, tech: Tech) -> bool {
    world
        .research
        .realms
        .get(&player)
        .is_some_and(|studies| studies.knows(tech))
}

impl Research {
    /// What `player` knows; empty for a realm that has done nothing yet.
    #[must_use]
    pub fn studies_of(&self, player: PlayerId) -> Studies {
        self.realms.get(&player).cloned().unwrap_or_default()
    }

    /// Whether `tech` can be started by `player` now, else why not.
    ///
    /// # Errors
    ///
    /// Names the first reason against it.
    pub fn ready(&self, universe: &Universe, player: PlayerId, tech: Tech) -> Result<(), Denied> {
        let studies = self.studies_of(player);
        if studies.knows(tech) {
            return Err(Denied::Done);
        }
        let missing: Vec<&str> = tech
            .node()
            .needs
            .iter()
            .filter(|need| !studies.knows(**need))
            .map(|need| need.name())
            .collect();
        if !missing.is_empty() {
            return Err(Denied::Needs(missing.join(", ")));
        }
        if tech.node().astronomy == tree::AstronomyNeed::Deepest && studies.astronomy < deepest() {
            return Err(Denied::Needs(format!("Astronomie {}", deepest())));
        }
        if tech == Tech::Antidote && self.eaten_worlds(universe, player).is_empty() {
            return Err(Denied::NoBlight);
        }
        Ok(())
    }

    /// The way to the goal: every research it needs that is not done, needs
    /// first, the goal last.
    #[must_use]
    pub fn path(&self, player: PlayerId, goal: Tech) -> Vec<Tech> {
        let studies = self.studies_of(player);
        let mut wanted = BTreeSet::new();
        let mut open = vec![goal];
        while let Some(tech) = open.pop() {
            if !studies.knows(tech) && wanted.insert(tech) {
                open.extend(tech.node().needs.iter().copied());
            }
        }
        TREE.iter()
            .map(|node| node.tech)
            .filter(|tech| wanted.contains(tech))
            .collect()
    }

    /// The worlds of `player` whose sun the astrophages eat.
    #[must_use]
    pub fn eaten_worlds(&self, universe: &Universe, player: PlayerId) -> Vec<Place> {
        universe
            .worlds_of(player)
            .map(|(place, _)| *place)
            .filter(|place| self.blights.contains_key(&place.system_ref()))
            .collect()
    }

    /// The next moment something of research is due: a research or a swarm
    /// done, or the astrophages coming.
    #[must_use]
    pub fn next_due(&self, settings: &Settings, after: GameMs) -> Option<GameMs> {
        let running = self
            .realms
            .values()
            .filter_map(|studies| studies.running.map(|running| running.finishes));
        let swarms = self.swarms.values().filter_map(|swarm| swarm.building);
        let onset = (!self.struck).then(|| GameMs(settings.value(Param::AstrophageOnsetMs, after)));
        running.chain(swarms).chain(onset).min()
    }
}

impl World {
    /// Carries out an order of research.
    pub(crate) fn order_research(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        order: &Order,
    ) -> Result<Happened, Denied> {
        let happened = match *order {
            Order::Start { player, project } => self.start(settings, moment, player, project)?,
            Order::Goal { player, tech } => {
                self.research.realms.entry(player).or_default().goal = tech;
                Happened::GoalSet { player, tech }
            }
            Order::RaiseSwarm { player } => self.raise_swarm(settings, moment, player)?,
            Order::Share {
                player,
                group,
                released,
            } => {
                let swarm = self
                    .research
                    .swarms
                    .values_mut()
                    .find(|swarm| swarm.owner == player)
                    .ok_or(Denied::NoSwarm)?;
                swarm.set_share(group, released);
                Happened::Shared {
                    player,
                    group,
                    released,
                }
            }
        };
        sky::relight(&self.research, &mut self.universe, settings, moment);
        Ok(happened)
    }

    fn capital_of(&self, player: PlayerId) -> Result<Place, Denied> {
        self.players
            .get(&player)
            .and_then(|realm: &Player| realm.capital)
            .ok_or(Denied::NoCapital)
    }

    fn pay_from(&mut self, capital: Place, price: Price) -> Result<(), Denied> {
        let planet = self.universe.planets.get_mut(&capital).ok_or(Denied::NoCapital)?;
        if !planet.affords(price) {
            return Err(Denied::CannotPay(price));
        }
        planet.pay_price(price);
        Ok(())
    }

    fn start(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        project: Project,
    ) -> Result<Happened, Denied> {
        let capital = self.capital_of(player)?;
        let studies = self.research.studies_of(player);
        if let Some(running) = studies.running {
            return Err(Denied::Busy(running.project.label()));
        }
        let (price, duration) = match project {
            Project::Tech(tech) => {
                self.research.ready(&self.universe, player, tech)?;
                (tech.price(settings, moment), tech.duration(settings, moment))
            }
            Project::Astronomy(level) => {
                let next = studies.astronomy + 1;
                let stage = astronomy_stage(settings, moment, next).ok_or(Denied::Done)?;
                if level != next {
                    return Err(Denied::NotNext(next));
                }
                (stage.price, stage.duration_ms)
            }
        };
        self.pay_from(capital, price)?;
        let finishes = GameMs(moment.0.saturating_add(duration));
        self.research.realms.entry(player).or_default().running = Some(Running {
            project,
            started: moment,
            finishes,
        });
        Ok(Happened::Started {
            player,
            project,
            price,
            finishes,
        })
    }

    fn raise_swarm(&mut self, settings: &Settings, moment: GameMs, player: PlayerId) -> Result<Happened, Denied> {
        if !knows(self, player, Tech::DysonSwarm) {
            return Err(Denied::Needs(Tech::DysonSwarm.name().to_owned()));
        }
        let capital = self.capital_of(player)?;
        let system = capital.system_ref();
        let swarm = self
            .research
            .swarms
            .get(&system)
            .copied()
            .unwrap_or_else(|| Swarm::new(player));
        if swarm.owner != player {
            return Err(Denied::Monument);
        }
        if let Some(finishes) = swarm.building {
            return Err(Denied::Busy(format!("Dyson-Schwarm bis {}", finishes.0)));
        }
        let level = swarm.level + 1;
        if level > settings.value(Param::DysonLevels, moment) {
            return Err(Denied::Closed);
        }
        let price = Swarm::price(settings, moment, level);
        self.pay_from(capital, price)?;
        let finishes = GameMs(moment.0.saturating_add(Swarm::duration(settings, moment, level)));
        self.research.swarms.insert(
            system,
            Swarm {
                building: Some(finishes),
                ..swarm
            },
        );
        Ok(Happened::SwarmRaising {
            player,
            system,
            level,
            price,
            finishes,
        })
    }

    /// Settles what research has due by `moment`: researches done, swarms
    /// grown, the astrophages come; then the light of every world.
    pub(crate) fn settle_research(&mut self, settings: &Settings, moment: GameMs) {
        let finished: Vec<(PlayerId, Project)> = self
            .research
            .realms
            .iter()
            .filter_map(|(player, studies)| {
                studies
                    .running
                    .filter(|running| running.finishes <= moment)
                    .map(|running| (*player, running.project))
            })
            .collect();
        for (player, project) in finished {
            self.finish(settings, moment, player, project);
        }
        for swarm in self.research.swarms.values_mut() {
            if swarm.building.is_some_and(|done| done <= moment) {
                swarm.building = None;
                swarm.level += 1;
            }
        }
        if !self.research.struck && settings.value(Param::AstrophageOnsetMs, moment) <= moment.0 {
            sky::strike(self, settings, moment);
        }
        sky::relight(&self.research, &mut self.universe, settings, moment);
    }

    fn finish(&mut self, settings: &Settings, moment: GameMs, player: PlayerId, project: Project) {
        let home = self.players.get(&player).and_then(|realm| realm.capital);
        let studies = self.research.realms.entry(player).or_default();
        studies.running = None;
        match project {
            Project::Tech(tech) => {
                studies.done.insert(tech);
                if studies.goal == Some(tech) {
                    studies.goal = None;
                }
                if tech == Tech::Antidote {
                    for place in self.research.eaten_worlds(&self.universe, player) {
                        self.research.blights.remove(&place.system_ref());
                    }
                }
            }
            Project::Astronomy(level) => {
                studies.astronomy = studies.astronomy.max(level);
                if let Some(home) = home {
                    astronomy::reveal(&mut self.universe, settings, moment, player, home.system_ref(), level);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use polis_config::{GameMs, Param, Settings};

    use super::*;
    use crate::world::{Command, EventKind, Refusal};

    const START: GameMs = GameMs(5);

    fn round() -> (World, Settings, PlayerId) {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, START, &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        (world, settings, PlayerId(1))
    }

    fn rich(world: &mut World, player: PlayerId) {
        let capital = world.players[&player].capital.unwrap();
        let planet = world.universe.planets.get_mut(&capital).unwrap();
        planet.stock.insert(crate::Good::Adamant, 1_000_000_000_000);
        planet.stock.insert(crate::Good::Psikristall, 1_000_000_000_000);
    }

    fn order(
        world: &mut World,
        settings: &Settings,
        moment: GameMs,
        order: Order,
    ) -> Result<Vec<crate::Event>, Refusal> {
        world.apply(settings, moment, &Command::Research(order))
    }

    fn start(player: PlayerId, project: Project) -> Order {
        Order::Start { player, project }
    }

    #[test]
    fn a_research_is_paid_from_the_capital_and_done_when_its_time_has_come() {
        let (mut world, settings, lea) = round();
        let capital = world.players[&lea].capital.unwrap();
        let before = world.universe.planets[&capital].stock_of(crate::Good::Adamant);
        let events = order(
            &mut world,
            &settings,
            START,
            start(lea, Project::Tech(Tech::Communication1)),
        )
        .unwrap();
        let EventKind::Research(Happened::Started { price, finishes, .. }) = events.last().unwrap().kind else {
            panic!("not started: {events:?}")
        };
        assert_eq!(price, Tech::Communication1.price(&settings, START));
        let after = world.universe.planets[&capital].stock_of(crate::Good::Adamant);
        assert!(after < before, "paid from the capital");
        assert!(!knows(&world, lea, Tech::Communication1));
        let busy = order(
            &mut world,
            &settings,
            START,
            start(lea, Project::Tech(Tech::Energetics)),
        );
        assert!(matches!(busy, Err(Refusal::Research(Denied::Busy(_)))));
        let later = world.as_of(&settings, finishes);
        assert!(knows(&later, lea, Tech::Communication1));
        assert_eq!(later.research.studies_of(lea).running, None);
    }

    #[test]
    fn a_research_needs_what_stands_before_it() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        let refused = order(
            &mut world,
            &settings,
            START,
            start(lea, Project::Tech(Tech::Communication2)),
        );
        assert_eq!(
            refused,
            Err(Refusal::Research(Denied::Needs("Kommunikation 1".to_owned())))
        );
        let dyson = world.research.ready(&world.universe, lea, Tech::DysonSwarm);
        assert!(matches!(dyson, Err(Denied::Needs(_))));
        assert_eq!(
            world.research.ready(&world.universe, lea, Tech::Antidote),
            Err(Denied::Needs("Kommunikation 2".to_owned()))
        );
    }

    #[test]
    fn the_way_to_a_goal_lists_what_is_missing_needs_first() {
        let (world, _, lea) = round();
        let path = world.research.path(lea, Tech::PlasmaLore);
        assert_eq!(
            path,
            [
                Tech::Energetics,
                Tech::LanceLore,
                Tech::WarpTheory,
                Tech::IonLore,
                Tech::PlasmaLore
            ]
        );
    }

    #[test]
    fn astronomy_goes_level_by_level_and_lifts_the_fog() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        let known = |world: &World| world.universe.knowledge[&lea].len();
        let before = known(&world);
        let wrong = order(&mut world, &settings, START, start(lea, Project::Astronomy(2)));
        assert_eq!(wrong, Err(Refusal::Research(Denied::NotNext(1))));
        let mut moment = START;
        for level in 1..=deepest() {
            let events = order(&mut world, &settings, moment, start(lea, Project::Astronomy(level))).unwrap();
            let EventKind::Research(Happened::Started { finishes, .. }) = events.last().unwrap().kind else {
                panic!()
            };
            moment = finishes;
            world.advance(&settings, moment);
            assert_eq!(astronomy(&world, lea), level);
        }
        assert!(known(&world) > before);
        assert_eq!(
            known(&world),
            world.universe.systems.len(),
            "the deep space shows every galaxy"
        );
        let done = order(
            &mut world,
            &settings,
            moment,
            start(lea, Project::Astronomy(deepest() + 1)),
        );
        assert_eq!(done, Err(Refusal::Research(Denied::Done)));
    }

    #[test]
    fn the_stages_of_astronomy_cost_more_and_take_longer() {
        let settings = Settings::defaults();
        let first = astronomy_stage(&settings, START, 1).unwrap();
        let second = astronomy_stage(&settings, START, 2).unwrap();
        assert_eq!(first.name, "Nachbarschaft");
        assert_eq!(first.price.adamant, 2000);
        assert_eq!(second.price.adamant, 14_000);
        assert!(second.duration_ms > first.duration_ms);
        assert_eq!(astronomy_stage(&settings, START, deepest() + 1), None);
        assert_eq!(astronomy::galaxy_level(), 3);
    }

    fn with_swarm_tech(world: &mut World, player: PlayerId) {
        let studies = world.research.realms.entry(player).or_default();
        studies.done.insert(Tech::DysonSwarm);
    }

    #[test]
    fn a_swarm_brings_energy_to_its_owner_and_shadow_to_the_others_of_the_system() {
        let (mut world, settings, lea) = round();
        world
            .apply(
                &settings,
                START,
                &Command::Join {
                    name: "Kaltmark".to_owned(),
                },
            )
            .unwrap();
        let other = PlayerId(2);
        rich(&mut world, lea);
        let capital = world.players[&lea].capital.unwrap();
        // a world of the other realm in the same system
        let neighbour = *world
            .universe
            .planets
            .keys()
            .find(|place| place.system_ref() == capital.system_ref() && **place != capital)
            .unwrap_or(&capital);
        let refused = order(&mut world, &settings, START, Order::RaiseSwarm { player: lea });
        assert!(matches!(refused, Err(Refusal::Research(Denied::Needs(_)))));
        with_swarm_tech(&mut world, lea);
        let events = order(&mut world, &settings, START, Order::RaiseSwarm { player: lea }).unwrap();
        let EventKind::Research(Happened::SwarmRaising { level, finishes, .. }) = events.last().unwrap().kind else {
            panic!()
        };
        assert_eq!(level, 1);
        assert_eq!(
            world.universe.planets[&capital].light_permille, 1000,
            "not before it stands"
        );
        if neighbour != capital {
            world.universe.grant(neighbour, Some(other));
        }
        world.advance(&settings, finishes);
        let bonus = settings.value(Param::DysonEnergyPermille, START);
        assert_eq!(world.universe.planets[&capital].light_permille, 1000 + bonus);
        if neighbour != capital {
            let shadow = settings.value(Param::DysonShadowPermille, START);
            assert_eq!(world.universe.planets[&neighbour].light_permille, 1000 - shadow);
            with_swarm_tech(&mut world, other);
            let second = order(&mut world, &settings, finishes, Order::RaiseSwarm { player: other });
            // the other realm's capital lies elsewhere; it may build its own
            assert!(!matches!(second, Err(Refusal::Research(Denied::Monument))));
        }
        let shared = order(
            &mut world,
            &settings,
            finishes,
            Order::Share {
                player: lea,
                group: Group::Guild,
                released: true,
            },
        )
        .unwrap();
        assert!(matches!(
            shared.last().unwrap().kind,
            EventKind::Research(Happened::Shared { released: true, .. })
        ));
        assert!(world.research.swarms[&capital.system_ref()].guild);
    }

    #[test]
    fn only_one_monument_stands_around_a_star() {
        let (mut world, settings, lea) = round();
        let capital = world.players[&lea].capital.unwrap();
        world
            .research
            .swarms
            .insert(capital.system_ref(), Swarm::new(PlayerId(9)));
        with_swarm_tech(&mut world, lea);
        rich(&mut world, lea);
        assert_eq!(
            order(&mut world, &settings, START, Order::RaiseSwarm { player: lea }),
            Err(Refusal::Research(Denied::Monument))
        );
    }

    #[test]
    fn the_astrophages_come_at_their_time_eat_the_light_and_the_antidote_ends_them() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        let onset = GameMs(settings.value(Param::AstrophageOnsetMs, START));
        world.advance(&settings, onset);
        assert!(world.research.struck);
        let capital = world.players[&lea].capital.unwrap();
        assert!(
            world.research.blights.contains_key(&capital.system_ref()),
            "the only capital"
        );
        let loss = settings.value(Param::AstrophageEnergyLossPermille, START);
        assert_eq!(world.universe.planets[&capital].light_permille, 1000 - loss);
        let studies = world.research.realms.entry(lea).or_default();
        studies.done.extend([Tech::Communication1, Tech::Communication2]);
        let events = order(&mut world, &settings, onset, start(lea, Project::Tech(Tech::Antidote))).unwrap();
        let EventKind::Research(Happened::Started { finishes, .. }) = events.last().unwrap().kind else {
            panic!()
        };
        world.advance(&settings, finishes);
        assert!(world.research.blights.is_empty());
        assert_eq!(world.universe.planets[&capital].light_permille, 1000);
    }

    #[test]
    fn the_light_changes_the_energy_of_a_world() {
        let (mut world, settings, lea) = round();
        let capital = world.players[&lea].capital.unwrap();
        let rates = crate::universe::Rates::valid_at(&settings, START);
        let full = world.universe.planets[&capital].energy(&rates).made;
        world.universe.planets.get_mut(&capital).unwrap().light_permille = 1200;
        assert_eq!(world.universe.planets[&capital].energy(&rates).made, full * 12 / 10);
    }

    #[test]
    fn a_new_realm_is_led_step_by_step_and_climbs_the_stages() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        assert_eq!(stage(&world, lea, &settings, START), 0);
        let step = guide(&world, lea, &settings, START).unwrap();
        assert!(step.what.starts_with("Baue eine Adamant-Tiefbohrung"), "{}", step.what);
        assert!(step.window.ends_with(":bauen"));
        let capital = world.players[&lea].capital.unwrap();
        world
            .apply(
                &settings,
                START,
                &Command::Raise {
                    player: lea,
                    world: capital,
                    facility: crate::Facility::AdamantDrill,
                },
            )
            .unwrap();
        assert_eq!(guide(&world, lea, &settings, START).unwrap().window, "astro");
        world.research.realms.entry(lea).or_default().astronomy = 1;
        assert_eq!(stage(&world, lea, &settings, START), 1);
        assert_eq!(guide(&world, lea, &settings, START).unwrap().window, "research");
        world
            .research
            .realms
            .entry(lea)
            .or_default()
            .done
            .insert(Tech::Communication1);
        assert_eq!(stage(&world, lea, &settings, START), 2);
        assert_eq!(guide(&world, lea, &settings, START), None);
        assert_eq!(ages::STAGES[stage(&world, lea, &settings, START)].epoch, Era::Cradle);
    }

    #[test]
    fn the_star_date_grows_with_the_time() {
        let settings = Settings::defaults();
        let tenth = settings.value(Param::StardateMsPerTenth, START);
        assert_eq!(stardate_tenths(&settings, GameMs(0)), 0);
        assert_eq!(stardate_tenths(&settings, GameMs(tenth * 224)), 224);
    }

    #[test]
    fn an_unknown_player_is_refused() {
        let (mut world, settings, _) = round();
        let refused = order(&mut world, &settings, START, start(PlayerId(7), Project::Astronomy(1)));
        assert_eq!(refused, Err(Refusal::UnknownPlayer));
    }

    #[test]
    fn labels_name_what_they_are() {
        assert_eq!(Project::Astronomy(2).label(), "Astronomie 2: Sektor");
        assert_eq!(Project::Tech(Tech::Energetics).label(), "Machina-Energetik");
        assert_eq!(Kind::Lore.label(), "Wissen");
        assert_eq!(Kind::Ship.label(), "Schiff");
        assert_eq!(Kind::Building.label(), "Gebäude");
        assert_eq!(Era::Cradle.label(), "Zeitalter der Wiege");
        assert_eq!(Era::LastStars.label(), "Zeitalter der letzten Sterne");
        assert_eq!(Group::Guild.code(), "gilde");
        assert_eq!(Group::from_code("freunde"), Some(Group::Friends));
        assert_eq!(Group::from_code("gilde"), Some(Group::Guild));
        assert_eq!(Group::from_code("niemand"), None);
        assert!(!System::Energy.built());
    }

    use crate::system::System;

    #[test]
    fn the_swarm_needs_the_deepest_sight() {
        let (mut world, _, lea) = round();
        let studies = world.research.realms.entry(lea).or_default();
        studies
            .done
            .extend([Tech::Energetics, Tech::WarpTheory, Tech::WarpDrive]);
        studies.astronomy = deepest() - 1;
        assert!(matches!(
            world.research.ready(&world.universe, lea, Tech::DysonSwarm),
            Err(Denied::Needs(_))
        ));
        world.research.realms.entry(lea).or_default().astronomy = deepest();
        assert_eq!(world.research.ready(&world.universe, lea, Tech::DysonSwarm), Ok(()));
    }

    #[test]
    fn a_swarm_closes_at_its_last_level_and_costs_by_level() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        with_swarm_tech(&mut world, lea);
        let levels = settings.value(Param::DysonLevels, START);
        assert_eq!(
            Swarm::price(&settings, START, 2),
            Price {
                adamant: 2 * settings.value(Param::DysonCostAdamant, START),
                psikristall: 2 * settings.value(Param::DysonCostPsikristall, START),
            }
        );
        assert_eq!(
            Swarm::duration(&settings, START, 3),
            3 * settings.value(Param::DysonDurationMs, START)
        );
        let mut moment = START;
        for level in 1..=levels {
            let events = order(&mut world, &settings, moment, Order::RaiseSwarm { player: lea }).unwrap();
            let EventKind::Research(Happened::SwarmRaising {
                finishes, level: built, ..
            }) = events.last().unwrap().kind
            else {
                panic!()
            };
            assert_eq!(built, level);
            assert_eq!(finishes.0 - moment.0, Swarm::duration(&settings, moment, level));
            let busy = order(&mut world, &settings, moment, Order::RaiseSwarm { player: lea });
            assert!(matches!(busy, Err(Refusal::Research(Denied::Busy(_)))));
            moment = finishes;
            world.advance(&settings, moment);
        }
        assert_eq!(
            order(&mut world, &settings, moment, Order::RaiseSwarm { player: lea }),
            Err(Refusal::Research(Denied::Closed))
        );
    }

    #[test]
    fn a_goal_is_cleared_when_it_is_done_and_kept_until_then() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        order(
            &mut world,
            &settings,
            START,
            Order::Goal {
                player: lea,
                tech: Some(Tech::Communication2),
            },
        )
        .unwrap();
        let events = order(
            &mut world,
            &settings,
            START,
            start(lea, Project::Tech(Tech::Communication1)),
        )
        .unwrap();
        let EventKind::Research(Happened::Started { finishes, .. }) = events.last().unwrap().kind else {
            panic!()
        };
        world.advance(&settings, finishes);
        assert_eq!(world.research.studies_of(lea).goal, Some(Tech::Communication2));
        let events = order(
            &mut world,
            &settings,
            finishes,
            start(lea, Project::Tech(Tech::Communication2)),
        )
        .unwrap();
        let EventKind::Research(Happened::Started { finishes, .. }) = events.last().unwrap().kind else {
            panic!()
        };
        world.advance(&settings, finishes);
        assert_eq!(world.research.studies_of(lea).goal, None);
    }

    fn galaxies_known(world: &World, player: PlayerId) -> std::collections::BTreeSet<u32> {
        world.universe.knowledge[&player]
            .iter()
            .map(|system| system.galaxy)
            .collect()
    }

    #[test]
    fn the_galaxy_and_the_next_galaxy_are_revealed_whole() {
        let (mut world, settings, lea) = round();
        let home = world.players[&lea].capital.unwrap().system_ref();
        astronomy::reveal(
            &mut world.universe,
            &settings,
            START,
            lea,
            home,
            astronomy::galaxy_level(),
        );
        let own: Vec<_> = world
            .universe
            .systems
            .keys()
            .filter(|system| system.galaxy == home.galaxy)
            .collect();
        assert!(own.iter().all(|system| world.universe.knows(lea, **system)));
        assert_eq!(galaxies_known(&world, lea), [home.galaxy].into());
        astronomy::reveal(
            &mut world.universe,
            &settings,
            START,
            lea,
            home,
            astronomy::galaxy_level() + 1,
        );
        let known = galaxies_known(&world, lea);
        assert_eq!(known.len(), 2);
        assert!(known.contains(&home.galaxy));
        let galaxies: Vec<u32> = world.universe.galaxies.keys().copied().collect();
        let expected = galaxies
            .iter()
            .copied()
            .find(|other| *other > home.galaxy)
            .or_else(|| galaxies.iter().copied().rfind(|other| *other < home.galaxy))
            .unwrap();
        assert!(known.contains(&expected));
        for galaxy in galaxies {
            let mut other = World {
                universe: world.universe.clone(),
                ..World::default()
            };
            other.universe.knowledge.clear();
            let centre = *other
                .universe
                .systems
                .keys()
                .find(|system| system.galaxy == galaxy)
                .unwrap();
            astronomy::reveal(
                &mut other.universe,
                &settings,
                START,
                lea,
                centre,
                astronomy::galaxy_level() + 1,
            );
            let seen = galaxies_known(&other, lea);
            assert_eq!(seen.len(), 2, "from galaxy {galaxy}");
            let next = world.universe.galaxies.keys().copied().find(|later| *later > galaxy);
            let before = world
                .universe
                .galaxies
                .keys()
                .copied()
                .rfind(|earlier| *earlier < galaxy);
            assert!(seen.contains(&next.or(before).unwrap()));
        }
    }

    #[test]
    fn the_stages_follow_worlds_sight_and_the_sky() {
        let (mut world, settings, lea) = round();
        let at = |world: &World| ages::STAGES[stage(world, lea, &settings, START)].name;
        assert_eq!(at(&world), "Landung");
        let capital = world.players[&lea].capital.unwrap();
        let second = *world
            .universe
            .planets
            .iter()
            .find(|(_, planet)| planet.owner.is_none())
            .unwrap()
            .0;
        world.universe.grant(second, Some(lea));
        assert_eq!(at(&world), "Kolonien");
        world.research.realms.entry(lea).or_default().astronomy = astronomy::galaxy_level();
        assert_eq!(at(&world), "Galaxie");
        world.research.realms.entry(lea).or_default().astronomy = astronomy::galaxy_level() + 1;
        assert_eq!(at(&world), "Zwischen den Galaxien");
        let free: Vec<Place> = world
            .universe
            .planets
            .iter()
            .filter(|(_, planet)| planet.owner.is_none())
            .map(|(place, _)| *place)
            .take(usize::try_from(settings.value(Param::StageSectorWorlds, START)).unwrap())
            .collect();
        let (last, rest) = free.split_last().unwrap();
        for place in rest.iter().skip(2) {
            world.universe.grant(*place, Some(lea));
        }
        assert_eq!(at(&world), "Zwischen den Galaxien", "one world short of a sector");
        world.universe.grant(*last, Some(lea));
        assert_eq!(at(&world), "Sektoren");
        world
            .research
            .blights
            .insert(capital.system_ref(), Blight { since: START });
        assert_eq!(at(&world), "Zeichen");
    }

    #[test]
    fn the_guide_ends_after_the_first_flight_even_with_steps_left() {
        let (mut world, settings, lea) = round();
        world
            .research
            .realms
            .entry(lea)
            .or_default()
            .done
            .insert(Tech::Communication1);
        assert_eq!(stage(&world, lea, &settings, START), 2);
        assert!(
            guide(&world, lea, &settings, START).is_some(),
            "the drill is still to raise"
        );
        world
            .research
            .realms
            .entry(lea)
            .or_default()
            .done
            .insert(Tech::Communication3);
        assert_eq!(stage(&world, lea, &settings, START), 3);
        assert_eq!(guide(&world, lea, &settings, START), None);
    }

    #[test]
    fn a_shared_swarm_feeds_only_bonded_realms_and_its_owner() {
        let mut swarm = Swarm::new(PlayerId(1));
        assert!(!swarm.shares(Group::Guild));
        swarm.set_share(Group::Guild, true);
        assert!(swarm.shares(Group::Guild));
        assert!(!swarm.shares(Group::Friends));
        swarm.set_share(Group::Friends, true);
        assert!(swarm.shares(Group::Friends));
        assert!(swarm.feeds(PlayerId(1)));
        assert!(!swarm.feeds(PlayerId(2)), "nobody is bonded yet");
        assert!(!sky::bonded(Group::Guild, PlayerId(1), PlayerId(2)));
    }

    #[test]
    fn energetics_brightens_and_a_swarm_in_the_making_casts_no_shadow() {
        let (mut world, settings, lea) = round();
        let capital = world.players[&lea].capital.unwrap();
        world
            .research
            .realms
            .entry(lea)
            .or_default()
            .done
            .insert(Tech::Energetics);
        let neighbour = Place {
            position: 99,
            ..capital
        };
        world.universe.planets.insert(
            neighbour,
            crate::Planet::unclaimed("Brandstatt".to_owned(), crate::universe::PlanetKind::Normal, 0, 0),
        );
        world.universe.grant(neighbour, Some(PlayerId(7)));
        world.research.swarms.insert(capital.system_ref(), Swarm::new(lea));
        world.advance(&settings, GameMs(START.0 + 1));
        let bonus = settings.value(Param::ResearchEnergeticsPermille, START);
        assert_eq!(world.universe.planets[&capital].light_permille, 1000 + bonus);
        assert_eq!(world.universe.planets[&neighbour].light_permille, 1000);
    }

    #[test]
    fn only_a_dimmed_light_is_stored() {
        let mut planet = crate::Planet::unclaimed("A".to_owned(), crate::universe::PlanetKind::Normal, 0, 0);
        let full = serde_json::to_value(&planet).unwrap();
        assert!(full.get("light_permille").is_none());
        planet.light_permille = 850;
        let dim = serde_json::to_value(&planet).unwrap();
        assert_eq!(dim["light_permille"], 850);
        let back: crate::Planet = serde_json::from_value(full).unwrap();
        assert_eq!(back.light_permille, 1000);
    }
}
