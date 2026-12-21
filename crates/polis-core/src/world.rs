//! The world of a round, the commands of the players and the events they cause.
//!
//! Every change of the world is an event. The server appends the events to the
//! store in the same transaction as the command; the round archive, the admin
//! log of player actions and the Runden-Rewind are read from them.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};

use crate::economy::{Building, HomeWorld, ticks_between};
use crate::fleets::design::Rules;
use crate::fleets::{FleetCommand, FleetEvent, FleetRefusal, Navy, Stage};
use crate::ground::{Ground, GroundEvent, GroundOrder};
use crate::intel::{Intel, IntelCommand, IntelEvent, IntelRefusal};
use crate::system::System;
use crate::trade::{self, Terms, Trade, TradeCommand, TradeEvent};
use crate::universe::{BeltError, Facility, Good, Place, Price, Rates, SystemRef, Universe};

/// The seat of a player in the round (1, 2, …).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct PlayerId(pub u32);

/// A player of the round.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Player {
    /// The name shown to the others.
    pub name: String,
    /// When the player joined.
    pub joined: GameMs,
    /// The home world of the first slice (ore and mines).
    pub home: HomeWorld,
    /// The seat of the realm in the universe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capital: Option<Place>,
}

/// A command of a system that is not modelled yet: the system and a verb.
/// Each system replaces it with typed commands when it is built.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Act {
    /// The system the command belongs to.
    pub system: System,
    /// What the player wants, such as `open-route`.
    pub verb: String,
}

/// What a player asks the world to do.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Command {
    /// Take a seat in the round.
    Join {
        /// The name shown to the others.
        name: String,
    },
    /// Put a building on the home world.
    Build {
        /// Who builds.
        player: PlayerId,
        /// What.
        building: Building,
    },
    /// Raise a facility of an own world by one level.
    Raise {
        /// Who builds.
        player: PlayerId,
        /// Where.
        world: Place,
        /// What.
        facility: Facility,
    },
    /// Put a workshop for `good` on a free slot of an own world.
    PlaceWorkshop {
        /// Who builds.
        player: PlayerId,
        /// Where.
        world: Place,
        /// What it makes.
        good: Good,
    },
    /// Take a workshop for `good` off an own world; the slot is free again.
    ClearWorkshop {
        /// Who.
        player: PlayerId,
        /// Where.
        world: Place,
        /// What it made.
        good: Good,
    },
    /// An order of the ground war.
    Ground(GroundOrder),
    /// An order of politics (okf/features/politics.md).
    Politics {
        /// Who orders.
        player: PlayerId,
        /// What.
        order: crate::politics::Order,
    },
    /// A command of trade, convoys, pirates and supply.
    Trade(TradeCommand),
    /// An order in a mission.
    Mission(crate::missions::Order),
    /// An order in or about a guild.
    Guild(crate::guilds::Order),
    /// A command of scouting and espionage (okf/features/intel.md).
    Intel(IntelCommand),
    /// An order of research, Astronomie and the Dyson swarm.
    Research(crate::research::Order),
    /// A command of the jump gates.
    Gates(crate::gates::Order),
    /// A command of Ordal.
    Ordal(crate::ordal::Order),
    /// A command of the houses and the succession (`houses`).
    Houses(crate::houses::HouseCommand),
    /// A command of influence (`influence`).
    Influence(crate::influence::InfluenceCommand),
    /// A command of the fleets (B2).
    Fleet(FleetCommand),
    /// A realm names a friend or ends a friendship.
    Friends(crate::friends::Order),
    /// Claim the asteroid belt of a system: needs an own world and a
    /// Bergungsschiff of the realm there (§12, E/v3-politics/6).
    ClaimBelt {
        /// Who claims.
        player: PlayerId,
        /// The system of the belt.
        system: SystemRef,
    },
    /// A command of a system.
    Act(Act),
}

impl Command {
    /// The system a command belongs to, `None` for the commands of the frame
    /// (join, home world, worlds).
    #[must_use]
    pub fn system(&self) -> Option<System> {
        match self {
            Command::Houses(command) => Some(command.system()),
            Command::Influence(_) => Some(System::Influence),
            Command::Ground(_) => Some(System::GroundWar),
            Command::Friends(_) => Some(System::Relations),
            Command::Politics { order, .. } => Some(order.system()),
            Command::Trade(command) => Some(command.system()),
            Command::Mission(_) => Some(System::Missions),
            Command::Guild(_) => Some(System::Guilds),
            Command::Intel(_) => Some(System::Intel),
            Command::Research(_) => Some(System::Research),
            Command::Gates(_) => Some(System::Gates),
            Command::Ordal(_) => Some(System::Ordal),
            Command::Fleet(_) | Command::ClaimBelt { .. } => Some(System::Fleets),
            Command::Act(act) => Some(act.system),
            Command::Join { .. }
            | Command::Build { .. }
            | Command::Raise { .. }
            | Command::PlaceWorkshop { .. }
            | Command::ClearWorkshop { .. } => None,
        }
    }
}

/// What happened.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum EventKind {
    /// A player took a seat.
    Joined {
        /// The new seat.
        player: PlayerId,
        /// The name.
        name: String,
    },
    /// A player put up a building.
    Built {
        /// Who built.
        player: PlayerId,
        /// What.
        building: Building,
        /// Its level after building.
        level: i64,
        /// The ore it cost.
        cost: i64,
    },
    /// A realm was founded on a world of the universe.
    Founded {
        /// Whose realm.
        player: PlayerId,
        /// The home world.
        world: Place,
    },
    /// A facility went up by one level.
    Raised {
        /// Who built.
        player: PlayerId,
        /// Where.
        world: Place,
        /// What.
        facility: Facility,
        /// The level after building.
        level: i64,
        /// What it cost.
        price: Price,
    },
    /// A workshop took a slot.
    WorkshopPlaced {
        /// Who built.
        player: PlayerId,
        /// Where.
        world: Place,
        /// What it makes.
        good: Good,
        /// The Adamant it cost.
        cost: i64,
    },
    /// A workshop gave its slot back.
    WorkshopCleared {
        /// Who.
        player: PlayerId,
        /// Where.
        world: Place,
        /// What it made.
        good: Good,
    },
    /// The standing of a player when the admin closed the round, so that the
    /// archive and the Runden-Rewind read facts, not a later state.
    Standing {
        /// The seat.
        player: PlayerId,
        /// The ore in store at the cutoff.
        stock: i64,
        /// The mines at the cutoff.
        mines: i64,
    },
    /// Something happened in politics.
    Politics {
        /// Whose realm.
        player: PlayerId,
        /// What.
        deed: crate::politics::Deed,
    },
    /// Something of trade, convoys, pirates or supply.
    Trade(TradeEvent),
    /// The admin closed the round; the game goes on until the next round.
    Closed {
        /// The players with a seat at the cutoff.
        participants: u32,
    },
    /// Something of the ground war.
    Ground(GroundEvent),
    /// Something in a mission.
    Mission(crate::missions::Happened),
    /// Something in a guild.
    Guild(crate::guilds::Happened),
    /// Scouting and espionage.
    Intel(IntelEvent),
    /// Research, Astronomie or the Dyson swarm.
    Research(crate::research::Happened),
    /// Something a command of the jump gates did.
    Gates(crate::gates::Happening),
    /// Something a command of Ordal did.
    Ordal(crate::ordal::Happening),
    /// Houses and the succession.
    Houses(crate::houses::HouseEvent),
    /// Influence.
    Influence(crate::influence::InfluenceEvent),
    /// What a command of the fleets did (B2).
    Fleet(FleetEvent),
    /// A friend named or a friendship ended.
    Friends(crate::friends::Happened),
    /// A realm claimed the asteroid belt of a system; from then on it yields
    /// to the realm alone. The only way a belt is claimed, so a rebuild from
    /// the stored commands claims it again.
    BeltClaimed {
        /// Who claimed.
        player: PlayerId,
        /// The system of the belt.
        system: SystemRef,
    },
}

/// An event with its place in the history.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Event {
    /// The number of the event in the round (1, 2, …).
    pub seq: u64,
    /// The game time it took effect.
    pub happened: GameMs,
    /// The version of the settings it was computed with.
    pub settings_version: u64,
    /// What happened.
    pub kind: EventKind,
}

/// Why the world refused a command.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// The system is not built yet.
    #[error("Noch nicht gebaut: {0:?}")]
    NotBuilt(System),
    /// The round is full.
    #[error("Die Runde ist voll")]
    RoundFull,
    /// A name is empty or taken.
    #[error("Dieser Name ist leer oder vergeben")]
    BadName,
    /// The seat does not exist.
    #[error("Diesen Spieler gibt es nicht")]
    UnknownPlayer,
    /// Every slot for the building is taken.
    #[error("Kein Bauplatz mehr frei")]
    NoSlot,
    /// No world of the universe is free for a new realm.
    #[error("Keine Welt mehr frei")]
    NoFreeWorld,
    /// The world does not exist.
    #[error("Diese Welt gibt es nicht")]
    UnknownWorld,
    /// The world belongs to someone else.
    #[error("Diese Welt gehört dir nicht")]
    NotYours,
    /// The good cannot be made on this kind of world, or is mined, not made.
    #[error("{0} lässt sich auf dieser Welt nicht herstellen")]
    WrongWorld(&'static str),
    /// No workshop makes this good here.
    #[error("Hier steht keine Werkstatt für {0}")]
    NoWorkshop(&'static str),
    /// The stock does not pay the price.
    #[error("Zu teuer: {} Adamant und {} Psikristall nötig", .0.adamant, .0.psikristall)]
    CannotPay(Price),
    /// The army does not exist.
    #[error("Diese Armee gibt es nicht")]
    UnknownArmy,
    /// The army belongs to someone else.
    #[error("Diese Armee gehört dir nicht")]
    NotYourArmy,
    /// The design does not exist or is not the player's.
    #[error("Diesen Entwurf gibt es nicht")]
    UnknownDesign,
    /// The army stands on another world.
    #[error("Die Armee steht auf einer anderen Welt")]
    ElsewhereArmy,
    /// The army has as many regiments as allowed.
    #[error("Die Armee hat keinen Platz für ein weiteres Regiment")]
    ArmyFull,
    /// The army is in garrison, not on a battlefield.
    #[error("Die Armee steht auf keinem Schlachtfeld")]
    NotInField,
    /// The army is on a battlefield already.
    #[error("Die Armee steht schon im Feld")]
    InField,
    /// The player owns the world.
    #[error("Das ist deine eigene Welt")]
    OwnWorld,
    /// The player does not know the system of the world.
    #[error("Diese Welt kennst du nicht")]
    UnknownTarget,
    /// A capital cannot be attacked.
    #[error("Eine Hauptwelt lässt sich nicht erobern")]
    Capital,
    /// No hex of the battlefield is free.
    #[error("Auf dem Schlachtfeld ist kein Feld mehr frei")]
    NoRoom,
    /// The Promethium of the transport does not reach.
    #[error("Zu wenig Promethium für die Landung: {needed} nötig, {stock} da")]
    NoFuel {
        /// What it costs.
        needed: i64,
        /// What is in store.
        stock: i64,
    },
    /// The steps do not reach.
    #[error("Dorthin reichen die Schritte nicht")]
    OutOfReach,
    /// The stance changes only before the first step.
    #[error("Die Haltung wechselst du vor dem ersten Schritt")]
    StanceLocked,
    /// The command points do not reach.
    #[error("Zu wenig Befehlspunkte: {needed} nötig, {left} da")]
    NoPoints {
        /// What it costs.
        needed: i64,
        /// What is left.
        left: i64,
    },
    /// The target is the player's own.
    #[error("Eigene Truppen greifst du nicht an")]
    OwnTroops,
    /// The rules of politics do not allow it; the text says why.
    #[error("{0}")]
    Politics(String),
    /// Start and target are the same world.
    #[error("Start und Ziel sind dieselbe Welt")]
    SameWorld,
    /// Convoys do not fly between galaxies (only through gates).
    #[error("Zwischen den Galaxien fliegt kein Konvoi ohne Tor")]
    OtherGalaxy,
    /// Nothing to carry.
    #[error("Nichts zu laden")]
    NothingToCarry,
    /// Too few free freighters.
    #[error("Zu wenig Frachtläufer: {needed} nötig, {free} frei")]
    FewFreighters {
        /// Needed.
        needed: i64,
        /// Free.
        free: i64,
    },
    /// Too little of a good in stock.
    #[error("Zu wenig im Lager: {needed} nötig, {stock} da")]
    TooLittle {
        /// Needed.
        needed: i64,
        /// In stock.
        stock: i64,
    },
    /// The route does not exist.
    #[error("Diese Route gibt es nicht")]
    UnknownRoute,
    /// The route belongs to someone else.
    #[error("Diese Route gehört dir nicht")]
    NotYourRoute,
    /// No escort ship is free.
    #[error("Kein Geleitschiff frei")]
    NoEscort,
    /// The pirate area does not exist.
    #[error("Dieses Piratengebiet gibt es nicht")]
    UnknownArea,
    /// Too few rested fighters stand idle in range of the nest.
    #[error("Zum Ausheben braucht es {needed} Jäger in Reichweite des Nests, es stehen {have} bereit")]
    FewFighters {
        /// Needed.
        needed: i64,
        /// Idle fighters.
        have: i64,
    },
    /// Too few rested fighters in range, but waiting for tired ones helps.
    #[error(
        "Zum Ausheben braucht es {needed} Jäger in Reichweite des Nests, es stehen {have} bereit, {tired} sind vom letzten Ausheben noch erschöpft"
    )]
    FleetsTired {
        /// Needed.
        needed: i64,
        /// Rested fighters in range.
        have: i64,
        /// Fighters of tired fleets in range.
        tired: i64,
    },
    /// The toll is above the highest.
    #[error("Der Zoll darf höchstens {0} % sein")]
    TollTooHigh(i64),
    /// The flight does not exist.
    #[error("Diesen Flug gibt es nicht")]
    UnknownConvoy,
    /// The flight belongs to someone else.
    #[error("Dieser Flug gehört dir nicht")]
    NotYourConvoy,
    /// The flight cannot turn.
    #[error("Dieser Flug lässt sich nicht zurückrufen")]
    CannotRecall,
    /// The goods are not traded so.
    #[error("So wird an der Börse nicht getauscht")]
    NotTraded,
    /// The offer does not exist.
    #[error("Dieses Angebot gibt es nicht mehr")]
    UnknownOffer,
    /// The own offer cannot be taken.
    #[error("Das ist dein eigenes Angebot")]
    OwnOffer,
    /// The offer belongs to someone else.
    #[error("Dieses Angebot gehört dir nicht")]
    NotYourOffer,
    /// A rule of a system forbids it; the text says which.
    #[error("{0}")]
    NotAllowed(&'static str),
    /// A rule of scouting and espionage.
    #[error(transparent)]
    Intel(IntelRefusal),
    /// Research refused the order.
    #[error("{0}")]
    Research(#[from] crate::research::Denied),
    /// A rule of a system forbids it; the text says which.
    #[error("{0}")]
    Forbidden(String),
    /// The houses refused.
    #[error(transparent)]
    Houses(#[from] crate::houses::HouseRefusal),
    /// Influence refused.
    #[error(transparent)]
    Influence(#[from] crate::influence::InfluenceRefusal),
    /// The fleets refused (B2).
    #[error(transparent)]
    Fleet(#[from] FleetRefusal),
    /// Friends refused.
    #[error(transparent)]
    Friends(#[from] crate::friends::Refusal),
    /// The asteroid belt cannot be claimed.
    #[error(transparent)]
    Belt(#[from] BeltError),
    /// No Bergungsschiff of the realm stands in the system of the belt.
    #[error("Kein Bergungsschiff im System")]
    NoSalvageShip,
    /// The ore does not reach.
    #[error("Zu wenig Erz: {cost} nötig, {stock} da")]
    TooExpensive {
        /// What it costs.
        cost: i64,
        /// What is in store.
        stock: i64,
    },
}

/// The world of one round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct World {
    /// The players by seat.
    pub players: BTreeMap<PlayerId, Player>,
    /// The number of the last event.
    pub seq: u64,
    /// The end of the last tick that yielded.
    pub settled: GameMs,
    /// The galaxies, systems and worlds; drawn when the first realm is founded.
    #[serde(default)]
    pub universe: Universe,
    /// Designs, armies and battlefields of the ground war.
    #[serde(default, skip_serializing_if = "Ground::is_empty")]
    pub ground: Ground,
    /// The forms of rule, traits and memories of the worlds, the seats of
    /// the rulers (okf/features/politics.md).
    #[serde(default)]
    pub politics: crate::politics::Shared<crate::politics::Politics>,
    /// Trade, convoys, pirates and supply.
    #[serde(default)]
    pub trade: Trade,
    /// The missions of each player.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub journals: BTreeMap<PlayerId, std::sync::Arc<crate::missions::Journal>>,
    /// The guilds of the round.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub guilds: BTreeMap<crate::guilds::GuildId, crate::guilds::Guild>,
    /// Probes, reports, Abwehr and the trace map (okf/features/intel.md). Boxed like the
    /// navy: the world is held in the server futures.
    #[serde(default)]
    pub intel: Box<Intel>,
    /// Research, Astronomie, the swarms and the astrophages.
    #[serde(default)]
    pub research: crate::research::Research,
    /// The jump gates, the guilds of navigators and the streams.
    #[serde(default)]
    pub gates: crate::gates::Gates,
    /// Ordal and the Richtquarz.
    #[serde(default)]
    pub ordal: crate::ordal::Ordal,
    /// The houses led by the game and the dynasties of the realms.
    #[serde(default)]
    pub houses: crate::houses::Houses,
    /// Corridors, beacons and the shares of powers.
    #[serde(default)]
    pub influence: crate::influence::Influence,
    /// The power from outside, once it appeared (§43).
    #[serde(default)]
    pub storm: Option<crate::outside::Storm>,
    /// Who has named whom as a friend.
    #[serde(default)]
    pub friends: crate::friends::Friends,
    /// The fleets, shipyards, rings and battles (B2). Boxed: the world is
    /// held in the server futures, which `clippy::large_futures` caps.
    #[serde(default)]
    pub navy: Box<Navy>,
}

/// The next line of a grid of `span` ms that lies after `moment`.
fn next_grid_line(moment: GameMs, span: i64) -> i64 {
    (moment.0 / span).saturating_add(1).saturating_mul(span)
}

impl World {
    /// Applies `command` at the game time `moment` and returns its events.
    ///
    /// # Errors
    ///
    /// Refuses a command the rules do not allow, and every command of a system
    /// that is not built yet.
    pub fn apply(&mut self, settings: &Settings, moment: GameMs, command: &Command) -> Result<Vec<Event>, Refusal> {
        self.advance(settings, moment);
        let settled: Vec<Event> = crate::houses::settle(self, settings, moment)
            .into_iter()
            .map(|(happened, kind)| self.event(settings, happened, kind))
            .collect();
        let mut done = match command {
            Command::Join { name } => self.join(settings, moment, name),
            Command::Build { player, building } => self.build(settings, moment, *player, *building),
            Command::Raise {
                player,
                world,
                facility,
            } => self.raise(settings, moment, *player, *world, *facility),
            Command::PlaceWorkshop { player, world, good } => {
                self.place_workshop(settings, moment, *player, *world, *good)
            }
            Command::ClearWorkshop { player, world, good } => {
                self.clear_workshop(settings, moment, *player, *world, *good)
            }
            Command::Ground(order) => self.ground_order(settings, moment, order),
            Command::Politics { player, order } => {
                crate::politics::orders::apply(self, settings, moment, *player, order)
            }
            Command::Trade(command) => {
                let terms = Terms::new(settings, moment);
                let done = trade::command::apply(self, &terms, command)?;
                Ok(done
                    .into_iter()
                    .map(|kind| self.event(settings, moment, EventKind::Trade(kind)))
                    .collect())
            }
            Command::Mission(order) => {
                let kinds = crate::missions::apply(self, settings, moment, order)?;
                Ok(self.events_of(settings, moment, kinds.into_iter()))
            }
            Command::Guild(order) => {
                let kinds = crate::guilds::apply(self, settings, moment, order)?;
                crate::research::sky::relight(self, settings, moment);
                Ok(self.events_of(settings, moment, kinds.into_iter()))
            }
            Command::Intel(intel) => {
                let kinds = crate::intel::apply(self, settings, moment, intel)?;
                Ok(crate::intel::numbered(self, settings, moment, kinds))
            }
            Command::Research(order) => {
                if !self.players.contains_key(&order.player()) {
                    return Err(Refusal::UnknownPlayer);
                }
                let happened = self.order_research(settings, moment, order)?;
                Ok(vec![self.event(settings, moment, EventKind::Research(happened))])
            }
            Command::Gates(order) => {
                let happened = crate::gates::orders::apply(self, settings, moment, order)?;
                Ok(happened
                    .into_iter()
                    .map(|what| self.event(settings, moment, EventKind::Gates(what)))
                    .collect())
            }
            Command::Ordal(order) => {
                let happened = crate::ordal::apply(self, settings, moment, order)?;
                Ok(happened
                    .into_iter()
                    .map(|what| self.event(settings, moment, EventKind::Ordal(what)))
                    .collect())
            }
            Command::Houses(order) => crate::houses::apply(self, settings, moment, order)
                .map(|events| self.events_of(settings, moment, events.into_iter().map(EventKind::Houses)))
                .map_err(Refusal::from),
            Command::Influence(order) => crate::influence::apply(self, settings, moment, order)
                .map(|events| self.events_of(settings, moment, events.into_iter().map(EventKind::Influence)))
                .map_err(Refusal::from),
            Command::Fleet(order) => self.fleet(settings, moment, order),
            Command::Friends(order) => {
                let happened = crate::friends::apply(self, *order)?;
                crate::research::sky::relight(self, settings, moment);
                Ok(vec![self.event(settings, moment, EventKind::Friends(happened))])
            }
            Command::ClaimBelt { player, system } => self.claim_belt(settings, moment, *player, *system),
            Command::Act(act) => Err(Refusal::NotBuilt(act.system)),
        }?;
        if settled.is_empty() {
            return Ok(done);
        }
        let mut every = settled;
        every.append(&mut done);
        Ok(every)
    }

    fn events_of(&mut self, settings: &Settings, moment: GameMs, kinds: impl Iterator<Item = EventKind>) -> Vec<Event> {
        kinds.map(|kind| self.event(settings, moment, kind)).collect()
    }

    fn fleet(&mut self, settings: &Settings, moment: GameMs, order: &FleetCommand) -> Result<Vec<Event>, Refusal> {
        if !self.players.contains_key(&order.player()) {
            return Err(Refusal::UnknownPlayer);
        }
        if matches!(
            order,
            FleetCommand::Draft { .. } | FleetCommand::OrderShips { .. } | FleetCommand::Launch { .. }
        ) && !crate::research::knows(self, order.player(), crate::research::Tech::Communication1)
        {
            return Err(Refusal::NotAllowed("Die Raumfahrt beginnt erst mit Kommunikation 1"));
        }
        let capitals = self
            .players
            .iter()
            .filter_map(|(seat, player)| player.capital.map(|capital| (*seat, capital)))
            .collect();
        // Only a launch needs it, and only for the player who gives it.
        let pace = if matches!(order, FleetCommand::Launch { .. }) {
            crate::politics::flight_pace(self, settings, moment, order.player())
        } else {
            crate::universe::PER_MILLE
        };
        let mut stage = Stage {
            universe: &mut self.universe,
            capitals,
            pace,
        };
        let done = self.navy.apply(&mut stage, Rules { settings, moment }, order)?;
        Ok(vec![self.event(settings, moment, EventKind::Fleet(done))])
    }

    /// The next moment, at or before `until`, at which a system changes the
    /// world by itself (a deadline, an announcement, the end of a wait, a
    /// research that falls due).
    fn next_rule(&self, settings: &Settings, until: GameMs) -> Option<GameMs> {
        [
            crate::missions::next_due(self, settings),
            crate::guilds::next_due(self, settings),
            self.research.next_due(settings, self.settled),
        ]
        .into_iter()
        .flatten()
        .filter(|moment| *moment <= until)
        .min()
    }

    /// Lets every tick that ends by `until` yield and every rule that falls
    /// due by then act, in the order of time, so that how often the world is
    /// advanced does not change it. Neither is an event: both follow from
    /// the time. Probes due by `until` land first (okf/features/intel.md).
    pub fn advance(&mut self, settings: &Settings, until: GameMs) {
        if !self.ground.fronts.is_empty() {
            let lords = self
                .ground
                .fronts
                .keys()
                .map(|place| (*place, self.universe.planets.get(place).and_then(|planet| planet.owner)))
                .collect();
            self.ground.advance(settings, until, &lords);
        }
        crate::intel::settle(self, settings, until);
        crate::research::sky::relight(self, settings, self.settled);
        while let Some(moment) = self.next_rule(settings, until) {
            let research_due = self.research.next_due(settings, self.settled) == Some(moment);
            self.pass_time(settings, moment);
            if research_due {
                self.settle_research(settings, moment);
            }
            crate::missions::settle(self, settings, moment);
            crate::guilds::settle(self, settings, moment);
            if self.next_rule(settings, until) == Some(moment) {
                break;
            }
        }
        self.pass_time(settings, until);
        crate::outside::arrive(self, settings, until);
    }

    /// Lets time pass up to `until`: production tick by tick, and in between
    /// the yards, rings, arrivals and battle rounds of the fleets in the
    /// order of their moments.
    fn pass_time(&mut self, settings: &Settings, until: GameMs) {
        loop {
            let pending = self.navy.next_due().filter(|moment| *moment <= until);
            let stop = pending.unwrap_or(until);
            self.produce(settings, stop);
            self.navy.catch_up(&self.universe, stop);
            match pending {
                Some(moment) => self.navy.happen(settings, moment, &mut self.universe),
                None => return,
            }
        }
    }

    /// Lets every tick that ends by `until` yield, with trade settling in
    /// between. A tick takes the numbers valid at its start.
    pub(crate) fn produce(&mut self, settings: &Settings, until: GameMs) {
        loop {
            match trade::next_due(self, settings).filter(|next| *next <= until) {
                Some(next) => {
                    self.advance_ticks(settings, next);
                    trade::settle(self, settings, next);
                }
                None => return self.advance_ticks(settings, until),
            }
        }
    }

    /// Lets the ticks that end by `until` yield, without trade.
    fn advance_ticks(&mut self, settings: &Settings, until: GameMs) {
        loop {
            let tick = settings.value(Param::ClockTickMs, self.settled);
            // A stretch ends at the next change of a number or at the next
            // week of the clock (a fixed grid, so how often the world is
            // advanced does not change it): what a world keeps of its output
            // moves with loyalty and mood.
            let span = settings.value(Param::PoliticsWeekMs, self.settled).max(tick);
            let week = next_grid_line(self.settled, span);
            let change = settings
                .next_change_after(self.settled)
                .map_or(GameMs(week), |next| GameMs(next.0.min(week)));
            let ticks = ticks_between(self.settled, until, Some(change), tick);
            if ticks == 0 {
                break;
            }
            for player in self.players.values_mut() {
                let gained = player.home.output(settings, self.settled).saturating_mul(ticks);
                player.home.ore = player.home.ore.saturating_add(gained);
            }
            let rates = Rates::valid_at(settings, self.settled);
            let houses = &self.houses;
            let kept: Vec<(Place, i64)> = self
                .universe
                .planets
                .iter()
                .filter(|(place, planet)| planet.owner.is_some() && !houses.is_lost(planet.owner, **place))
                .map(|(place, _)| {
                    (
                        *place,
                        crate::politics::output_share(self, settings, self.settled, *place),
                    )
                })
                .collect();
            for (place, share) in kept {
                if let Some(planet) = self.universe.planets.get_mut(&place) {
                    planet.pass(&rates.kept(share), ticks);
                }
            }
            self.universe
                .yield_belts(settings, self.settled, &rates, ticks, |owner, place| {
                    !self.houses.is_lost(Some(owner), place)
                });
            self.settled = GameMs(self.settled.0 + ticks * tick);
            crate::gates::pass(self, settings, self.settled);
        }
        crate::politics::orders::settle(self, settings, until);
    }

    /// The world as it stands at `moment`, without changing this one.
    #[must_use]
    pub fn as_of(&self, settings: &Settings, moment: GameMs) -> Self {
        let mut later = self.clone();
        later.advance(settings, moment);
        crate::houses::settle(&mut later, settings, moment);
        later
    }

    /// Closes the round at `moment`: one `Standing` per player, then
    /// `Closed`. The world itself goes on; the events are the cutoff.
    pub fn close(&mut self, settings: &Settings, moment: GameMs) -> Vec<Event> {
        self.advance(settings, moment);
        let standings: Vec<EventKind> = self
            .players
            .iter()
            .map(|(seat, player)| EventKind::Standing {
                player: *seat,
                stock: player.home.ore,
                mines: player.home.mines,
            })
            .collect();
        let participants = u32::try_from(standings.len()).unwrap_or(u32::MAX);
        let mut events: Vec<Event> = standings
            .into_iter()
            .map(|kind| self.event(settings, moment, kind))
            .collect();
        events.push(self.event(settings, moment, EventKind::Closed { participants }));
        events
    }

    /// The score of a player at `moment` (`crate::score`); `None` for a
    /// player not in the round.
    #[must_use]
    pub fn score(&self, settings: &Settings, moment: GameMs, player: PlayerId) -> Option<i64> {
        crate::score::points(self, settings, moment, player).map(|points| points.total)
    }

    fn join(&mut self, settings: &Settings, moment: GameMs, name: &str) -> Result<Vec<Event>, Refusal> {
        let name = name.trim();
        let longest = settings.value(Param::RoundNameMaxChars, moment);
        let length = i64::try_from(name.chars().count()).unwrap_or(i64::MAX);
        if name.is_empty() || length > longest || self.players.values().any(|player| player.name == name) {
            return Err(Refusal::BadName);
        }
        let limit = settings.value(polis_config::Param::RoundMaxPlayers, moment);
        if i64::try_from(self.players.len()).unwrap_or(i64::MAX) >= limit {
            return Err(Refusal::RoundFull);
        }
        let seat = self.players.keys().next_back().map_or(1, |last| last.0 + 1);
        let player = PlayerId(seat);
        let terms = Terms::new(settings, moment);
        if self.universe.planets.is_empty() {
            self.universe = Universe::generate(settings, moment);
            self.trade.draw_areas(&terms, &self.universe.systems);
        }
        crate::gates::found(self, settings, moment);
        let capital = self
            .universe
            .found_realm(settings, moment, player)
            .ok_or(Refusal::NoFreeWorld)?;
        self.players.insert(
            player,
            Player {
                name: name.to_owned(),
                joined: moment,
                home: HomeWorld::founded(settings, moment),
                capital: Some(capital),
            },
        );
        self.trade.found(&terms, player);
        let joined = self.event(
            settings,
            moment,
            EventKind::Joined {
                player,
                name: name.to_owned(),
            },
        );
        crate::politics::orders::found(self, settings, moment, player);
        let founded = self.event(settings, moment, EventKind::Founded { player, world: capital });
        // what falls due at once for the new seat (a mission offered on joining)
        self.advance(settings, moment);
        Ok(vec![joined, founded])
    }

    fn own_world(&mut self, player: PlayerId, world: Place) -> Result<&mut crate::universe::Planet, Refusal> {
        if !self.players.contains_key(&player) {
            return Err(Refusal::UnknownPlayer);
        }
        let planet = self.universe.planets.get_mut(&world).ok_or(Refusal::UnknownWorld)?;
        if planet.owner != Some(player) {
            return Err(Refusal::NotYours);
        }
        Ok(planet)
    }

    fn raise(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        world: Place,
        facility: Facility,
    ) -> Result<Vec<Event>, Refusal> {
        let planet = self.own_world(player, world)?;
        let price = planet.cost(facility, settings, moment);
        if !planet.affords(price) {
            return Err(Refusal::CannotPay(price));
        }
        planet.pay_price(price);
        let level = planet.level(facility) + 1;
        planet.facilities.insert(facility, level);
        Ok(vec![self.event(
            settings,
            moment,
            EventKind::Raised {
                player,
                world,
                facility,
                level,
                price,
            },
        )])
    }

    fn place_workshop(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        world: Place,
        good: Good,
    ) -> Result<Vec<Event>, Refusal> {
        let planet = self.own_world(player, world)?;
        if !planet.may_make(good) {
            return Err(Refusal::WrongWorld(good.label()));
        }
        if planet.free_slots() <= 0 {
            return Err(Refusal::NoSlot);
        }
        let cost = settings.value(Param::WorldsWorkshopCostAdamant, moment);
        let price = Price {
            adamant: cost,
            psikristall: 0,
        };
        if !planet.affords(price) {
            return Err(Refusal::CannotPay(price));
        }
        planet.pay_price(price);
        planet.workshops.push(good);
        Ok(vec![self.event(
            settings,
            moment,
            EventKind::WorkshopPlaced {
                player,
                world,
                good,
                cost,
            },
        )])
    }

    fn clear_workshop(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        world: Place,
        good: Good,
    ) -> Result<Vec<Event>, Refusal> {
        let planet = self.own_world(player, world)?;
        let index = planet
            .workshops
            .iter()
            .rposition(|made| *made == good)
            .ok_or(Refusal::NoWorkshop(good.label()))?;
        planet.workshops.remove(index);
        Ok(vec![self.event(
            settings,
            moment,
            EventKind::WorkshopCleared { player, world, good },
        )])
    }

    fn build(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        building: Building,
    ) -> Result<Vec<Event>, Refusal> {
        let home = &mut self.players.get_mut(&player).ok_or(Refusal::UnknownPlayer)?.home;
        if !home.has_slot(building, settings, moment) {
            return Err(Refusal::NoSlot);
        }
        let cost = home.cost(building, settings, moment);
        if home.ore < cost {
            return Err(Refusal::TooExpensive { cost, stock: home.ore });
        }
        home.ore -= cost;
        home.raise(building);
        let level = home.level(building);
        Ok(vec![self.event(
            settings,
            moment,
            EventKind::Built {
                player,
                building,
                level,
                cost,
            },
        )])
    }

    /// Claims the asteroid belt of `system` for `player`
    /// ([`Universe::claim_belt`]) when a Bergungsschiff of the realm stands
    /// there, as the event [`EventKind::BeltClaimed`].
    fn claim_belt(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        system: SystemRef,
    ) -> Result<Vec<Event>, Refusal> {
        if !self.players.contains_key(&player) {
            return Err(Refusal::UnknownPlayer);
        }
        self.universe.claim_belt(settings, moment, player, system)?;
        let kept = self
            .universe
            .worlds_of(player)
            .any(|(place, _)| place.system_ref() == system && !self.houses.is_lost(Some(player), *place));
        if !kept {
            self.universe.belt_claims.remove(&system);
            return Err(BeltError::NoWorldHere.into());
        }
        if !self.navy.salvage_in(player, system) {
            self.universe.belt_claims.remove(&system);
            return Err(Refusal::NoSalvageShip);
        }
        Ok(vec![self.event(
            settings,
            moment,
            EventKind::BeltClaimed { player, system },
        )])
    }

    pub(crate) fn event(&mut self, settings: &Settings, moment: GameMs, kind: EventKind) -> Event {
        self.seq += 1;
        Event {
            seq: self.seq,
            happened: moment,
            settings_version: settings.version(),
            kind,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_grid_line_after_a_moment_is_the_next_multiple_of_its_span() {
        let line = |moment: i64| super::next_grid_line(GameMs(moment), 10);
        assert_eq!(line(0), 10);
        assert_eq!(line(9), 10);
        assert_eq!(line(10), 20);
        assert_eq!(line(15), 20);
        assert_eq!(line(i64::MAX), i64::MAX, "the end of time does not overflow");
    }

    use polis_config::Param;

    use super::*;

    fn join(world: &mut World, settings: &Settings, name: &str) -> Result<Vec<Event>, Refusal> {
        world.apply(settings, GameMs(5), &Command::Join { name: name.to_owned() })
    }

    #[test]
    fn a_command_names_its_system() {
        let mission = Command::Mission(crate::missions::Order::Share {
            player: PlayerId(1),
            mission: "eis".to_owned(),
        });
        assert_eq!(mission.system(), Some(System::Missions));
        let guild = Command::Guild(crate::guilds::Order::Leave { player: PlayerId(1) });
        assert_eq!(guild.system(), Some(System::Guilds));
        assert_eq!(Command::Join { name: "Lea".to_owned() }.system(), None);
    }

    #[test]
    fn players_take_seats_in_order() {
        let mut world = World::default();
        let settings = Settings::defaults();
        let first = join(&mut world, &settings, " Lea ").unwrap();
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        assert_eq!(
            first,
            vec![
                Event {
                    seq: 1,
                    happened: GameMs(5),
                    settings_version: 0,
                    kind: EventKind::Joined {
                        player: PlayerId(1),
                        name: "Lea".to_owned()
                    }
                },
                Event {
                    seq: 2,
                    happened: GameMs(5),
                    settings_version: 0,
                    kind: EventKind::Founded {
                        player: PlayerId(1),
                        world: capital
                    }
                }
            ]
        );
        assert_eq!(world.universe.planets[&capital].owner, Some(PlayerId(1)));
        let second = join(&mut world, &settings, "Tom").unwrap();
        assert_eq!(second[0].seq, 3);
        assert_eq!(
            second[0].kind,
            EventKind::Joined {
                player: PlayerId(2),
                name: "Tom".to_owned()
            }
        );
        assert_eq!(
            world.players[&PlayerId(1)],
            Player {
                name: "Lea".to_owned(),
                joined: GameMs(5),
                home: HomeWorld { ore: 200, mines: 0 },
                capital: Some(capital)
            }
        );
    }

    #[test]
    fn a_name_is_needed_once() {
        let mut world = World::default();
        let settings = Settings::defaults();
        assert_eq!(join(&mut world, &settings, "  "), Err(Refusal::BadName));
        join(&mut world, &settings, "Lea").unwrap();
        assert_eq!(join(&mut world, &settings, "Lea"), Err(Refusal::BadName));
        assert_eq!(world.seq, 2);
        let mut short = Settings::defaults();
        short.change(Param::RoundNameMaxChars, 3, GameMs(0), true).unwrap();
        assert!(join(&mut world, &short, "Töm").is_ok(), "letters, not bytes");
        assert_eq!(join(&mut world, &short, "Tomm"), Err(Refusal::BadName));
    }

    #[test]
    fn the_round_has_a_limit_that_may_change_live() {
        let mut world = World::default();
        let mut settings = Settings::defaults();
        settings.change(Param::RoundMaxPlayers, 1, GameMs(0), true).unwrap();
        join(&mut world, &settings, "Lea").unwrap();
        assert_eq!(join(&mut world, &settings, "Tom"), Err(Refusal::RoundFull));
        settings.change(Param::RoundMaxPlayers, 2, GameMs(5), true).unwrap();
        let events = join(&mut world, &settings, "Tom").unwrap();
        assert_eq!(events[0].settings_version, 2);
    }

    fn build(world: &mut World, settings: &Settings, moment: i64) -> Result<Vec<Event>, Refusal> {
        world.apply(
            settings,
            GameMs(moment),
            &Command::Build {
                player: PlayerId(1),
                building: Building::Mine,
            },
        )
    }

    #[test]
    fn every_tick_yields_ore() {
        let mut world = World::default();
        let settings = Settings::defaults();
        join(&mut world, &settings, "Lea").unwrap();
        assert_eq!(world.settled, GameMs(0), "the ticks keep the grid of the round");
        world.advance(&settings, GameMs(999));
        assert_eq!(world.players[&PlayerId(1)].home.ore, 200);
        world.advance(&settings, GameMs(1000));
        assert_eq!(world.players[&PlayerId(1)].home.ore, 202);
        assert_eq!(world.settled, GameMs(1000));
        let later = world.as_of(&settings, GameMs(10_500));
        assert_eq!(later.players[&PlayerId(1)].home.ore, 220);
        assert_eq!(world.players[&PlayerId(1)].home.ore, 202, "at() changes nothing");
    }

    #[test]
    fn a_change_of_the_numbers_applies_from_its_tick_on() {
        let mut world = World::default();
        let mut settings = Settings::defaults();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        settings
            .change(Param::EconomyBaseOutput, 10, GameMs(2500), true)
            .unwrap();
        settings.change(Param::ClockTickMs, 500, GameMs(2500), true).unwrap();
        world.advance(&settings, GameMs(4000));
        // ticks 0-1000-2000-3000 at 2 ore, then 3000-3500-4000 at 10 ore
        assert_eq!(world.players[&PlayerId(1)].home.ore, 200 + 3 * 2 + 2 * 10);
        assert_eq!(world.settled, GameMs(4000));
    }

    #[test]
    fn a_mine_costs_ore_and_yields_more() {
        let mut world = World::default();
        let mut settings = Settings::defaults();
        join(&mut world, &settings, "Lea").unwrap();
        let events = build(&mut world, &settings, 5).unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Built {
                player: PlayerId(1),
                building: Building::Mine,
                level: 1,
                cost: 100
            }
        );
        assert_eq!(events[0].seq, 3);
        assert_eq!(world.players[&PlayerId(1)].home, HomeWorld { ore: 100, mines: 1 });
        assert_eq!(
            build(&mut world, &settings, 5),
            Err(Refusal::TooExpensive { cost: 150, stock: 100 })
        );
        world.advance(&settings, GameMs(10_000));
        assert_eq!(world.players[&PlayerId(1)].home.ore, 150);
        assert!(build(&mut world, &settings, 10_005).is_ok());
        assert_eq!(world.players[&PlayerId(1)].home, HomeWorld { ore: 0, mines: 2 });
        settings
            .change(Param::EconomyMineSlots, 2, GameMs(10_005), true)
            .unwrap();
        assert_eq!(build(&mut world, &settings, 10_005), Err(Refusal::NoSlot));
        let stranger = Command::Build {
            player: PlayerId(9),
            building: Building::Mine,
        };
        assert_eq!(
            world.apply(&settings, GameMs(10_005), &stranger),
            Err(Refusal::UnknownPlayer)
        );
    }

    #[test]
    fn the_close_records_every_standing_and_the_world_goes_on() {
        let mut world = World::default();
        let settings = Settings::defaults();
        join(&mut world, &settings, "Lea").unwrap();
        join(&mut world, &settings, "Tom").unwrap();
        build(&mut world, &settings, 5).unwrap();
        let events = world.close(&settings, GameMs(2000));
        let kinds: Vec<EventKind> = events.iter().map(|event| event.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![
                EventKind::Standing {
                    player: PlayerId(1),
                    stock: 100 + 2 * 5,
                    mines: 1
                },
                EventKind::Standing {
                    player: PlayerId(2),
                    stock: 200 + 2 * 2,
                    mines: 0
                },
                EventKind::Closed { participants: 2 },
            ]
        );
        assert_eq!(
            events.iter().map(|event| event.seq).collect::<Vec<_>>(),
            vec![6, 7, 8],
            "join founds a realm: two events each"
        );
        assert!(events.iter().all(|event| event.happened == GameMs(2000)));
        let tom = Command::Build {
            player: PlayerId(2),
            building: Building::Mine,
        };
        assert!(world.apply(&settings, GameMs(2000), &tom).is_ok(), "the game goes on");
        assert_eq!(
            World::default().close(&settings, GameMs(0))[0].kind,
            EventKind::Closed { participants: 0 }
        );
    }

    #[test]
    fn the_refusals_speak_german() {
        assert_eq!(
            Refusal::TooExpensive { cost: 150, stock: 100 }.to_string(),
            "Zu wenig Erz: 150 nötig, 100 da"
        );
    }

    #[test]
    fn a_system_that_is_not_built_refuses() {
        let mut world = World::default();
        let act = Act {
            system: System::Trade,
            verb: "open-route".to_owned(),
        };
        assert_eq!(
            world.apply(&Settings::defaults(), GameMs(0), &Command::Act(act)),
            Err(Refusal::NotBuilt(System::Trade))
        );
        assert_eq!(
            world.score(&Settings::defaults(), GameMs(0), PlayerId(1)),
            None,
            "no such player"
        );
    }

    #[test]
    fn a_realm_scores_what_it_builds() {
        let mut settings = Settings::defaults();
        settings
            .change(Param::WorldsStartExtractorLevel, 0, GameMs(0), false)
            .unwrap();
        settings
            .change(Param::WorldsStartCathedralLevel, 0, GameMs(0), false)
            .unwrap();
        let mut world = World::default();
        join(&mut world, &settings, "Lea").unwrap();
        assert_eq!(
            world.score(&settings, GameMs(5), PlayerId(1)),
            Some(0),
            "nothing built yet"
        );
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let raise = Command::Raise {
            player: PlayerId(1),
            world: capital,
            facility: Facility::AdamantDrill,
        };
        world.apply(&settings, GameMs(5), &raise).unwrap();
        assert!(
            world.score(&settings, GameMs(5), PlayerId(1)) > Some(0),
            "a mine level scores"
        );
    }

    fn realm() -> (World, Settings, Place) {
        let mut world = World::default();
        let settings = Settings::defaults();
        join(&mut world, &settings, "Lea").unwrap();
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        (world, settings, capital)
    }

    #[test]
    fn a_facility_goes_up_for_its_price() {
        let (mut world, settings, capital) = realm();
        let raise = Command::Raise {
            player: PlayerId(1),
            world: capital,
            facility: Facility::SunCathedral,
        };
        let events = world.apply(&settings, GameMs(5), &raise).unwrap();
        let price = Price {
            adamant: 1322,
            psikristall: 661,
        };
        assert_eq!(
            events[0].kind,
            EventKind::Raised {
                player: PlayerId(1),
                world: capital,
                facility: Facility::SunCathedral,
                level: 3,
                price
            }
        );
        let planet = &world.universe.planets[&capital];
        assert_eq!(planet.level(Facility::SunCathedral), 3);
        assert_eq!(planet.stock_of(Good::Adamant), 20_000 - 1322);
        assert_eq!(planet.stock_of(Good::Psikristall), 10_000 - 661);
        let mut poor = settings.clone();
        poor.change(Param::WorldsFacilityCostAdamant, 50_000_000, GameMs(5), true)
            .unwrap();
        assert!(matches!(
            world.apply(&poor, GameMs(5), &raise),
            Err(Refusal::CannotPay(_))
        ));
    }

    #[test]
    fn only_the_owner_builds_on_a_world() {
        let (mut world, settings, capital) = realm();
        let foreign = *world
            .universe
            .planets
            .iter()
            .find(|(_, planet)| planet.owner.is_none())
            .unwrap()
            .0;
        let raise = |player, place| Command::Raise {
            player,
            world: place,
            facility: Facility::Vault,
        };
        assert_eq!(
            world.apply(&settings, GameMs(5), &raise(PlayerId(1), foreign)),
            Err(Refusal::NotYours)
        );
        assert_eq!(
            world.apply(&settings, GameMs(5), &raise(PlayerId(7), capital)),
            Err(Refusal::UnknownPlayer)
        );
        let nowhere = Place {
            galaxy: 99,
            system: 1,
            position: 1,
        };
        assert_eq!(
            world.apply(&settings, GameMs(5), &raise(PlayerId(1), nowhere)),
            Err(Refusal::UnknownWorld)
        );
    }

    /// Enough Adamant for any number of workshops in a test.
    const PLENTY: i64 = 1_000_000_000;

    // Part 2 of „Einstieg und Tutorial“ (okf/features/v3-first-hours.md,
    // E/v3-first-hours/7): the first world is easy, the second has the
    // hurdles as they are drawn everywhere. Written red.

    #[test]
    fn a_new_realm_gets_an_easy_first_world() {
        let mut world = World::default();
        let settings = Settings::defaults();
        let names = ["Lea", "Tom", "Ida", "Max", "Ole", "Pia", "Jan", "Eva"];
        for name in names {
            join(&mut world, &settings, name).unwrap();
        }
        let slots = settings.value(Param::WorldsCapitalSlots, GameMs(5));
        for seat in 1..=u32::try_from(names.len()).unwrap() {
            let player = PlayerId(seat);
            let capital = world.players[&player].capital.unwrap();
            let planet = &world.universe.planets[&capital];
            assert!(planet.first_world, "the capital of {seat} is its first world");
            assert_eq!(planet.slots, slots, "the small buildable part: worlds.capital_slots");
            world
                .universe
                .planets
                .get_mut(&capital)
                .unwrap()
                .stock
                .insert(Good::Adamant, PLENTY);
            for good in Good::ALL.iter().copied().filter(|good| !good.is_raw()) {
                let place = Command::PlaceWorkshop {
                    player,
                    world: capital,
                    good,
                };
                assert!(
                    world.apply(&settings, GameMs(5), &place).is_ok(),
                    "{good:?} on the first world of {seat} (kind {:?})",
                    world.universe.planets[&capital].kind
                );
                let clear = Command::ClearWorkshop {
                    player,
                    world: capital,
                    good,
                };
                world.apply(&settings, GameMs(5), &clear).unwrap();
            }
        }
    }

    #[test]
    fn the_second_world_keeps_the_hurdles_it_was_drawn_with() {
        let (mut world, settings, capital) = realm();
        let (second, drawn) = world
            .universe
            .planets
            .iter()
            .find(|(place, planet)| **place != capital && planet.owner.is_none())
            .map(|(place, planet)| (*place, planet.clone()))
            .unwrap();
        assert!(world.universe.grant(second, Some(PlayerId(1))));
        let planet = &world.universe.planets[&second];
        assert!(!planet.first_world, "only the first world is easy");
        assert_eq!(planet.slots, drawn.slots, "the slots as they were drawn");
        assert_eq!(planet.kind, drawn.kind);
        let low = settings.value(Param::WorldsSlotsMin, GameMs(5));
        let high = settings.value(Param::WorldsSlotsMax, GameMs(5));
        assert!((low..=high).contains(&planet.slots));
        world
            .universe
            .planets
            .get_mut(&second)
            .unwrap()
            .stock
            .insert(Good::Adamant, PLENTY);
        let barred = Good::ALL
            .iter()
            .copied()
            .find(|good| !good.is_raw() && !good.can_be_made_on(drawn.kind))
            .unwrap();
        let place = Command::PlaceWorkshop {
            player: PlayerId(1),
            world: second,
            good: barred,
        };
        assert_eq!(
            world.apply(&settings, GameMs(5), &place),
            Err(Refusal::WrongWorld(barred.label())),
            "the kind of the second world is a hurdle"
        );
    }

    #[test]
    fn a_workshop_takes_a_slot_and_gives_it_back() {
        let (mut world, settings, capital) = realm();
        world.universe.planets.get_mut(&capital).unwrap().kind = crate::universe::PlanetKind::Normal;
        let place = |good| Command::PlaceWorkshop {
            player: PlayerId(1),
            world: capital,
            good,
        };
        let events = world.apply(&settings, GameMs(5), &place(Good::Steel)).unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::WorkshopPlaced {
                player: PlayerId(1),
                world: capital,
                good: Good::Steel,
                cost: 2000
            }
        );
        assert_eq!(world.universe.planets[&capital].stock_of(Good::Adamant), 18_000);
        // the first world has no hurdle of its kind; a later world has
        world.universe.planets.get_mut(&capital).unwrap().first_world = false;
        assert_eq!(
            world.apply(&settings, GameMs(5), &place(Good::Wine)),
            Err(Refusal::WrongWorld("Sternenwein"))
        );
        assert_eq!(
            world.apply(&settings, GameMs(5), &place(Good::Adamant)),
            Err(Refusal::WrongWorld("Adamant"))
        );
        for _ in 0..4 {
            world.apply(&settings, GameMs(5), &place(Good::Tools)).unwrap();
        }
        assert_eq!(world.universe.planets[&capital].free_slots(), 0);
        assert_eq!(
            world.apply(&settings, GameMs(5), &place(Good::Tools)),
            Err(Refusal::NoSlot)
        );
        let clear = |good| Command::ClearWorkshop {
            player: PlayerId(1),
            world: capital,
            good,
        };
        let cleared = world.apply(&settings, GameMs(5), &clear(Good::Steel)).unwrap();
        assert_eq!(
            cleared[0].kind,
            EventKind::WorkshopCleared {
                player: PlayerId(1),
                world: capital,
                good: Good::Steel
            }
        );
        assert_eq!(world.universe.planets[&capital].workshops, vec![Good::Tools; 4]);
        assert_eq!(
            world.apply(&settings, GameMs(5), &clear(Good::Lenses)),
            Err(Refusal::NoWorkshop("Linsen"))
        );
        let mut poor = settings.clone();
        poor.change(Param::WorldsWorkshopCostAdamant, 50_000_000, GameMs(5), true)
            .unwrap();
        assert_eq!(
            world.apply(&poor, GameMs(5), &place(Good::Tools)),
            Err(Refusal::CannotPay(Price {
                adamant: 50_000_000,
                psikristall: 0
            }))
        );
    }

    #[test]
    fn owned_worlds_mine_with_the_clock() {
        let (mut world, settings, capital) = realm();
        // The yield here is counted in whole levels: no star plus or minus.
        world.universe.planets.get_mut(&capital).unwrap().star_mine_permille = 1000;
        let start = world.universe.planets[&capital].stock_of(Good::Adamant);
        let free = *world
            .universe
            .planets
            .iter()
            .find(|(_, planet)| planet.owner.is_none())
            .unwrap()
            .0;
        world
            .universe
            .planets
            .get_mut(&free)
            .unwrap()
            .facilities
            .insert(Facility::AdamantDrill, 3);
        world.advance(&settings, GameMs(10_000));
        assert_eq!(world.universe.planets[&capital].stock_of(Good::Adamant), start + 10 * 3);
        assert_eq!(
            world.universe.planets[&free].stock_of(Good::Adamant),
            0,
            "nobody's world rests"
        );
    }

    #[test]
    fn a_full_universe_takes_no_one() {
        let mut settings = Settings::defaults();
        settings.change(Param::UniverseGalaxies, 1, GameMs(0), false).unwrap();
        settings
            .change(Param::UniverseSystemsPerGalaxy, 1, GameMs(0), false)
            .unwrap();
        settings
            .change(Param::UniversePlanetChance, 1000, GameMs(0), false)
            .unwrap();
        settings
            .change(Param::UniversePlanetsPerSystem, 1, GameMs(0), false)
            .unwrap();
        let mut world = World::default();
        join(&mut world, &settings, "Lea").unwrap();
        assert_eq!(join(&mut world, &settings, "Tom"), Err(Refusal::NoFreeWorld));
        assert_eq!(world.players.len(), 1);
    }

    #[test]
    fn the_new_refusals_speak_german() {
        assert_eq!(
            Refusal::CannotPay(Price {
                adamant: 3,
                psikristall: 4
            })
            .to_string(),
            "Zu teuer: 3 Adamant und 4 Psikristall nötig"
        );
        assert_eq!(
            Refusal::WrongWorld("Wein").to_string(),
            "Wein lässt sich auf dieser Welt nicht herstellen"
        );
        assert_eq!(
            Refusal::NoWorkshop("Linsen").to_string(),
            "Hier steht keine Werkstatt für Linsen"
        );
    }

    #[test]
    fn the_world_with_its_universe_is_stored_as_json() {
        let (world, _, capital) = realm();
        let text = serde_json::to_string(&world).unwrap();
        assert!(text.contains(&format!("\"{capital}\"")), "places are keys as text");
        let back: World = serde_json::from_str(&text).unwrap();
        assert_eq!(back, world);
        assert!(text.len() < 400_000, "{} bytes", text.len());
        assert!(serde_json::from_str::<Place>("\"1:2\"").is_err());
        assert!(serde_json::from_str::<crate::universe::SystemRef>("\"1:2:3\"").is_err());
    }

    #[test]
    fn a_ground_order_names_its_system() {
        let ground = Command::Ground(crate::ground::GroundOrder::SetTactic {
            player: PlayerId(1),
            army: crate::ground::ArmyId(1),
            tactic: crate::ground::Tactic::Hold,
        });
        assert_eq!(ground.system(), Some(System::GroundWar));
        let act = Command::Act(Act {
            system: System::Pirates,
            verb: "kapern".to_owned(),
        });
        assert_eq!(act.system(), Some(System::Pirates));
        assert_eq!(Command::Join { name: "Lea".to_owned() }.system(), None);
    }
}
