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

use crate::universe::{Good, PER_MILLE, Place, Price, SystemRef, Universe};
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
    /// Whether the scholars' network started it by itself (§57).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto: bool,
}

/// Why the goal does not go on by itself (§57): the step that waits and
/// what keeps it from starting.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Wait {
    /// The research that waits.
    pub tech: Tech,
    /// What the capital lacks for it, with the surcharge.
    pub missing: Price,
    /// The rule against it when it is not a matter of stock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked: Option<String>,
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
    /// Why the goal waits for a hand (§57); cleared by the next start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<Wait>,
    /// The goals that follow the goal (§57, the research list).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub list: Vec<Tech>,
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
    /// The shares of swarms bought, until when they run.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sold: sky::Sold,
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
    /// Add a research to the list of goals, or empty the list (§57).
    Queue {
        /// Who.
        player: PlayerId,
        /// The research, or `None` to empty the list.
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
    /// Buy a share of the swarm around `system`.
    Buy {
        /// Who.
        player: PlayerId,
        /// Around which star.
        system: SystemRef,
    },
}

impl Order {
    /// The player who gives the order.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            Order::Start { player, .. }
            | Order::Goal { player, .. }
            | Order::Queue { player, .. }
            | Order::RaiseSwarm { player }
            | Order::Share { player, .. }
            | Order::Buy { player, .. } => *player,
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
    /// The research list changed.
    Queued {
        /// Who.
        player: PlayerId,
        /// What was added, or `None` when the list was emptied.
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
    /// A share of a swarm was bought.
    Bought {
        /// Who bought.
        player: PlayerId,
        /// Around which star.
        system: SystemRef,
        /// Who got paid.
        owner: PlayerId,
        /// What it cost.
        price: Price,
        /// Until when it runs.
        until: GameMs,
    },
}

impl Happened {
    /// The player who acted.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            Happened::Started { player, .. }
            | Happened::GoalSet { player, .. }
            | Happened::Queued { player, .. }
            | Happened::SwarmRaising { player, .. }
            | Happened::Shared { player, .. }
            | Happened::Bought { player, .. } => *player,
        }
    }
}

/// Why research refused an order.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Denied {
    /// The realm has no capital to pay from.
    #[error("Dein Reich hat keine Hauptwelt")]
    NoCapital,
    /// The list belongs to the Sternennetz der Gelehrten.
    #[error("Die Forschungsliste gehört zum Sternennetz der Gelehrten")]
    NeedsStarNet,
    /// The list holds as many as it may.
    #[error("Die Forschungsliste ist voll")]
    ListFull,
    /// Already the goal or on the list.
    #[error("Schon vorgemerkt")]
    Planned,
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
    /// No swarm with a level done stands there, or it is the buyer's own.
    #[error("Hier gibt es keinen fremden Dyson-Schwarm")]
    NoForeignSwarm,
    /// The owner sells no shares.
    #[error("Der Besitzer verkauft keine Anteile")]
    NotForSale,
    /// The buyer has no world in the system.
    #[error("Du hast keine Welt in diesem System")]
    NoWorldThere,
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

/// Lets a player know a research without the wait: for rounds that start past
/// the first hours (the simulation's bots) and for the tests of systems that
/// need an opened door (guilds, the first flight).
pub fn teach(world: &mut World, player: PlayerId, tech: Tech) {
    world.research.realms.entry(player).or_default().done.insert(tech);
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
        let shares = self.sold.values().flat_map(|buyers| buyers.values().copied());
        let spreads = self.blights.values().filter_map(|blight| blight.spreads_at(settings));
        running.chain(swarms).chain(onset).chain(shares).chain(spreads).min()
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
                let studies = self.research.realms.entry(player).or_default();
                studies.goal = tech;
                studies.waits = None;
                Happened::GoalSet { player, tech }
            }
            Order::Queue { player, tech } => self.queue(settings, moment, player, tech)?,
            Order::RaiseSwarm { player } => self.raise_swarm(settings, moment, player)?,
            Order::Buy { player, system } => self.buy_share(settings, moment, player, system)?,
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
        sky::relight(self, settings, moment);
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
        let pace = crate::politics::research_pace(self, settings, moment, player);
        let duration = duration.saturating_mul(pace) / crate::universe::PER_MILLE;
        let finishes = GameMs(moment.0.saturating_add(duration));
        let studies = self.research.realms.entry(player).or_default();
        studies.waits = None;
        studies.running = Some(Running {
            project,
            started: moment,
            finishes,
            auto: false,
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

    fn buy_share(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        system: SystemRef,
    ) -> Result<Happened, Denied> {
        let swarm = self
            .research
            .swarms
            .get(&system)
            .copied()
            .filter(|swarm| swarm.owner != player && swarm.level > 0)
            .ok_or(Denied::NoForeignSwarm)?;
        if !swarm.sale {
            return Err(Denied::NotForSale);
        }
        if !self
            .universe
            .worlds_of(player)
            .any(|(place, _)| place.system_ref() == system)
        {
            return Err(Denied::NoWorldThere);
        }
        let price = swarm.share_price(settings, moment);
        let capital = self.capital_of(player)?;
        let seller = self.capital_of(swarm.owner)?;
        self.pay_from(capital, price)?;
        if let Some(planet) = self.universe.planets.get_mut(&seller) {
            *planet.stock.entry(Good::Adamant).or_insert(0) += price.adamant;
        }
        let buyers = self.research.sold.entry(system).or_default();
        let from = buyers.get(&player).map_or(moment, |until| (*until).max(moment));
        let until = GameMs(from.0.saturating_add(settings.value(Param::DysonShareMs, moment)));
        buyers.insert(player, until);
        Ok(Happened::Bought {
            player,
            system,
            owner: swarm.owner,
            price,
            until,
        })
    }

    /// Settles what research has due by `moment`: researches done, swarms
    /// grown, the astrophages come; then the light of every world.
    pub(crate) fn settle_research(&mut self, settings: &Settings, moment: GameMs) {
        let finished: Vec<(PlayerId, Project, GameMs)> = self
            .research
            .realms
            .iter()
            .filter_map(|(player, studies)| {
                studies
                    .running
                    .filter(|running| running.finishes <= moment)
                    .map(|running| (*player, running.project, running.finishes))
            })
            .collect();
        for (player, project, ended) in finished {
            self.finish(settings, moment, player, project);
            self.go_on(settings, ended, player);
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
        sky::spread(self, settings, moment);
        for buyers in self.research.sold.values_mut() {
            buyers.retain(|_, until| *until > moment);
        }
        self.research.sold.retain(|_, buyers| !buyers.is_empty());
        sky::relight(self, settings, moment);
    }

    /// The research list (§57): adds `tech` after the goal, or becomes the
    /// goal when there is none; `None` empties the list.
    fn queue(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        tech: Option<Tech>,
    ) -> Result<Happened, Denied> {
        let studies = self.research.realms.entry(player).or_default();
        let Some(tech) = tech else {
            studies.list.clear();
            return Ok(Happened::Queued { player, tech });
        };
        if !studies.knows(Tech::StarNet) {
            return Err(Denied::NeedsStarNet);
        }
        if studies.knows(tech) {
            return Err(Denied::Done);
        }
        if studies.goal == Some(tech) || studies.list.contains(&tech) {
            return Err(Denied::Planned);
        }
        let open_goal = studies.goal.filter(|goal| !studies.knows(*goal));
        if open_goal.is_none() {
            studies.goal = Some(tech);
            studies.waits = None;
        } else {
            let room = usize::try_from(settings.value(Param::ResearchListMax, moment)).unwrap_or_default();
            if studies.list.len() >= room {
                return Err(Denied::ListFull);
            }
            studies.list.push(tech);
        }
        Ok(Happened::Queued {
            player,
            tech: Some(tech),
        })
    }

    /// The scholars' network goes on with the goal (§57): the next step on
    /// the way starts at the moment the last one ended, for the price plus
    /// the surcharge (the hand is never worse). What keeps it from starting
    /// is kept in `waits` and shown in the window.
    fn go_on(&mut self, settings: &Settings, ended: GameMs, player: PlayerId) {
        let studies = self.research.studies_of(player);
        let goal = studies.goal.filter(|goal| !studies.knows(*goal));
        let (true, true, Some(goal)) = (
            settings.value(Param::ResearchAutoGoal, ended) != 0,
            studies.knows(Tech::StarNet),
            goal,
        ) else {
            self.research.realms.entry(player).or_default().waits = None;
            return;
        };
        let path = self.research.path(player, goal);
        let step = path
            .iter()
            .copied()
            .find(|tech| self.research.ready(&self.universe, player, *tech).is_ok());
        let Some(tech) = step else {
            let blocked = path
                .first()
                .and_then(|first| self.research.ready(&self.universe, player, *first).err())
                .map(|reason| reason.to_string());
            self.research.realms.entry(player).or_default().waits = Some(Wait {
                tech: path.first().copied().unwrap_or(goal),
                missing: Price::default(),
                blocked,
            });
            return;
        };
        let plain = tech.price(settings, ended);
        let surcharge = settings.value(Param::ResearchAutoSurchargePermille, ended);
        let dearer = |amount: i64| {
            amount
                .saturating_mul(PER_MILLE.saturating_add(surcharge))
                .saturating_add(PER_MILLE - 1)
                / PER_MILLE
        };
        let price = Price {
            adamant: dearer(plain.adamant),
            psikristall: dearer(plain.psikristall),
        };
        let pace = crate::politics::research_pace(self, settings, ended, player);
        let duration = tech.duration(settings, ended).saturating_mul(pace) / PER_MILLE;
        let Ok(capital) = self.capital_of(player) else {
            return;
        };
        let Some(planet) = self.universe.planets.get_mut(&capital) else {
            return;
        };
        let affords = planet.affords(price);
        let (adamant, psikristall) = (planet.stock_of(Good::Adamant), planet.stock_of(Good::Psikristall));
        if affords {
            planet.pay_price(price);
        }
        let studies = self.research.realms.entry(player).or_default();
        if affords {
            studies.waits = None;
            studies.running = Some(Running {
                project: Project::Tech(tech),
                started: ended,
                finishes: GameMs(ended.0.saturating_add(duration)),
                auto: true,
            });
        } else {
            studies.waits = Some(Wait {
                tech,
                missing: Price {
                    adamant: (price.adamant - adamant).max(0),
                    psikristall: (price.psikristall - psikristall).max(0),
                },
                blocked: None,
            });
        }
    }

    /// Whether every owner of a world in `system` knows the antidote: only
    /// then the astrophages leave the sun (a co-owner who lacks it keeps
    /// them there, the others are shielded by `relight`).
    fn cured(&self, system: SystemRef) -> bool {
        self.universe
            .planets
            .iter()
            .filter(|(place, _)| place.system_ref() == system)
            .filter_map(|(_, planet)| planet.owner)
            .all(|owner| knows(self, owner, Tech::Antidote))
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
                    let known = studies.done.clone();
                    studies.list.retain(|listed| !known.contains(listed));
                    if !studies.list.is_empty() {
                        studies.goal = Some(studies.list.remove(0));
                    }
                }
                if tech == Tech::Antidote {
                    for place in self.research.eaten_worlds(&self.universe, player) {
                        let system = place.system_ref();
                        if self.cured(system) {
                            self.research.blights.remove(&system);
                        }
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
    fn a_grumbling_astronomer_makes_research_last_longer() {
        let lasts = |loyalty: i64| {
            let (mut world, settings, lea) = round();
            let advisor = crate::politics::realm_mut(&mut world, lea)
                .council
                .get_mut(&crate::politics::Office::Astronomer)
                .unwrap();
            advisor.loyalty = loyalty;
            let events = order(
                &mut world,
                &settings,
                START,
                start(lea, Project::Tech(Tech::Communication1)),
            )
            .unwrap();
            let EventKind::Research(Happened::Started { finishes, .. }) = events.last().unwrap().kind else {
                panic!("not started: {events:?}")
            };
            finishes.0 - START.0
        };
        let (_, settings, _) = round();
        let usual = Tech::Communication1.duration(&settings, START);
        let grumbling = settings.value(Param::PoliticsLoyaltyOutput, START) - 1;
        assert_eq!(lasts(settings.value(Param::PoliticsLoyaltyOutput, START)), usual);
        assert_eq!(
            lasts(grumbling),
            usual + usual * settings.value(Param::PoliticsOutputMalus, START) / crate::universe::PER_MILLE
        );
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

    // §57 slice 1: the Sternennetz der Gelehrten researches a goal through.

    /// `price` with the surcharge of `permille` on each good, rounded up.
    fn surcharged(price: Price, permille: i64) -> Price {
        let raised = |amount: i64| (amount * (1000 + permille) + 999) / 1000;
        Price {
            adamant: raised(price.adamant),
            psikristall: raised(price.psikristall),
        }
    }

    fn stock_of(world: &World, player: PlayerId) -> Price {
        let planet = &world.universe.planets[&world.players[&player].capital.unwrap()];
        Price {
            adamant: planet.stock_of(crate::Good::Adamant),
            psikristall: planet.stock_of(crate::Good::Psikristall),
        }
    }

    /// Lea, rich, with `goal` set and `first` started by hand at `START`;
    /// with the Sternennetz when `star_net`. Returns when `first` ends.
    fn on_the_way(
        world: &mut World,
        settings: &Settings,
        lea: PlayerId,
        star_net: bool,
        goal: Tech,
        first: Project,
    ) -> GameMs {
        if star_net {
            teach(world, lea, Tech::StarNet);
        }
        order(
            world,
            settings,
            START,
            Order::Goal {
                player: lea,
                tech: Some(goal),
            },
        )
        .unwrap();
        let events = order(world, settings, START, start(lea, first)).unwrap();
        let EventKind::Research(Happened::Started { finishes, .. }) = events.last().unwrap().kind else {
            panic!("not started: {events:?}")
        };
        finishes
    }

    fn without_auto_goal() -> Settings {
        let mut settings = Settings::defaults();
        settings.change(Param::ResearchAutoGoal, 0, GameMs(0), true).unwrap();
        settings
    }

    #[test]
    fn the_star_net_starts_the_next_step_of_the_goal_when_a_research_ends() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        let ended = on_the_way(
            &mut world,
            &settings,
            lea,
            true,
            Tech::Communication2,
            Project::Tech(Tech::Communication1),
        );
        let mut plain = world.clone();
        let later = GameMs(ended.0 + 1);
        world.advance(&settings, later);
        plain.advance(&without_auto_goal(), later);
        let running = world.research.studies_of(lea).running;
        assert_eq!(
            running,
            Some(Running {
                project: Project::Tech(Tech::Communication2),
                started: ended,
                finishes: GameMs(ended.0 + Tech::Communication2.duration(&settings, ended)),
                auto: true,
            }),
            "starts by itself at the moment the last one ended"
        );
        assert!(knows(&world, lea, Tech::Communication1));
        assert_eq!(world.research.studies_of(lea).goal, Some(Tech::Communication2));
        let permille = settings.value(Param::ResearchAutoSurchargePermille, ended);
        assert_eq!(permille, 30, "the default surcharge");
        let price = surcharged(Tech::Communication2.price(&settings, ended), permille);
        assert!(price.adamant > Tech::Communication2.price(&settings, ended).adamant);
        let (kept, paid) = (stock_of(&world, lea), stock_of(&plain, lea));
        assert_eq!(
            (paid.adamant - kept.adamant, paid.psikristall - kept.psikristall),
            (price.adamant, price.psikristall),
            "paid from the capital with the surcharge"
        );
    }

    #[test]
    fn the_star_net_researches_the_goal_through_and_stops_when_it_is_reached() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        let ended = on_the_way(
            &mut world,
            &settings,
            lea,
            true,
            Tech::Communication3,
            Project::Tech(Tech::Communication1),
        );
        let steps = Tech::Communication2.duration(&settings, ended) + Tech::Communication3.duration(&settings, ended);
        world.advance(&settings, GameMs(ended.0 + steps + 1));
        let studies = world.research.studies_of(lea);
        assert!(studies.knows(Tech::Communication2), "{studies:?}");
        assert!(studies.knows(Tech::Communication3), "{studies:?}");
        assert_eq!(studies.goal, None);
        assert_eq!(studies.running, None, "nothing more starts once the goal is reached");
    }

    #[test]
    fn a_goal_reached_by_hand_starts_nothing_more() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        let ended = on_the_way(
            &mut world,
            &settings,
            lea,
            true,
            Tech::Communication1,
            Project::Tech(Tech::Communication1),
        );
        world.advance(&settings, GameMs(ended.0 + 1));
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.goal, None);
        assert_eq!(studies.running, None);
    }

    #[test]
    fn an_ended_astronomy_also_lets_the_star_net_go_on_with_the_goal() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        let ended = on_the_way(
            &mut world,
            &settings,
            lea,
            true,
            Tech::Communication1,
            Project::Astronomy(1),
        );
        world.advance(&settings, GameMs(ended.0 + 1));
        let running = world
            .research
            .studies_of(lea)
            .running
            .expect("the goal goes on by itself");
        assert_eq!(running.project, Project::Tech(Tech::Communication1));
        assert_eq!(running.started, ended);
    }

    #[test]
    fn without_the_star_net_the_goal_stays_a_plan() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        let ended = on_the_way(
            &mut world,
            &settings,
            lea,
            false,
            Tech::Communication2,
            Project::Tech(Tech::Communication1),
        );
        world.advance(&settings, GameMs(ended.0 + 1));
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.running, None);
        assert_eq!(studies.goal, Some(Tech::Communication2));
    }

    #[test]
    fn with_the_auto_goal_off_the_star_net_starts_nothing() {
        let (mut world, _, lea) = round();
        let settings = without_auto_goal();
        rich(&mut world, lea);
        let ended = on_the_way(
            &mut world,
            &settings,
            lea,
            true,
            Tech::Communication2,
            Project::Tech(Tech::Communication1),
        );
        world.advance(&settings, GameMs(ended.0 + 1));
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.running, None);
        assert_eq!(studies.goal, Some(Tech::Communication2));
    }

    #[test]
    fn setting_a_goal_starts_nothing_by_itself() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        teach(&mut world, lea, Tech::StarNet);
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
        world.advance(&settings, GameMs(START.0 + 1));
        assert_eq!(world.research.studies_of(lea).running, None);
    }

    #[test]
    fn the_wait_names_what_is_missing_of_each_good() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        let ended = on_the_way(
            &mut world,
            &settings,
            lea,
            true,
            Tech::Communication2,
            Project::Tech(Tech::Communication1),
        );
        let capital = world.players[&lea].capital.unwrap();
        for good in [crate::Good::Adamant, crate::Good::Psikristall] {
            world.universe.planets.get_mut(&capital).unwrap().stock.insert(good, 0);
        }
        let gained = stock_of(&world.as_of(&without_auto_goal(), ended), lea);
        let plain = Tech::Communication2.price(&settings, ended);
        let short = 5;
        let planet = world.universe.planets.get_mut(&capital).unwrap();
        planet
            .stock
            .insert(crate::Good::Adamant, plain.adamant - gained.adamant);
        planet
            .stock
            .insert(crate::Good::Psikristall, plain.psikristall - gained.psikristall - short);
        world.advance(&settings, GameMs(ended.0 + 1));
        let dearer = |amount: i64| (amount * 1030 + 999) / 1000;
        let wait = world.research.studies_of(lea).waits.expect("the goal waits");
        assert_eq!(wait.tech, Tech::Communication2);
        assert_eq!(wait.blocked, None);
        assert_eq!(wait.missing.adamant, dearer(plain.adamant) - plain.adamant);
        assert_eq!(
            wait.missing.psikristall,
            dearer(plain.psikristall) - plain.psikristall + short
        );
    }

    #[test]
    fn a_wait_is_dropped_when_the_goal_changes_or_the_net_is_off() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        let ended = on_the_way(
            &mut world,
            &settings,
            lea,
            true,
            Tech::Communication2,
            Project::Tech(Tech::Communication1),
        );
        let capital = world.players[&lea].capital.unwrap();
        for good in [crate::Good::Adamant, crate::Good::Psikristall] {
            world.universe.planets.get_mut(&capital).unwrap().stock.insert(good, 0);
        }
        world.advance(&settings, GameMs(ended.0 + 1));
        assert!(world.research.studies_of(lea).waits.is_some(), "the goal waits");
        order(
            &mut world,
            &settings,
            ended,
            Order::Goal {
                player: lea,
                tech: None,
            },
        )
        .unwrap();
        assert_eq!(world.research.studies_of(lea).waits, None, "no goal, no wait");
    }

    #[test]
    fn a_realm_that_cannot_pay_the_surcharge_waits_and_pays_nothing() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        let ended = on_the_way(
            &mut world,
            &settings,
            lea,
            true,
            Tech::Communication2,
            Project::Tech(Tech::Communication1),
        );
        let capital = world.players[&lea].capital.unwrap();
        world
            .universe
            .planets
            .get_mut(&capital)
            .unwrap()
            .stock
            .insert(crate::Good::Adamant, 0);
        // What production brings until the end, then exactly the plain price:
        // enough by hand, too little with the surcharge.
        let gained = stock_of(&world.as_of(&without_auto_goal(), ended), lea).adamant;
        let plain_price = Tech::Communication2.price(&settings, ended);
        world
            .universe
            .planets
            .get_mut(&capital)
            .unwrap()
            .stock
            .insert(crate::Good::Adamant, plain_price.adamant - gained);
        let mut plain = world.clone();
        let later = GameMs(ended.0 + 1);
        world.advance(&settings, later);
        plain.advance(&without_auto_goal(), later);
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.running, None, "nothing starts that cannot be paid");
        assert_eq!(studies.goal, Some(Tech::Communication2));
        assert_eq!(stock_of(&world, lea), stock_of(&plain, lea), "nothing is paid");
        let events = order(
            &mut world,
            &settings,
            later,
            start(lea, Project::Tech(Tech::Communication2)),
        );
        assert!(events.is_ok(), "by hand the plain price is enough: {events:?}");
    }

    #[test]
    fn without_a_surcharge_the_star_net_pays_the_plain_price() {
        let (mut world, mut settings, lea) = round();
        settings
            .change(Param::ResearchAutoSurchargePermille, 0, GameMs(0), true)
            .unwrap();
        rich(&mut world, lea);
        let ended = on_the_way(
            &mut world,
            &settings,
            lea,
            true,
            Tech::Communication2,
            Project::Tech(Tech::Communication1),
        );
        let mut plain = world.clone();
        let later = GameMs(ended.0 + 1);
        world.advance(&settings, later);
        let mut manual = settings.clone();
        manual.change(Param::ResearchAutoGoal, 0, GameMs(0), true).unwrap();
        plain.advance(&manual, later);
        assert!(world.research.studies_of(lea).running.is_some(), "started by itself");
        let price = Tech::Communication2.price(&settings, ended);
        let (kept, paid) = (stock_of(&world, lea), stock_of(&plain, lea));
        assert_eq!(
            (paid.adamant - kept.adamant, paid.psikristall - kept.psikristall),
            (price.adamant, price.psikristall)
        );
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
        world.research.blights.insert(capital.system_ref(), Blight::new(START));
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

    /// Lea with a swarm of level 2 around her capital; Nox and Kaltmark
    /// each with a world in her system, rich enough to pay.
    fn neighbours() -> (World, Settings, [Place; 2]) {
        let (mut world, settings, lea) = round();
        let capital = world.players[&lea].capital.unwrap();
        let mut places = Vec::new();
        for (name, slot) in [("Nox", 98), ("Kaltmark", 99)] {
            world
                .apply(&settings, START, &Command::Join { name: name.to_owned() })
                .unwrap();
            let seat = PlayerId(u32::try_from(world.players.len()).unwrap());
            let place = Place {
                position: slot,
                ..capital
            };
            world.universe.planets.insert(
                place,
                crate::Planet::unclaimed(name.to_owned(), crate::universe::PlanetKind::Normal, 0, 0),
            );
            world.universe.grant(place, Some(seat));
            rich(&mut world, seat);
            places.push(place);
        }
        world.research.swarms.insert(
            capital.system_ref(),
            Swarm {
                level: 2,
                ..Swarm::new(lea)
            },
        );
        world.advance(&settings, START);
        (world, settings, [places[0], places[1]])
    }

    fn fed(world: &World, place: Place) -> bool {
        world.universe.planets[&place].light_permille > crate::universe::PER_MILLE
    }

    fn share(world: &mut World, settings: &Settings, group: Group, released: bool) {
        let given = Order::Share {
            player: PlayerId(1),
            group,
            released,
        };
        order(world, settings, START, given).unwrap();
    }

    fn guild(world: &mut World, settings: &Settings, order: crate::guilds::Order) {
        for seat in world.players.keys().copied().collect::<Vec<_>>() {
            teach(world, seat, Tech::Communication3);
        }
        world.apply(settings, START, &Command::Guild(order)).unwrap();
    }

    fn friend(world: &mut World, settings: &Settings, order: crate::friends::Order) {
        world.apply(settings, START, &Command::Friends(order)).unwrap();
    }

    #[test]
    fn a_swarm_released_to_the_guild_feeds_the_members_in_the_system() {
        use crate::guilds::{Doctrine, GuildId, Order as Guilds};
        let (mut world, settings, [nox, kalt]) = neighbours();
        let found = |player: u32, name: &str| Guilds::Found {
            player: PlayerId(player),
            name: name.to_owned(),
            sigil: name.chars().take(3).collect::<String>().to_uppercase(),
            doctrine: Doctrine::Hanse,
        };
        assert!(!fed(&world, nox) && !fed(&world, kalt), "both in the shadow");
        guild(&mut world, &settings, found(1, "Eisenbund"));
        guild(&mut world, &settings, found(3, "Kaltbund"));
        assert!(!fed(&world, nox), "not released yet, no member");
        share(&mut world, &settings, Group::Guild, true);
        assert!(!fed(&world, nox), "Nox is in no guild");
        assert!(!fed(&world, kalt), "Kaltmark is in another guild");
        let join = Guilds::Join {
            player: PlayerId(2),
            guild: GuildId(1),
        };
        guild(&mut world, &settings, join);
        assert!(fed(&world, nox), "a member is fed once it joins");
        assert!(!fed(&world, kalt));
        share(&mut world, &settings, Group::Guild, false);
        assert!(!fed(&world, nox), "taken back");
        share(&mut world, &settings, Group::Guild, true);
        guild(&mut world, &settings, Guilds::Leave { player: PlayerId(2) });
        assert!(!fed(&world, nox), "who leaves stands in the shadow again");
    }

    #[test]
    fn a_swarm_released_to_friends_feeds_only_mutual_friends() {
        use crate::friends::Order as Friends;
        let (mut world, settings, [nox, kalt]) = neighbours();
        let (lea, other) = (PlayerId(1), PlayerId(2));
        friend(&mut world, &settings, Friends::Name { player: lea, other });
        friend(
            &mut world,
            &settings,
            Friends::Name {
                player: other,
                other: lea,
            },
        );
        assert!(!fed(&world, nox), "friends, but not released");
        share(&mut world, &settings, Group::Friends, true);
        assert!(fed(&world, nox), "released to friends");
        assert!(!fed(&world, kalt), "no friend");
        friend(
            &mut world,
            &settings,
            Friends::Name {
                player: lea,
                other: PlayerId(3),
            },
        );
        assert!(!fed(&world, kalt), "an offer is no friendship");
        friend(
            &mut world,
            &settings,
            Friends::Drop {
                player: other,
                other: lea,
            },
        );
        assert!(!fed(&world, nox), "the friendship ended");
        let bonds = sky::Bonds::within(&world, START);
        assert!(!bonds.bonded(Group::Sale, lea, other), "a sale binds nobody");
    }

    #[test]
    fn a_neighbour_buys_a_share_for_a_time_and_pays_the_owner() {
        let (mut world, settings, [nox, _]) = neighbours();
        let system = nox.system_ref();
        let buy = |player: u32| Order::Buy {
            player: PlayerId(player),
            system,
        };
        let adamant = |world: &World, player: u32| {
            let capital = world.players[&PlayerId(player)].capital.unwrap();
            world.universe.planets[&capital].stock_of(crate::Good::Adamant)
        };
        assert_eq!(
            order(&mut world, &settings, START, buy(2)),
            Err(Refusal::Research(Denied::NotForSale))
        );
        share(&mut world, &settings, Group::Sale, true);
        assert_eq!(
            order(&mut world, &settings, START, buy(1)),
            Err(Refusal::Research(Denied::NoForeignSwarm)),
            "nobody buys a share of the own swarm"
        );
        let elsewhere = Order::Buy {
            player: PlayerId(2),
            system: crate::universe::SystemRef {
                system: system.system + 1,
                ..system
            },
        };
        assert_eq!(
            order(&mut world, &settings, START, elsewhere),
            Err(Refusal::Research(Denied::NoForeignSwarm))
        );
        world.research.swarms.get_mut(&system).unwrap().level = 0;
        assert_eq!(
            order(&mut world, &settings, START, buy(2)),
            Err(Refusal::Research(Denied::NoForeignSwarm)),
            "a swarm before its first level sells nothing"
        );
        world.research.swarms.get_mut(&system).unwrap().level = 2;
        world.universe.grant(nox, None);
        assert_eq!(
            order(&mut world, &settings, START, buy(2)),
            Err(Refusal::Research(Denied::NoWorldThere))
        );
        world.universe.grant(nox, Some(PlayerId(2)));
        let (before, owner_before) = (adamant(&world, 2), adamant(&world, 1));
        let period = settings.value(Param::DysonShareMs, START);
        let price = settings.value(Param::DysonShareAdamant, START) * 2;
        let events = order(&mut world, &settings, START, buy(2)).unwrap();
        let until = GameMs(START.0 + period);
        assert_eq!(
            events[0].kind,
            crate::EventKind::Research(Happened::Bought {
                player: PlayerId(2),
                system,
                owner: PlayerId(1),
                price: Price {
                    adamant: price,
                    psikristall: 0
                },
                until
            })
        );
        assert_eq!(adamant(&world, 2), before - price);
        assert_eq!(adamant(&world, 1), owner_before + price);
        assert!(fed(&world, nox), "the share feeds at once");
        assert_eq!(world.research.next_due(&settings, START), Some(until));
        share(&mut world, &settings, Group::Sale, false);
        assert!(fed(&world, nox), "a bought share runs to its end");
        let half = GameMs(START.0 + period / 2);
        world.research.swarms.get_mut(&system).unwrap().building = Some(GameMs(half.0 - 1));
        world.advance(&settings, half);
        assert!(fed(&world, nox), "a running share outlasts what else falls due");
        assert_eq!(world.research.swarms[&system].level, 3);
        world.research.swarms.get_mut(&system).unwrap().sale = true;
        let longer = order(&mut world, &settings, half, buy(2)).unwrap();
        let later = GameMs(until.0 + period);
        assert!(matches!(
            longer.last().unwrap().kind,
            crate::EventKind::Research(Happened::Bought { until, .. }) if until == later
        ));
        world.advance(&settings, GameMs(later.0 - 1));
        assert!(fed(&world, nox), "still running");
        let bonds = |moment| sky::Bonds::within(&world, moment).bought(system, PlayerId(2));
        assert_eq!(bonds(GameMs(later.0 - 1)), Some(later));
        assert_eq!(bonds(later), None, "it ends at its end");
        world.advance(&settings, later);
        assert!(!fed(&world, nox), "back in the shadow at its end");
        assert!(world.research.sold.is_empty(), "the ended share is gone");
        let poor = world.players[&PlayerId(2)].capital.unwrap();
        world.universe.planets.get_mut(&poor).unwrap().stock.clear();
        assert!(matches!(
            order(&mut world, &settings, later, buy(2)),
            Err(Refusal::Research(Denied::CannotPay(_)))
        ));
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

    /// Lea alone whose capital the astrophages eat since `START` (they have
    /// come); every star lies far away, the capital's at the centre. Gives
    /// the other systems of the capital's galaxy, lowest reference first.
    fn plague() -> (World, Settings, PlayerId, Vec<SystemRef>) {
        let (mut world, settings, lea) = round();
        let home = world.players[&lea].capital.unwrap().system_ref();
        world.research.struck = true;
        let fresh: Blight = serde_json::from_value(serde_json::json!({ "since": START })).unwrap();
        world.research.blights.insert(home, fresh);
        for (system, star) in &mut world.universe.systems {
            *star = if *system == home {
                crate::universe::StarSystem { east: 0, south: 0 }
            } else {
                crate::universe::StarSystem {
                    east: 1_000_000_000,
                    south: 1_000_000_000,
                }
            };
        }
        let others = world
            .universe
            .systems
            .keys()
            .copied()
            .filter(|system| *system != home && system.galaxy == home.galaxy)
            .collect();
        (world, settings, lea, others)
    }

    /// Puts the star of `system` at `east`/`south` of the map.
    fn place_star(world: &mut World, system: SystemRef, east: i64, south: i64) {
        world
            .universe
            .systems
            .insert(system, crate::universe::StarSystem { east, south });
    }

    /// A new world of `owner` in `system`, in orbit `orbit`.
    fn settle_world(world: &mut World, system: SystemRef, orbit: u32, owner: PlayerId) -> Place {
        let place = Place {
            galaxy: system.galaxy,
            system: system.system,
            position: orbit,
        };
        world.universe.planets.insert(
            place,
            crate::Planet::unclaimed("Brandstatt".to_owned(), crate::universe::PlanetKind::Normal, 0, 0),
        );
        world.universe.grant(place, Some(owner));
        place
    }

    fn spread_ms(settings: &Settings) -> i64 {
        settings.value(Param::AstrophageSpreadMs, START)
    }

    /// Whether the blight in `system` has spread already (read through
    /// serde, the field is new).
    fn grown(world: &World, system: SystemRef) -> bool {
        serde_json::to_value(world.research.blights[&system])
            .unwrap()
            .get("grown")
            == Some(&serde_json::Value::Bool(true))
    }

    #[test]
    fn the_astrophages_spread_once_to_the_nearest_owned_system_when_their_time_has_come() {
        let (mut world, settings, lea, others) = plague();
        let home = world.players[&lea].capital.unwrap().system_ref();
        let near = others[0];
        place_star(&mut world, near, 3, 4);
        settle_world(&mut world, near, 98, lea);
        let due = GameMs(START.0 + spread_ms(&settings));
        world.advance(&settings, GameMs(due.0 - 1));
        assert_eq!(world.research.blights.len(), 1, "not before its time");
        assert!(!grown(&world, home));
        world.advance(&settings, due);
        assert_eq!(world.research.blights.len(), 2, "{:?}", world.research.blights);
        assert_eq!(world.research.blights[&near].since, due, "eats from the due moment");
        assert_eq!(world.research.blights[&home].since, START);
        assert!(grown(&world, home), "the old blight has spread");
        assert!(!grown(&world, near), "the new one spreads later");
    }

    #[test]
    fn the_astrophages_jump_to_the_nearest_star_by_its_straight_distance_ties_to_the_lowest_system() {
        let (mut world, settings, lea, others) = plague();
        let [first, second, third] = [others[0], others[1], others[2]];
        // Straight distance: the second (2, 2) is nearer than (3, 0) and
        // (0, 3), though not by the steps along the axes.
        place_star(&mut world, first, 3, 0);
        place_star(&mut world, second, 2, 2);
        place_star(&mut world, third, 0, 3);
        for system in [first, second, third] {
            settle_world(&mut world, system, 98, lea);
        }
        let due = GameMs(START.0 + spread_ms(&settings));
        world.advance(&settings, due);
        assert!(
            world.research.blights.contains_key(&second),
            "{:?}",
            world.research.blights
        );
        assert_eq!(world.research.blights.len(), 2);

        let (mut world, settings, lea, others) = plague();
        let [first, second, third] = [others[0], others[1], others[2]];
        place_star(&mut world, first, 0, 4);
        place_star(&mut world, third, 3, 0);
        place_star(&mut world, second, 0, -3);
        for system in [third, first, second] {
            settle_world(&mut world, system, 98, lea);
        }
        world.advance(&settings, due);
        assert!(
            world.research.blights.contains_key(&second),
            "a tie goes to the lower system: {:?}",
            world.research.blights
        );
        assert_eq!(world.research.blights.len(), 2);
    }

    #[test]
    fn the_distance_is_measured_from_the_star_that_spreads_not_from_the_map_corner() {
        let (_, settings, _, _) = plague();
        let due = GameMs(START.0 + spread_ms(&settings));
        // The far star lies on one axis of the map corner, the near one at
        // the side of the home: only a real difference tells them apart.
        for (far, near) in [((0, 50), (50, 40)), ((50, 0), (40, 50))] {
            let (mut world, settings, lea, others) = plague();
            let home = world.players[&lea].capital.unwrap().system_ref();
            place_star(&mut world, home, 50, 50);
            place_star(&mut world, others[0], far.0, far.1);
            place_star(&mut world, others[1], near.0, near.1);
            for system in [others[0], others[1]] {
                settle_world(&mut world, system, 98, lea);
            }
            world.advance(&settings, due);
            assert!(
                world.research.blights.contains_key(&others[1]),
                "the star at the side of the home is the nearest: {:?}",
                world.research.blights
            );
            assert_eq!(world.research.blights.len(), 2);
        }
    }

    #[test]
    fn a_long_advance_carries_the_astrophages_from_system_to_system() {
        let (mut world, settings, lea, others) = plague();
        let home = world.players[&lea].capital.unwrap().system_ref();
        // A line of stars: from each the next is the nearest not eaten yet.
        let line = [others[2], others[0], others[1]];
        for (step, system) in (1..).zip(line) {
            place_star(&mut world, system, step * 10, 0);
            settle_world(&mut world, system, 98, lea);
        }
        let spread = spread_ms(&settings);
        world.advance(&settings, GameMs(START.0 + 3 * spread));
        let eaten: Vec<(SystemRef, GameMs)> = world
            .research
            .blights
            .iter()
            .map(|(system, blight)| (*system, blight.since))
            .collect();
        let mut wanted = vec![(home, START)];
        for (step, system) in (1..).zip(line) {
            wanted.push((system, GameMs(START.0 + step * spread)));
        }
        wanted.sort();
        assert_eq!(eaten, wanted);
        world.advance(&settings, GameMs(START.0 + 6 * spread));
        let later: Vec<(SystemRef, GameMs)> = world
            .research
            .blights
            .iter()
            .map(|(system, blight)| (*system, blight.since))
            .collect();
        assert_eq!(later, wanted, "each system once, nothing eaten anew");
        assert!(line.iter().all(|system| grown(&world, *system)));
    }

    #[test]
    fn without_a_target_the_blight_has_spread_and_nothing_else_happens() {
        let (mut world, settings, lea, _) = plague();
        let home = world.players[&lea].capital.unwrap().system_ref();
        let due = GameMs(START.0 + spread_ms(&settings));
        world.advance(&settings, due);
        assert_eq!(world.research.blights.len(), 1);
        assert_eq!(world.research.blights[&home].since, START);
        assert!(grown(&world, home), "spent even without a target");
        assert_eq!(world.research.next_due(&settings, due), None, "nothing more is due");
        world.advance(&settings, GameMs(due.0 + 3 * spread_ms(&settings)));
        assert_eq!(world.research.blights.len(), 1);
    }

    #[test]
    fn a_system_whose_owners_all_know_the_antidote_is_passed_over() {
        let (mut world, settings, _, others) = plague();
        let [shielded, mixed] = [others[0], others[1]];
        let (nox, kaltmark) = (PlayerId(7), PlayerId(8));
        world
            .research
            .realms
            .entry(nox)
            .or_default()
            .done
            .insert(Tech::Antidote);
        place_star(&mut world, shielded, 1, 0);
        settle_world(&mut world, shielded, 98, nox);
        place_star(&mut world, mixed, 2, 0);
        settle_world(&mut world, mixed, 98, nox);
        settle_world(&mut world, mixed, 99, kaltmark);
        world.advance(&settings, GameMs(START.0 + spread_ms(&settings)));
        assert!(!world.research.blights.contains_key(&shielded), "protected");
        assert!(
            world.research.blights.contains_key(&mixed),
            "Kaltmark lacks the antidote: {:?}",
            world.research.blights
        );
    }

    #[test]
    fn the_astrophages_do_not_dim_the_world_of_an_owner_who_knows_the_antidote() {
        let (mut world, settings, _, others) = plague();
        let infested = others[0];
        let (nox, kaltmark) = (PlayerId(7), PlayerId(8));
        crate::research::teach(&mut world, nox, Tech::Antidote);
        let shielded = settle_world(&mut world, infested, 98, nox);
        let eaten = settle_world(&mut world, infested, 99, kaltmark);
        world.research.blights.insert(infested, Blight::new(START));
        sky::relight(&mut world, &settings, START);
        let loss = settings.value(Param::AstrophageEnergyLossPermille, START);
        assert_eq!(
            world.universe.planets[&shielded].light_permille, 1000,
            "Nox knows the antidote"
        );
        assert_eq!(
            world.universe.planets[&eaten].light_permille,
            1000 - loss,
            "Kaltmark lacks it"
        );
        assert!(world.research.blights.contains_key(&infested));
    }

    #[test]
    fn learning_the_antidote_shields_the_learner_while_the_blight_stays_for_a_co_owner() {
        let (mut world, settings, lea, _) = plague();
        rich(&mut world, lea);
        let capital = world.players[&lea].capital.unwrap();
        let home = capital.system_ref();
        let kaltmark = PlayerId(8);
        let neighbour = settle_world(&mut world, home, 99, kaltmark);
        let studies = world.research.realms.entry(lea).or_default();
        studies.done.extend([Tech::Communication1, Tech::Communication2]);
        let events = order(&mut world, &settings, START, start(lea, Project::Tech(Tech::Antidote))).unwrap();
        let EventKind::Research(Happened::Started { finishes, .. }) = events.last().unwrap().kind else {
            panic!("not started: {events:?}")
        };
        world.advance(&settings, finishes);
        assert!(knows(&world, lea, Tech::Antidote));
        assert!(
            world.research.blights.contains_key(&home),
            "Kaltmark lacks the antidote, the blight stays: {:?}",
            world.research.blights
        );
        let loss = settings.value(Param::AstrophageEnergyLossPermille, START);
        assert_eq!(world.universe.planets[&capital].light_permille, 1000, "Lea is shielded");
        assert_eq!(
            world.universe.planets[&neighbour].light_permille,
            1000 - loss,
            "Kaltmark is still eaten"
        );
    }

    #[test]
    fn the_admin_stops_the_spreading() {
        let (mut world, mut settings, lea, others) = plague();
        settings.change(Param::AstrophageSpread, 0, GameMs(0), true).unwrap();
        place_star(&mut world, others[0], 1, 0);
        settle_world(&mut world, others[0], 98, lea);
        world.advance(&settings, GameMs(START.0 + 3 * spread_ms(&settings)));
        assert_eq!(world.research.blights.len(), 1);
        assert_eq!(world.research.next_due(&settings, START), None);
    }

    #[test]
    fn a_switch_turned_off_before_the_due_moment_stops_a_blight_already_there() {
        let (mut world, mut settings, lea, others) = plague();
        place_star(&mut world, others[0], 1, 0);
        settle_world(&mut world, others[0], 98, lea);
        let spread = spread_ms(&settings);
        let off = GameMs(START.0 + spread / 2);
        settings.change(Param::AstrophageSpread, 0, off, true).unwrap();
        assert_eq!(
            world.research.next_due(&settings, START),
            None,
            "nothing is due any more"
        );
        world.advance(&settings, GameMs(START.0 + 3 * spread));
        assert_eq!(world.research.blights.len(), 1, "the blight did not spread");
    }

    #[test]
    fn the_spreading_is_due_for_research() {
        let (mut world, settings, lea, others) = plague();
        place_star(&mut world, others[0], 1, 0);
        settle_world(&mut world, others[0], 98, lea);
        place_star(&mut world, others[1], 2, 0);
        settle_world(&mut world, others[1], 98, lea);
        let spread = spread_ms(&settings);
        assert_eq!(
            world.research.next_due(&settings, START),
            Some(GameMs(START.0 + spread))
        );
        world.advance(&settings, GameMs(START.0 + spread));
        assert_eq!(
            world.research.next_due(&settings, GameMs(START.0 + spread)),
            Some(GameMs(START.0 + 2 * spread)),
            "the new blight spreads next"
        );
    }

    #[test]
    fn a_newly_eaten_world_loses_its_light() {
        let (mut world, settings, lea, others) = plague();
        place_star(&mut world, others[0], 1, 0);
        let place = settle_world(&mut world, others[0], 98, lea);
        let due = GameMs(START.0 + spread_ms(&settings));
        world.advance(&settings, GameMs(due.0 - 1));
        assert_eq!(world.universe.planets[&place].light_permille, PER_MILLE);
        world.advance(&settings, due);
        let loss = settings.value(Param::AstrophageEnergyLossPermille, due);
        assert_eq!(world.universe.planets[&place].light_permille, PER_MILLE - loss);
    }

    #[test]
    fn a_stored_blight_keeps_whether_it_has_spread() {
        let old: Blight = serde_json::from_str(r#"{"since":5}"#).unwrap();
        assert_eq!(old.since, GameMs(5));
        assert_ne!(
            serde_json::to_value(old).unwrap().get("grown"),
            Some(&serde_json::Value::Bool(true)),
            "an old blight has not spread"
        );
        let spent: Blight = serde_json::from_str(r#"{"since":5,"grown":true}"#).unwrap();
        assert_eq!(
            serde_json::to_value(spent).unwrap().get("grown"),
            Some(&serde_json::Value::Bool(true))
        );
    }

    // §57 slice 2: the Sternennetz keeps a list of goals after the goal.

    fn queue(
        world: &mut World,
        settings: &Settings,
        moment: GameMs,
        lea: PlayerId,
        tech: Option<Tech>,
    ) -> Result<Vec<crate::Event>, Refusal> {
        order(world, settings, moment, Order::Queue { player: lea, tech })
    }

    fn set_goal(world: &mut World, settings: &Settings, lea: PlayerId, tech: Option<Tech>) {
        order(world, settings, START, Order::Goal { player: lea, tech }).unwrap();
    }

    /// Lea with the Sternennetz, goal `Kommunikation 1` started by hand at
    /// `START` and `list` appended; returns when the goal ends.
    fn listed(world: &mut World, settings: &Settings, lea: PlayerId, list: &[Tech]) -> GameMs {
        rich(world, lea);
        let ended = on_the_way(
            world,
            settings,
            lea,
            true,
            Tech::Communication1,
            Project::Tech(Tech::Communication1),
        );
        for tech in list {
            queue(world, settings, START, lea, Some(*tech)).unwrap();
        }
        ended
    }

    #[test]
    fn the_list_max_is_a_live_number_from_one_to_twenty() {
        let spec = Param::ResearchListMax.spec();
        assert_eq!(spec.code, "research.list_max");
        assert_eq!((spec.lowest, spec.highest, spec.default), (1, 20, 5));
        assert!(spec.live);
        assert_eq!(Settings::defaults().value(Param::ResearchListMax, START), 5);
    }

    #[test]
    fn the_list_needs_the_star_net() {
        let (mut world, settings, lea) = round();
        set_goal(&mut world, &settings, lea, Some(Tech::Communication2));
        let refused = queue(&mut world, &settings, START, lea, Some(Tech::Communication3));
        assert_eq!(refused, Err(Refusal::Research(Denied::NeedsStarNet)));
        assert_eq!(world.research.studies_of(lea).list, Vec::<Tech>::new());
        teach(&mut world, lea, Tech::StarNet);
        let events = queue(&mut world, &settings, START, lea, Some(Tech::Communication3)).unwrap();
        assert_eq!(
            events.last().unwrap().kind,
            EventKind::Research(Happened::Queued {
                player: lea,
                tech: Some(Tech::Communication3),
            })
        );
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.list, vec![Tech::Communication3]);
        assert_eq!(studies.goal, Some(Tech::Communication2), "the goal stays");
    }

    #[test]
    fn entries_are_appended_at_the_end_until_the_list_is_full() {
        let (mut world, mut settings, lea) = round();
        settings.change(Param::ResearchListMax, 2, GameMs(0), true).unwrap();
        teach(&mut world, lea, Tech::StarNet);
        set_goal(&mut world, &settings, lea, Some(Tech::Communication1));
        queue(&mut world, &settings, START, lea, Some(Tech::Energetics)).unwrap();
        queue(&mut world, &settings, START, lea, Some(Tech::LanceLore)).unwrap();
        assert_eq!(
            world.research.studies_of(lea).list,
            vec![Tech::Energetics, Tech::LanceLore],
            "in the order given"
        );
        let refused = queue(&mut world, &settings, START, lea, Some(Tech::WarpTheory));
        assert_eq!(refused, Err(Refusal::Research(Denied::ListFull)));
        assert_eq!(
            world.research.studies_of(lea).list,
            vec![Tech::Energetics, Tech::LanceLore],
            "a full list stays as it is"
        );
    }

    #[test]
    fn the_list_max_counts_the_entries_not_the_goal() {
        let (mut world, mut settings, lea) = round();
        settings.change(Param::ResearchListMax, 1, GameMs(0), true).unwrap();
        teach(&mut world, lea, Tech::StarNet);
        set_goal(&mut world, &settings, lea, Some(Tech::Communication1));
        queue(&mut world, &settings, START, lea, Some(Tech::Energetics)).unwrap();
        let refused = queue(&mut world, &settings, START, lea, Some(Tech::LanceLore));
        assert_eq!(refused, Err(Refusal::Research(Denied::ListFull)));
        assert_eq!(world.research.studies_of(lea).list, vec![Tech::Energetics]);
    }

    #[test]
    fn a_tech_already_planned_is_refused() {
        let (mut world, settings, lea) = round();
        teach(&mut world, lea, Tech::StarNet);
        set_goal(&mut world, &settings, lea, Some(Tech::Communication2));
        let goal = queue(&mut world, &settings, START, lea, Some(Tech::Communication2));
        assert_eq!(goal, Err(Refusal::Research(Denied::Planned)), "the goal itself");
        queue(&mut world, &settings, START, lea, Some(Tech::Communication3)).unwrap();
        let twice = queue(&mut world, &settings, START, lea, Some(Tech::Communication3));
        assert_eq!(twice, Err(Refusal::Research(Denied::Planned)), "already in the list");
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.list, vec![Tech::Communication3]);
        assert_eq!(studies.goal, Some(Tech::Communication2));
    }

    #[test]
    fn a_known_tech_cannot_be_planned() {
        let (mut world, settings, lea) = round();
        teach(&mut world, lea, Tech::StarNet);
        teach(&mut world, lea, Tech::Communication1);
        let alone = queue(&mut world, &settings, START, lea, Some(Tech::Communication1));
        assert_eq!(alone, Err(Refusal::Research(Denied::Done)), "without a goal");
        assert_eq!(world.research.studies_of(lea).goal, None, "a known tech is no goal");
        set_goal(&mut world, &settings, lea, Some(Tech::Communication3));
        let after = queue(&mut world, &settings, START, lea, Some(Tech::Communication1));
        assert_eq!(after, Err(Refusal::Research(Denied::Done)), "after a goal");
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.list, Vec::<Tech>::new());
        assert_eq!(studies.goal, Some(Tech::Communication3));
    }

    #[test]
    fn without_a_goal_the_planned_tech_becomes_the_goal() {
        let (mut world, settings, lea) = round();
        teach(&mut world, lea, Tech::StarNet);
        let events = queue(&mut world, &settings, START, lea, Some(Tech::Communication2)).unwrap();
        assert_eq!(
            events.last().unwrap().kind,
            EventKind::Research(Happened::Queued {
                player: lea,
                tech: Some(Tech::Communication2),
            })
        );
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.goal, Some(Tech::Communication2));
        assert_eq!(studies.list, Vec::<Tech>::new());
    }

    #[test]
    fn a_goal_already_known_is_replaced_by_the_planned_tech() {
        let (mut world, settings, lea) = round();
        teach(&mut world, lea, Tech::StarNet);
        set_goal(&mut world, &settings, lea, Some(Tech::Communication1));
        teach(&mut world, lea, Tech::Communication1);
        queue(&mut world, &settings, START, lea, Some(Tech::Communication3)).unwrap();
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.goal, Some(Tech::Communication3));
        assert_eq!(studies.list, Vec::<Tech>::new());
    }

    #[test]
    fn the_star_net_goes_on_with_the_list_in_its_order() {
        let (mut world, settings, lea) = round();
        let ended = listed(&mut world, &settings, lea, &[Tech::Energetics, Tech::Communication2]);
        world.advance(&settings, GameMs(ended.0 + 1));
        let studies = world.research.studies_of(lea);
        assert!(studies.knows(Tech::Communication1));
        assert_eq!(studies.goal, Some(Tech::Energetics), "the first entry is the next goal");
        assert_eq!(studies.list, vec![Tech::Communication2]);
        assert_eq!(
            studies.running,
            Some(Running {
                project: Project::Tech(Tech::Energetics),
                started: ended,
                finishes: GameMs(ended.0 + Tech::Energetics.duration(&settings, ended)),
                auto: true,
            }),
            "starts by itself at the moment the goal was reached"
        );
        let second = studies.running.unwrap().finishes;
        world.advance(&settings, second);
        let studies = world.research.studies_of(lea);
        assert!(studies.knows(Tech::Energetics));
        assert_eq!(studies.goal, Some(Tech::Communication2));
        assert_eq!(studies.list, Vec::<Tech>::new());
        let running = studies.running.expect("the last entry goes on by itself");
        assert_eq!(running.project, Project::Tech(Tech::Communication2));
        assert_eq!(running.started, second);
        assert!(running.auto);
        world.advance(&settings, running.finishes);
        let studies = world.research.studies_of(lea);
        assert!(studies.knows(Tech::Communication2));
        assert_eq!(studies.goal, None, "an empty list leaves no goal");
        assert_eq!(studies.running, None);
    }

    #[test]
    fn entries_known_by_then_are_dropped() {
        let (mut world, settings, lea) = round();
        let ended = listed(
            &mut world,
            &settings,
            lea,
            &[Tech::Energetics, Tech::LanceLore, Tech::Communication2],
        );
        teach(&mut world, lea, Tech::Energetics);
        teach(&mut world, lea, Tech::LanceLore);
        world.advance(&settings, GameMs(ended.0 + 1));
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.goal, Some(Tech::Communication2));
        assert_eq!(studies.list, Vec::<Tech>::new(), "the known entries are gone");
        let running = studies.running.expect("the star net goes on");
        assert_eq!(running.project, Project::Tech(Tech::Communication2));
    }

    #[test]
    fn an_entry_reached_on_the_way_is_passed_over() {
        let (mut world, settings, lea) = round();
        let ended = listed(
            &mut world,
            &settings,
            lea,
            &[Tech::Communication3, Tech::Communication2, Tech::Energetics],
        );
        world.advance(&settings, GameMs(ended.0 + 1));
        assert_eq!(world.research.studies_of(lea).goal, Some(Tech::Communication3));
        assert_eq!(
            world.research.studies_of(lea).list,
            vec![Tech::Communication2, Tech::Energetics]
        );
        // Kommunikation 2 on the way, then the goal Kommunikation 3.
        for _step in 0..2 {
            let finishes = world.research.studies_of(lea).running.unwrap().finishes;
            world.advance(&settings, finishes);
        }
        let studies = world.research.studies_of(lea);
        assert!(studies.knows(Tech::Communication3));
        assert_eq!(
            studies.goal,
            Some(Tech::Energetics),
            "Kommunikation 2 came on the way and is skipped"
        );
        assert_eq!(studies.list, Vec::<Tech>::new());
        assert_eq!(
            studies.running.map(|running| running.project),
            Some(Project::Tech(Tech::Energetics))
        );
    }

    #[test]
    fn a_goal_reached_by_hand_also_takes_the_next_entry() {
        let (mut world, _, lea) = round();
        let settings = without_auto_goal();
        let ended = listed(&mut world, &settings, lea, &[Tech::Energetics, Tech::Communication2]);
        world.advance(&settings, GameMs(ended.0 + 1));
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.goal, Some(Tech::Energetics));
        assert_eq!(studies.list, vec![Tech::Communication2]);
        assert_eq!(studies.running, None, "with the auto goal off nothing starts");
    }

    #[test]
    fn a_research_that_is_not_the_goal_leaves_the_list() {
        let (mut world, settings, lea) = round();
        rich(&mut world, lea);
        let ended = on_the_way(
            &mut world,
            &settings,
            lea,
            true,
            Tech::Communication2,
            Project::Tech(Tech::Communication1),
        );
        queue(&mut world, &settings, START, lea, Some(Tech::Energetics)).unwrap();
        world.advance(&settings, GameMs(ended.0 + 1));
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.goal, Some(Tech::Communication2));
        assert_eq!(studies.list, vec![Tech::Energetics]);
    }

    #[test]
    fn clearing_the_list_is_never_refused() {
        let (mut world, settings, lea) = round();
        let events = queue(&mut world, &settings, START, lea, None).unwrap();
        assert_eq!(
            events.last().unwrap().kind,
            EventKind::Research(Happened::Queued {
                player: lea,
                tech: None
            }),
            "even without the star net"
        );
        teach(&mut world, lea, Tech::StarNet);
        set_goal(&mut world, &settings, lea, Some(Tech::Communication1));
        queue(&mut world, &settings, START, lea, Some(Tech::Energetics)).unwrap();
        queue(&mut world, &settings, START, lea, Some(Tech::Communication2)).unwrap();
        world.research.realms.get_mut(&lea).unwrap().done.remove(&Tech::StarNet);
        queue(&mut world, &settings, START, lea, None).unwrap();
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.list, Vec::<Tech>::new());
        assert_eq!(studies.goal, Some(Tech::Communication1), "the goal stays");
    }

    #[test]
    fn a_goal_changed_by_hand_leaves_the_list() {
        let (mut world, settings, lea) = round();
        teach(&mut world, lea, Tech::StarNet);
        set_goal(&mut world, &settings, lea, Some(Tech::Communication1));
        queue(&mut world, &settings, START, lea, Some(Tech::Energetics)).unwrap();
        queue(&mut world, &settings, START, lea, Some(Tech::Communication2)).unwrap();
        let list = vec![Tech::Energetics, Tech::Communication2];
        set_goal(&mut world, &settings, lea, Some(Tech::LanceLore));
        assert_eq!(world.research.studies_of(lea).list, list);
        set_goal(&mut world, &settings, lea, None);
        let studies = world.research.studies_of(lea);
        assert_eq!(studies.goal, None);
        assert_eq!(studies.list, list);
    }

    #[test]
    fn an_empty_list_is_not_stored_and_a_full_one_is_kept() {
        let empty = serde_json::to_value(Studies::default()).unwrap();
        assert_eq!(empty.get("list"), None);
        let old: Studies = serde_json::from_str("{}").unwrap();
        assert_eq!(old.list, Vec::<Tech>::new());
        let studies = Studies {
            list: vec![Tech::Energetics, Tech::Communication2],
            ..Studies::default()
        };
        let stored = serde_json::to_string(&studies).unwrap();
        let back: Studies = serde_json::from_str(&stored).unwrap();
        assert_eq!(back.list, studies.list);
    }
}
