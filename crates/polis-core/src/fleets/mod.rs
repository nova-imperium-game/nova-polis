//! Fleets, battles and ship building (build plan B2,
//! okf/features/fleets-battle.md): designs and shipyards, fleets with a
//! stance, a target priority and a commander, the defence ring of a world,
//! flights and battles in rounds.
//!
//! Like the production of the worlds, what follows from time is no event:
//! ships leave the yard, rings grow, fleets arrive and battles fight their
//! rounds when the world is advanced ([`crate::World::advance`]). The
//! commands of the players are events.

pub mod battle;
pub mod captains;
pub mod design;
pub mod marks;
pub mod marque;
pub mod mother;
pub mod orders;
pub mod union;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use polis_config::{GameMs, Param, Settings};

use crate::universe::{Good, PER_MILLE, Place, Price, SystemRef, Universe};
use crate::world::PlayerId;
use battle::{Class, Focus, Group};
use captains::{Captain, CaptainCommand, CaptainEvent};
use design::{Design, Hull, Part, Rules, Stats};
use marque::{Marque, MarqueCommand, MarqueEvent};
use mother::{Mother, MotherCommand, MotherEvent};
use orders::Sheet;
use union::{Union, UnionCommand, UnionEvent};

/// A model of ship: the standard design of a hull or a developed design.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(into = "String", try_from = "String")]
pub enum Model {
    /// The standard design of a hull, free for everyone.
    Standard(Hull),
    /// A design of a realm.
    Custom(u32),
}

impl fmt::Display for Model {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Model::Standard(hull) => write!(formatter, "{}", hull.code()),
            Model::Custom(id) => write!(formatter, "d{id}"),
        }
    }
}

impl From<Model> for String {
    fn from(model: Model) -> Self {
        model.to_string()
    }
}

impl TryFrom<String> for Model {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Model::parse(&text).ok_or_else(|| format!("Kein Schiffsmodell: {text}"))
    }
}

impl Model {
    /// The model of a code: `aj` or `d7`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        if let Some(hull) = Hull::from_code(text) {
            return Some(Model::Standard(hull));
        }
        text.strip_prefix('d')?.parse().ok().map(Model::Custom)
    }
}

/// What a fleet does where it stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stance {
    /// Stays and defends.
    #[default]
    Hold,
    /// Guards routes and freighters; defends too.
    Escort,
    /// Raids routes and avoids battle; does not defend.
    Raid,
    /// Supports landing troops and binds the defence.
    Siege,
}

impl Stance {
    /// Every stance.
    pub const ALL: &[Stance] = &[Stance::Hold, Stance::Escort, Stance::Raid, Stance::Siege];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Stance::Hold => "Halten",
            Stance::Escort => "Geleit",
            Stance::Raid => "Raubzug",
            Stance::Siege => "Belagern",
        }
    }

    /// What it means.
    #[must_use]
    pub fn meaning(self) -> &'static str {
        match self {
            Stance::Hold => "bleibt am Ort und verteidigt",
            Stance::Escort => "schützt Routen und Frachter und verteidigt",
            Stance::Raid => "plündert Routen, meidet die Schlacht und verteidigt nicht",
            Stance::Siege => "stützt Landeinheiten und bindet die Verteidigung",
        }
    }

    /// The code used in actions.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Stance::Hold => "halten",
            Stance::Escort => "geleit",
            Stance::Raid => "raub",
            Stance::Siege => "belag",
        }
    }

    /// The stance of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Stance::ALL.iter().copied().find(|stance| stance.code() == code)
    }

    /// Whether a fleet with this stance defends the world it stands at.
    #[must_use]
    pub fn defends(self) -> bool {
        matches!(self, Stance::Hold | Stance::Escort)
    }
}

/// When a commander sounds the retreat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Doctrine {
    /// Retreat early.
    Cautious,
    /// Retreat at half.
    #[default]
    Balanced,
    /// Retreat only on order.
    Bold,
}

impl Doctrine {
    /// The German name of the trait.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Doctrine::Cautious => "vorsichtig",
            Doctrine::Balanced => "ausgewogen",
            Doctrine::Bold => "kühn",
        }
    }

    /// The losses (‰ of the ships at the start) at which the fleet retreats.
    #[must_use]
    pub fn retreat(self, rules: Rules<'_>) -> Option<i64> {
        match self {
            Doctrine::Cautious => Some(rules.value(Param::FleetsRetreatCautious)),
            Doctrine::Balanced => Some(rules.value(Param::FleetsRetreatBalanced)),
            Doctrine::Bold => None,
        }
    }
}

/// A fact in the ledger of a commander, for or against the ruler.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Fact {
    /// What happened.
    pub text: String,
    /// How much it weighs (negative: against the ruler).
    pub weight: i64,
}

/// The commander of a fleet: a person of the court
/// (okf/features/v3-fleets-commanders.md).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Commander {
    /// The name.
    pub name: String,
    /// The trait that sets the retreat.
    pub doctrine: Doctrine,
    /// The character, such as „loyal“ or „ehrgeizig“.
    pub character: String,
    /// The level.
    pub level: i64,
    /// The renown from battles.
    pub renown: i64,
    /// The ledger of the loyalty.
    #[serde(default)]
    pub facts: Vec<Fact>,
}

impl Commander {
    /// The loyalty from 0 to the top: the base plus the weighted facts.
    #[must_use]
    pub fn loyalty(&self, rules: Rules<'_>) -> i64 {
        let weight = rules.value(Param::FleetsLoyaltyWeight);
        let total: i64 = self.facts.iter().map(|fact| fact.weight.saturating_mul(weight)).sum();
        rules
            .value(Param::FleetsLoyaltyBase)
            .saturating_add(total)
            .clamp(0, rules.value(Param::FleetsLoyaltyMax))
    }
}

/// Why a fleet flies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mission {
    /// Attack the world at the target („Sturmangriff“).
    Assault,
    /// Move to an own world and stay.
    Station,
    /// Fly home with the loot.
    Return,
}

/// A flight.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Flight {
    /// Where to.
    pub target: Place,
    /// Why.
    pub mission: Mission,
    /// When it left.
    pub depart: GameMs,
    /// When it arrives.
    pub arrive: GameMs,
    /// The loot it carries home.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub loot: BTreeMap<Good, i64>,
}

/// What a fleet is doing.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Task {
    /// Stands at its place.
    #[default]
    Idle,
    /// Flies.
    Flight(Flight),
    /// Fights in the battle with this id.
    Battle(u32),
    /// Is carried by the mother ship with this id.
    Carried(u32),
}

/// A fleet: all ships of a realm under one name at one place.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Fleet {
    /// Whose it is.
    pub owner: PlayerId,
    /// The name.
    pub name: String,
    /// The world it belongs to.
    pub home: Place,
    /// Where it stands, or where it left.
    pub place: Place,
    /// The ships by model.
    pub ships: BTreeMap<Model, i64>,
    /// What it does where it stands.
    #[serde(default)]
    pub stance: Stance,
    /// What it fires at first.
    #[serde(default)]
    pub focus: Focus,
    /// Its commander, if it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commander: Option<Commander>,
    /// What it does.
    #[serde(default)]
    pub task: Task,
}

impl Fleet {
    /// The number of ships.
    #[must_use]
    pub fn size(&self) -> i64 {
        self.ships.values().sum()
    }

    /// The doctrine: its commander's, else the default of the Marschall.
    #[must_use]
    pub fn doctrine(&self) -> Doctrine {
        self.commander
            .as_ref()
            .map_or_else(Doctrine::default, |commander| commander.doctrine)
    }
}

/// An order of a shipyard: `count` ships of a model, one after the other.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Order {
    /// Whose it is.
    pub owner: PlayerId,
    /// The world of the shipyard.
    pub world: Place,
    /// What is built.
    pub model: Model,
    /// How many.
    pub count: i64,
    /// How many have left the yard.
    pub delivered: i64,
    /// When the first ship was begun.
    pub start: GameMs,
    /// The time per ship.
    pub each_ms: i64,
}

impl Order {
    /// The ships done by `moment`.
    #[must_use]
    pub fn done_by(&self, moment: GameMs) -> i64 {
        ((moment.0 - self.start.0) / self.each_ms.max(1)).clamp(0, self.count)
    }

    /// When the last ship is done.
    #[must_use]
    pub fn finish(&self) -> GameMs {
        GameMs(self.start.0.saturating_add(self.count.saturating_mul(self.each_ms)))
    }
}

/// The defence ring of a world: lances in levels (ideas section 24).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ring {
    /// The level built.
    pub level: i64,
    /// The lances lost in battle since the last level.
    #[serde(default)]
    pub lost: i64,
    /// When the next level is done, if one is building.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raising: Option<GameMs>,
}

impl Ring {
    /// The lances standing.
    #[must_use]
    pub fn lances(&self, rules: Rules<'_>) -> i64 {
        (self.level.saturating_mul(rules.value(Param::FleetsRingLances)) - self.lost).max(0)
    }
}

/// A battle at a world, fought in rounds.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Battle {
    /// Where.
    pub place: Place,
    /// Who attacks.
    pub attacker: PlayerId,
    /// Who holds the world, if anyone.
    pub defender: Option<PlayerId>,
    /// When it began.
    pub begun: GameMs,
    /// The rounds fought.
    pub round: i64,
    /// When the next round is fought.
    pub next: GameMs,
    /// The ships of every fleet at its start, for the retreat.
    pub start: BTreeMap<u32, i64>,
    /// The lances at the start.
    pub lances: i64,
    /// Damage that did not yet destroy a target, by group.
    #[serde(default)]
    pub wear: BTreeMap<String, i64>,
    /// The ships each side lost so far.
    #[serde(default)]
    pub lost: Losses,
    /// The orders of the players, each from its round on.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub orders: BTreeMap<PlayerId, Sheet>,
    /// The players who attack with the attacker (a joint attack).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub allies: BTreeSet<PlayerId>,
}

impl Battle {
    /// Whether `player` fights on the attacking side.
    #[must_use]
    pub fn attacks(&self, player: PlayerId) -> bool {
        player == self.attacker || self.allies.contains(&player)
    }

    /// The round the next exchange of fire is: the first that a new order
    /// holds for.
    #[must_use]
    pub fn coming(&self) -> i64 {
        self.round.saturating_add(1)
    }

    /// The orders of `player` that hold for the coming round.
    #[must_use]
    pub fn sheet(&self, player: PlayerId) -> Option<&Sheet> {
        self.orders.get(&player).filter(|sheet| sheet.from <= self.coming())
    }
}

/// The ships each side of a battle lost.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Losses {
    /// Ships of the attackers.
    pub attacker: i64,
    /// Ships of the defenders and the ring.
    pub defender: i64,
}

/// How a battle ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    /// The defence was broken.
    AttackerWon,
    /// The attackers were destroyed or retreated.
    DefenderHeld,
    /// The rounds ran out.
    Undecided,
}

/// A report of a finished battle, for both sides.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Report {
    /// Where.
    pub place: Place,
    /// When it ended.
    pub ended: GameMs,
    /// Who attacked.
    pub attacker: PlayerId,
    /// Who defended.
    pub defender: Option<PlayerId>,
    /// Rounds fought.
    pub rounds: i64,
    /// How it ended.
    pub outcome: Outcome,
    /// Ships lost by attacker and defender.
    pub lost: Losses,
    /// Lances of the ring lost.
    pub lances_lost: i64,
    /// What the attacker took.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub loot: BTreeMap<Good, i64>,
}

/// What a realm last saw of a foreign world.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sighting {
    /// When.
    pub seen: GameMs,
    /// The lances of its ring.
    pub lances: i64,
    /// The defending ships by hull.
    pub ships: BTreeMap<Hull, i64>,
    /// Their damage per round.
    pub attack: i64,
}

/// The fleets of a round and everything that belongs to them.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Navy {
    /// The last id handed out (designs, fleets, battles share it).
    pub last_id: u32,
    /// The designs of the realms.
    #[serde(default)]
    pub designs: BTreeMap<u32, Design>,
    /// The fleets.
    #[serde(default)]
    pub fleets: BTreeMap<u32, Fleet>,
    /// The orders of the shipyards, in the order given.
    #[serde(default)]
    pub orders: Vec<Order>,
    /// The defence rings by world.
    #[serde(default)]
    pub rings: BTreeMap<Place, Ring>,
    /// The battles being fought.
    #[serde(default)]
    pub battles: BTreeMap<u32, Battle>,
    /// The reports of each realm, the newest last.
    #[serde(default)]
    pub reports: BTreeMap<PlayerId, Vec<Report>>,
    /// What each realm last saw of foreign worlds.
    #[serde(default)]
    pub sightings: BTreeMap<PlayerId, BTreeMap<Place, Sighting>>,
    /// The joint attacks, gathering or on their way.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub unions: BTreeMap<u32, Union>,
    /// The mother ships.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub mothers: BTreeMap<u32, Mother>,
    /// The letters of marque.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub marques: BTreeMap<u32, Marque>,
    /// The free captains someone hired once, by their index in the pool.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub captains: BTreeMap<u32, Captain>,
}

/// A command of the fleets.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FleetCommand {
    /// Start a new design from the standard of a hull.
    Draft {
        /// Who.
        player: PlayerId,
        /// The hull.
        hull: Hull,
        /// The name.
        name: String,
    },
    /// Change the count of a part of a draft.
    Refit {
        /// Who.
        player: PlayerId,
        /// The design.
        design: u32,
        /// The part.
        part: Part,
        /// Added (or taken away when negative).
        delta: i64,
    },
    /// Pay for the development of a draft.
    Develop {
        /// Who.
        player: PlayerId,
        /// The design.
        design: u32,
    },
    /// Order ships at the shipyard of an own world.
    OrderShips {
        /// Who.
        player: PlayerId,
        /// The world.
        world: Place,
        /// The model.
        model: Model,
        /// How many.
        count: i64,
    },
    /// Set the stance of a fleet.
    SetStance {
        /// Who.
        player: PlayerId,
        /// The fleet.
        fleet: u32,
        /// The stance.
        stance: Stance,
    },
    /// Set the target priority of a fleet.
    SetFocus {
        /// Who.
        player: PlayerId,
        /// The fleet.
        fleet: u32,
        /// The priority.
        focus: Focus,
    },
    /// Send a fleet.
    Launch {
        /// Who.
        player: PlayerId,
        /// The fleet.
        fleet: u32,
        /// Where to.
        target: Place,
        /// Why.
        mission: Mission,
    },
    /// Turn a flight back.
    Recall {
        /// Who.
        player: PlayerId,
        /// The fleet.
        fleet: u32,
    },
    /// Raise the defence ring of an own world by one level.
    RaiseRing {
        /// Who.
        player: PlayerId,
        /// The world.
        world: Place,
    },
    /// Give the orders of a battle the player fights in, from the coming
    /// round on.
    OrderBattle {
        /// Who.
        player: PlayerId,
        /// The battle.
        battle: u32,
        /// The orders; `from` is set by the rules.
        sheet: Sheet,
    },
    /// A command of a joint attack.
    Union(UnionCommand),
    /// A command of the mother ships.
    Mother(MotherCommand),
    /// A command of the letters of marque.
    Marque(MarqueCommand),
    /// A command about free captains.
    Captain(CaptainCommand),
}

impl FleetCommand {
    /// The player who gives the command.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            FleetCommand::Draft { player, .. }
            | FleetCommand::Refit { player, .. }
            | FleetCommand::Develop { player, .. }
            | FleetCommand::OrderShips { player, .. }
            | FleetCommand::SetStance { player, .. }
            | FleetCommand::SetFocus { player, .. }
            | FleetCommand::Launch { player, .. }
            | FleetCommand::Recall { player, .. }
            | FleetCommand::RaiseRing { player, .. }
            | FleetCommand::OrderBattle { player, .. } => *player,
            FleetCommand::Union(command) => command.player(),
            FleetCommand::Mother(command) => command.player(),
            FleetCommand::Marque(command) => command.player(),
            FleetCommand::Captain(command) => command.player(),
        }
    }
}

/// What a command of the fleets did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FleetEvent {
    /// A draft was begun.
    Drafted {
        /// Who.
        player: PlayerId,
        /// Its id.
        design: u32,
        /// The hull.
        hull: Hull,
        /// The name.
        name: String,
    },
    /// A part of a draft changed.
    Refitted {
        /// Who.
        player: PlayerId,
        /// The design.
        design: u32,
        /// The part.
        part: Part,
        /// Its count now.
        count: i64,
    },
    /// The development of a design was paid.
    Developing {
        /// Who.
        player: PlayerId,
        /// The design.
        design: u32,
        /// What it cost.
        price: Price,
        /// When it is done.
        ready: GameMs,
    },
    /// Ships were ordered.
    ShipsOrdered {
        /// Who.
        player: PlayerId,
        /// Where.
        world: Place,
        /// What.
        model: Model,
        /// How many.
        count: i64,
        /// What it cost.
        price: Price,
        /// When the last one is done.
        done: GameMs,
    },
    /// The stance of a fleet changed.
    StanceSet {
        /// Who.
        player: PlayerId,
        /// The fleet.
        fleet: u32,
        /// The stance.
        stance: Stance,
    },
    /// The priority of a fleet changed.
    FocusSet {
        /// Who.
        player: PlayerId,
        /// The fleet.
        fleet: u32,
        /// The priority.
        focus: Focus,
    },
    /// A fleet left.
    Launched {
        /// Who.
        player: PlayerId,
        /// The fleet.
        fleet: u32,
        /// Where to.
        target: Place,
        /// Why.
        mission: Mission,
        /// When it arrives.
        arrive: GameMs,
        /// The Promethium it burnt.
        fuel: i64,
    },
    /// A flight turned back.
    Recalled {
        /// Who.
        player: PlayerId,
        /// The fleet.
        fleet: u32,
        /// When it is home.
        arrive: GameMs,
    },
    /// A level of a ring was begun.
    RingRaising {
        /// Who.
        player: PlayerId,
        /// Where.
        world: Place,
        /// The level it reaches.
        level: i64,
        /// What it cost.
        price: Price,
        /// When it is done.
        ready: GameMs,
    },
    /// Orders for a battle were given.
    BattleOrdered {
        /// Who.
        player: PlayerId,
        /// The battle.
        battle: u32,
        /// The orders, with the round they hold from.
        sheet: Sheet,
    },
    /// A joint attack changed.
    Union(UnionEvent),
    /// A mother ship changed.
    Mother(MotherEvent),
    /// A letter of marque changed.
    Marque(MarqueEvent),
    /// A contract with a free captain changed.
    Captain(CaptainEvent),
}

impl FleetEvent {
    /// The player of the event.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            FleetEvent::Drafted { player, .. }
            | FleetEvent::Refitted { player, .. }
            | FleetEvent::Developing { player, .. }
            | FleetEvent::ShipsOrdered { player, .. }
            | FleetEvent::StanceSet { player, .. }
            | FleetEvent::FocusSet { player, .. }
            | FleetEvent::Launched { player, .. }
            | FleetEvent::Recalled { player, .. }
            | FleetEvent::RingRaising { player, .. }
            | FleetEvent::BattleOrdered { player, .. } => *player,
            FleetEvent::Union(done) => done.player(),
            FleetEvent::Mother(done) => done.player(),
            FleetEvent::Marque(done) => done.player(),
            FleetEvent::Captain(done) => done.player(),
        }
    }
}

/// Why the fleets refused a command.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum FleetRefusal {
    /// The design does not exist or is not the player's.
    #[error("Diesen Entwurf gibt es nicht")]
    UnknownDesign,
    /// The battle does not exist or the player has no fleet in it.
    #[error("In dieser Schlacht kämpft keine Flotte von dir")]
    NotInBattle,
    /// The design is developed or developing and cannot change.
    #[error("Ein entwickelter Entwurf ändert sich nicht mehr")]
    DesignFixed,
    /// The design is not developed yet.
    #[error("Dieser Entwurf ist noch nicht entwickelt")]
    NotDeveloped,
    /// A design without a change needs no development.
    #[error("Der Entwurf gleicht dem Standard: er kostet nichts")]
    Unchanged,
    /// A design without an engine does not leave the yard.
    #[error("Ohne Triebwerk verlässt dieses Schiff die Werft nicht")]
    NoDrive,
    /// A name is empty or too long.
    #[error("Dieser Name ist leer oder zu lang")]
    BadName,
    /// A count is outside its limits.
    #[error("Diese Zahl geht nicht")]
    BadCount,
    /// The fleet does not exist or is not the player's.
    #[error("Diese Flotte gibt es nicht")]
    UnknownFleet,
    /// The fleet is not at its place.
    #[error("Die Flotte ist unterwegs oder im Kampf")]
    Busy,
    /// The fleet flies no flight that can be turned.
    #[error("Die Flotte fliegt keinen Angriff")]
    NotFlying,
    /// The target cannot be the target of this mission.
    #[error("Dieses Ziel geht für diesen Auftrag nicht")]
    BadTarget,
    /// The ring is at its top or a level is being built.
    #[error("Der Verteidigungsring wächst schon oder ist voll ausgebaut")]
    RingBusy,
    /// The stock does not pay the price.
    #[error("Zu teuer: {} Adamant und {} Psikristall nötig", .0.adamant, .0.psikristall)]
    CannotPay(Price),
    /// The Promethium does not reach.
    #[error("Zu wenig Promethium: {0} nötig")]
    NoFuel(i64),
    /// The joint attack does not exist or the player is not part of it.
    #[error("Diesen Verband gibt es nicht")]
    UnknownUnion,
    /// The joint attack is on its way.
    #[error("Der Verband ist schon unterwegs")]
    UnionStarted,
    /// The joint attack has no room for another player or fleet.
    #[error("Der Verband ist voll")]
    UnionFull,
    /// Only the leader starts a joint attack.
    #[error("Nur die Leitung startet den Verband")]
    NotLeader,
    /// Not every player of the joint attack is ready.
    #[error("Erst wenn alle Teilnehmer bereit sind")]
    NotReady,
    /// The place is beyond the Astronomie of the realm.
    #[error("Diesen Ort kennt deine Astronomie noch nicht")]
    Unknown,
    /// Another realm holds it already.
    #[error("Das hält schon ein anderes Reich")]
    Taken,
    /// The opponent is much smaller than the realm.
    #[error("Gegen ein viel kleineres Reich gibt es keinen Kaperbrief")]
    TooWeak,
    /// The realm holds as many as it may.
    #[error("Mehr erlaubt das Reich nicht zugleich")]
    TooMany,
}

/// Where the fleets act: the universe and the players, passed in by the world.
pub struct Stage<'world> {
    /// The universe.
    pub universe: &'world mut Universe,
    /// The capitals of the players.
    pub capitals: BTreeMap<PlayerId, Place>,
    /// How long a flight of the commanding player takes, in ‰ of the usual
    /// time (the marshal's loyalty, §87).
    pub pace: i64,
    /// The level of Astronomie of the player who commands.
    pub astronomy: i64,
    /// The pirate areas of the trade.
    pub areas: &'world BTreeMap<u32, crate::trade::PirateArea>,
}

impl Navy {
    /// The next free id of a fleet, design or battle (test data takes ids too).
    pub fn take_id(&mut self) -> u32 {
        self.last_id += 1;
        self.last_id
    }

    /// Adds a fleet as it is, for situations no command reaches quickly
    /// (test data); returns its id.
    pub fn add_fleet(&mut self, fleet: Fleet) -> u32 {
        let id = self.take_id();
        self.fleets.insert(id, fleet);
        id
    }

    /// Adds a design as it is (test data); returns its id.
    pub fn add_design(&mut self, design: Design) -> u32 {
        let id = self.take_id();
        self.designs.insert(id, design);
        id
    }

    /// The design of a model, as stats.
    #[must_use]
    pub fn stats(&self, model: Model, rules: Rules<'_>) -> Stats {
        match model {
            Model::Standard(hull) => design::stats(hull, &hull.standard(rules), rules),
            Model::Custom(id) => self
                .designs
                .get(&id)
                .map_or_default(|found| design::stats(found.hull, &found.parts, rules)),
        }
    }

    /// The hull of a model.
    #[must_use]
    pub fn hull(&self, model: Model) -> Option<Hull> {
        match model {
            Model::Standard(hull) => Some(hull),
            Model::Custom(id) => self.designs.get(&id).map(|found| found.hull),
        }
    }

    /// The name of a model.
    #[must_use]
    pub fn model_name(&self, model: Model) -> String {
        match model {
            Model::Standard(hull) => hull.label().to_owned(),
            Model::Custom(id) => self
                .designs
                .get(&id)
                .map_or_else(|| model.to_string(), |found| found.name.clone()),
        }
    }

    /// The damage per round of a fleet.
    #[must_use]
    pub fn attack(&self, fleet: &Fleet, rules: Rules<'_>) -> i64 {
        fleet
            .ships
            .iter()
            .map(|(model, many)| self.stats(*model, rules).attack.saturating_mul(*many))
            .fold(0, i64::saturating_add)
    }

    /// The speed of a fleet: its slowest ship.
    #[must_use]
    pub fn speed(&self, fleet: &Fleet, rules: Rules<'_>) -> i64 {
        fleet
            .ships
            .iter()
            .filter(|(_, many)| **many > 0)
            .map(|(model, _)| self.stats(*model, rules).speed)
            .min()
            .unwrap_or_default()
    }

    /// Whether `player` has a Bergungsschiff ([`Hull::Salvage`], standard
    /// or own design) in a fleet that stands in `system`, not in flight:
    /// what a claim of the asteroid belt there needs (belts part 2).
    #[must_use]
    pub fn salvage_in(&self, player: PlayerId, system: SystemRef) -> bool {
        self.fleets.values().any(|fleet| {
            fleet.owner == player
                && fleet.place.system_ref() == system
                && !matches!(fleet.task, Task::Flight(_))
                && fleet
                    .ships
                    .iter()
                    .any(|(model, count)| *count > 0 && self.hull(*model) == Some(Hull::Salvage))
        })
    }

    /// The fleets of a player.
    pub fn fleets_of(&self, player: PlayerId) -> impl Iterator<Item = (&u32, &Fleet)> {
        self.fleets.iter().filter(move |(_, fleet)| fleet.owner == player)
    }

    /// The fleets that defend `place` now: idle there, holding or escorting.
    pub fn defenders(&self, place: Place, owner: PlayerId) -> impl Iterator<Item = (&u32, &Fleet)> {
        self.fleets.iter().filter(move |(_, fleet)| {
            fleet.owner == owner && fleet.place == place && fleet.task == Task::Idle && fleet.stance.defends()
        })
    }

    /// The fleets that guard `place` against `attacker`: idle there, holding
    /// or escorting, of every other player (the owner and its guests).
    pub fn guards(&self, place: Place, attacker: PlayerId) -> impl Iterator<Item = (&u32, &Fleet)> {
        self.fleets.iter().filter(move |(_, fleet)| {
            fleet.owner != attacker && fleet.place == place && fleet.task == Task::Idle && fleet.stance.defends()
        })
    }

    /// The defence of a world: the damage of its lances and its defenders.
    #[must_use]
    pub fn defence(&self, place: Place, owner: Option<PlayerId>, rules: Rules<'_>) -> i64 {
        let lances = self.rings.get(&place).map_or(0, |ring| ring.lances(rules));
        let ring = lances.saturating_mul(rules.value(Param::FleetsRingLanceDamage));
        let fleets = owner.map_or(0, |owner| {
            self.defenders(place, owner)
                .map(|(_, fleet)| self.attack(fleet, rules))
                .fold(0, i64::saturating_add)
        });
        ring.saturating_add(fleets)
    }

    /// The nearest own world of the owner within the range of supply.
    #[must_use]
    pub fn supplied(&self, fleet: &Fleet, universe: &Universe, rules: Rules<'_>) -> Option<Place> {
        let range = rules.value(Param::FleetsSupplyRange);
        universe
            .worlds_of(fleet.owner)
            .map(|(place, _)| (distance(universe, fleet.place, *place), *place != fleet.place, *place))
            .filter(|(away, _, _)| *away <= range)
            .min()
            .map(|(_, _, place)| place)
    }

    /// The price of the next level of the ring of `place`.
    #[must_use]
    pub fn ring_price(&self, place: Place, rules: Rules<'_>) -> Price {
        let level = self.rings.get(&place).map_or(0, |ring| ring.level);
        let growth = PER_MILLE.saturating_add(level.saturating_mul(rules.value(Param::FleetsRingCostGrowth)));
        let adamant = rules.value(Param::FleetsRingCost).saturating_mul(growth) / PER_MILLE;
        Price {
            adamant,
            psikristall: adamant.saturating_mul(rules.value(Param::FleetsPsikristallShare)) / PER_MILLE,
        }
    }

    /// The flight time and the fuel of `fleet` from its place to `target`.
    #[must_use]
    pub fn flight(&self, fleet: &Fleet, target: Place, universe: &Universe, rules: Rules<'_>) -> (i64, i64) {
        let distance = distance(universe, fleet.place, target);
        let speed = self.speed(fleet, rules).max(1);
        let span = distance
            .saturating_mul(rules.value(Param::FleetsSpeedSpanMs))
            .checked_div(speed)
            .unwrap_or_default()
            .max(rules.value(Param::FleetsFlightMinMs));
        let sizes: i64 = fleet
            .ships
            .iter()
            .map(|(model, many)| {
                self.hull(*model)
                    .map_or(0, |hull| hull.size(rules))
                    .saturating_mul(*many)
            })
            .sum();
        let fuel = sizes
            .saturating_mul(distance)
            .saturating_mul(rules.value(Param::FleetsFuelRate))
            / PER_MILLE;
        (span, fuel)
    }

    /// Carries out a command at `moment`.
    ///
    /// # Errors
    ///
    /// Refuses what the rules do not allow.
    pub fn apply(
        &mut self,
        stage: &mut Stage<'_>,
        rules: Rules<'_>,
        command: &FleetCommand,
    ) -> Result<FleetEvent, FleetRefusal> {
        match command {
            FleetCommand::Draft { player, hull, name } => self.draft(*player, *hull, name, rules),
            FleetCommand::Refit {
                player,
                design,
                part,
                delta,
            } => self.refit(*player, *design, *part, *delta, rules),
            FleetCommand::Develop { player, design } => self.develop(stage, *player, *design, rules),
            FleetCommand::OrderShips {
                player,
                world,
                model,
                count,
            } => self.order_ships(stage, *player, *world, *model, *count, rules),
            FleetCommand::SetStance { player, fleet, stance } => {
                self.own_fleet(*player, *fleet)?.stance = *stance;
                Ok(FleetEvent::StanceSet {
                    player: *player,
                    fleet: *fleet,
                    stance: *stance,
                })
            }
            FleetCommand::SetFocus { player, fleet, focus } => {
                self.own_fleet(*player, *fleet)?.focus = *focus;
                Ok(FleetEvent::FocusSet {
                    player: *player,
                    fleet: *fleet,
                    focus: *focus,
                })
            }
            FleetCommand::Launch {
                player,
                fleet,
                target,
                mission,
            } => self.launch(stage, *player, *fleet, *target, *mission, rules),
            FleetCommand::Recall { player, fleet } => self.recall(*player, *fleet, rules),
            FleetCommand::RaiseRing { player, world } => self.raise_ring(stage, *player, *world, rules),
            FleetCommand::OrderBattle { player, battle, sheet } => self.order_battle(*player, *battle, *sheet),
            FleetCommand::Union(order) => self.apply_union(stage, rules, order),
            FleetCommand::Mother(order) => self.apply_mother(stage, rules, order),
            FleetCommand::Marque(order) => self.apply_marque(stage, rules, order),
            FleetCommand::Captain(order) => self.apply_captain(stage, rules, order),
        }
    }

    fn own_fleet(&mut self, player: PlayerId, fleet: u32) -> Result<&mut Fleet, FleetRefusal> {
        self.fleets
            .get_mut(&fleet)
            .filter(|found| found.owner == player)
            .ok_or(FleetRefusal::UnknownFleet)
    }

    fn own_draft(&mut self, player: PlayerId, design: u32) -> Result<&mut Design, FleetRefusal> {
        let found = self
            .designs
            .get_mut(&design)
            .filter(|found| found.owner == player)
            .ok_or(FleetRefusal::UnknownDesign)?;
        if found.ordered.is_some() {
            return Err(FleetRefusal::DesignFixed);
        }
        Ok(found)
    }

    fn draft(
        &mut self,
        player: PlayerId,
        hull: Hull,
        name: &str,
        rules: Rules<'_>,
    ) -> Result<FleetEvent, FleetRefusal> {
        let name = name.trim();
        let length = i64::try_from(name.chars().count()).unwrap_or(i64::MAX);
        if name.is_empty() || length > rules.value(Param::FleetsDesignNameMaxChars) {
            return Err(FleetRefusal::BadName);
        }
        let design = self.take_id();
        self.designs.insert(
            design,
            Design {
                owner: player,
                name: name.to_owned(),
                hull,
                parts: hull.standard(rules),
                ordered: None,
                ready: None,
            },
        );
        Ok(FleetEvent::Drafted {
            player,
            design,
            hull,
            name: name.to_owned(),
        })
    }

    fn refit(
        &mut self,
        player: PlayerId,
        design: u32,
        part: Part,
        delta: i64,
        rules: Rules<'_>,
    ) -> Result<FleetEvent, FleetRefusal> {
        let found = self.own_draft(player, design)?;
        let count = design::count(&found.parts, part).saturating_add(delta);
        let total: i64 = found.parts.values().sum::<i64>().saturating_add(delta);
        if count < 0 || total > rules.value(Param::FleetsDesignPartsMax) {
            return Err(FleetRefusal::BadCount);
        }
        if count == 0 {
            found.parts.remove(&part);
        } else {
            found.parts.insert(part, count);
        }
        Ok(FleetEvent::Refitted {
            player,
            design,
            part,
            count,
        })
    }

    fn develop(
        &mut self,
        stage: &mut Stage<'_>,
        player: PlayerId,
        design: u32,
        rules: Rules<'_>,
    ) -> Result<FleetEvent, FleetRefusal> {
        let capital = stage.capitals.get(&player).copied();
        let found = self.own_draft(player, design)?;
        if design::count(&found.parts, Part::Drive) <= 0 {
            return Err(FleetRefusal::NoDrive);
        }
        if design::changes(found.hull, &found.parts, rules).is_empty() {
            return Err(FleetRefusal::Unchanged);
        }
        let (price, span) = design::development(found.hull, &found.parts, rules);
        let planet = capital
            .and_then(|place| stage.universe.planets.get_mut(&place))
            .ok_or(FleetRefusal::CannotPay(price))?;
        if !planet.affords(price) {
            return Err(FleetRefusal::CannotPay(price));
        }
        planet.pay_price(price);
        let ready = GameMs(rules.moment.0.saturating_add(span));
        found.ordered = Some(rules.moment);
        found.ready = Some(ready);
        Ok(FleetEvent::Developing {
            player,
            design,
            price,
            ready,
        })
    }

    fn order_ships(
        &mut self,
        stage: &mut Stage<'_>,
        player: PlayerId,
        world: Place,
        model: Model,
        count: i64,
        rules: Rules<'_>,
    ) -> Result<FleetEvent, FleetRefusal> {
        if count <= 0 || count > rules.value(Param::FleetsOrderMaxShips) {
            return Err(FleetRefusal::BadCount);
        }
        if let Model::Custom(id) = model {
            let found = self
                .designs
                .get(&id)
                .filter(|found| found.owner == player)
                .ok_or(FleetRefusal::UnknownDesign)?;
            if !found.buildable(rules.moment) {
                return Err(FleetRefusal::NotDeveloped);
            }
        }
        let stats = self.stats(model, rules);
        let price = Price {
            adamant: stats.price.adamant.saturating_mul(count),
            psikristall: stats.price.psikristall.saturating_mul(count),
        };
        let planet = stage
            .universe
            .planets
            .get_mut(&world)
            .filter(|planet| planet.owner == Some(player))
            .ok_or(FleetRefusal::BadTarget)?;
        if !planet.affords(price) {
            return Err(FleetRefusal::CannotPay(price));
        }
        planet.pay_price(price);
        let queued = self
            .orders
            .iter()
            .filter(|order| order.world == world)
            .map(Order::finish)
            .max()
            .unwrap_or(rules.moment);
        let order = Order {
            owner: player,
            world,
            model,
            count,
            delivered: 0,
            start: queued.max(rules.moment),
            each_ms: stats.build_ms,
        };
        let done = order.finish();
        self.orders.push(order);
        Ok(FleetEvent::ShipsOrdered {
            player,
            world,
            model,
            count,
            price,
            done,
        })
    }

    fn launch(
        &mut self,
        stage: &mut Stage<'_>,
        player: PlayerId,
        fleet: u32,
        target: Place,
        mission: Mission,
        rules: Rules<'_>,
    ) -> Result<FleetEvent, FleetRefusal> {
        let found = self.fleets.get(&fleet).filter(|found| found.owner == player);
        let found = found.ok_or(FleetRefusal::UnknownFleet)?;
        if found.task != Task::Idle || found.size() <= 0 || self.in_union(fleet) {
            return Err(FleetRefusal::Busy);
        }
        let owner = stage
            .universe
            .planets
            .get(&target)
            .ok_or(FleetRefusal::BadTarget)?
            .owner;
        let fitting = match mission {
            Mission::Assault => owner != Some(player),
            Mission::Station => owner == Some(player),
            Mission::Return => false,
        };
        if !fitting || target == found.place {
            return Err(FleetRefusal::BadTarget);
        }
        let (span, fuel) = self.flight(found, target, stage.universe, rules);
        let span = span.saturating_mul(stage.pace) / PER_MILLE;
        let tank = [found.place, found.home]
            .into_iter()
            .find(|place| {
                stage
                    .universe
                    .planets
                    .get(place)
                    .is_some_and(|planet| planet.owner == Some(player))
            })
            .ok_or(FleetRefusal::NoFuel(fuel))?;
        let planet = stage
            .universe
            .planets
            .get_mut(&tank)
            .ok_or(FleetRefusal::NoFuel(fuel))?;
        if planet.stock_of(Good::Promethium) < fuel {
            return Err(FleetRefusal::NoFuel(fuel));
        }
        planet
            .stock
            .insert(Good::Promethium, planet.stock_of(Good::Promethium) - fuel);
        let arrive = GameMs(rules.moment.0.saturating_add(span));
        if let Some(moving) = self.fleets.get_mut(&fleet) {
            moving.task = Task::Flight(Flight {
                target,
                mission,
                depart: rules.moment,
                arrive,
                loot: BTreeMap::new(),
            });
        }
        Ok(FleetEvent::Launched {
            player,
            fleet,
            target,
            mission,
            arrive,
            fuel,
        })
    }

    fn recall(&mut self, player: PlayerId, fleet: u32, rules: Rules<'_>) -> Result<FleetEvent, FleetRefusal> {
        let found = self.own_fleet(player, fleet)?;
        let Task::Flight(flight) = &found.task else {
            return Err(FleetRefusal::NotFlying);
        };
        if flight.mission != Mission::Assault {
            return Err(FleetRefusal::NotFlying);
        }
        let flown = rules.moment.0 - flight.depart.0;
        let arrive = GameMs(rules.moment.0.saturating_add(flown));
        found.task = Task::Flight(Flight {
            target: found.place,
            mission: Mission::Return,
            depart: rules.moment,
            arrive,
            loot: BTreeMap::new(),
        });
        Ok(FleetEvent::Recalled { player, fleet, arrive })
    }

    fn raise_ring(
        &mut self,
        stage: &mut Stage<'_>,
        player: PlayerId,
        world: Place,
        rules: Rules<'_>,
    ) -> Result<FleetEvent, FleetRefusal> {
        let price = self.ring_price(world, rules);
        let planet = stage
            .universe
            .planets
            .get_mut(&world)
            .filter(|planet| planet.owner == Some(player))
            .ok_or(FleetRefusal::BadTarget)?;
        let ring = self.rings.entry(world).or_default();
        if ring.raising.is_some() || ring.level >= rules.value(Param::FleetsRingLevels) {
            return Err(FleetRefusal::RingBusy);
        }
        if !planet.affords(price) {
            return Err(FleetRefusal::CannotPay(price));
        }
        planet.pay_price(price);
        let ready = GameMs(rules.moment.0.saturating_add(rules.value(Param::FleetsRingBuildMs)));
        ring.raising = Some(ready);
        Ok(FleetEvent::RingRaising {
            player,
            world,
            level: ring.level + 1,
            price,
            ready,
        })
    }

    /// The next moment at which a fleet arrives or a battle fights a round.
    #[must_use]
    pub fn next_due(&self) -> Option<GameMs> {
        let flights = self.fleets.values().filter_map(|fleet| match &fleet.task {
            Task::Flight(flight) => Some(flight.arrive),
            Task::Idle | Task::Battle(_) | Task::Carried(_) => None,
        });
        let rounds = self.battles.values().map(|fight| fight.next);
        flights
            .chain(rounds)
            .chain(self.mothers_due())
            .chain(self.captains_due())
            .min()
    }

    /// Lets the yards and the rings finish what is done by `moment`.
    pub fn catch_up(&mut self, settings: &Settings, universe: &Universe, moment: GameMs) {
        let mut deliveries = Vec::new();
        for order in &mut self.orders {
            let done = order.done_by(moment);
            if done > order.delivered {
                deliveries.push((order.owner, order.world, order.model, done - order.delivered));
                order.delivered = done;
            }
        }
        self.orders.retain(|order| order.delivered < order.count);
        let rules = Rules { settings, moment };
        for (owner, world, model, many) in deliveries {
            if self.hull(model) == Some(Hull::Mothership) {
                for _ in 0..many {
                    self.commission(owner, world, rules);
                }
                continue;
            }
            let fleet = self.orbit_fleet(owner, world, universe);
            if let Some(fleet) = self.fleets.get_mut(&fleet) {
                *fleet.ships.entry(model).or_default() += many;
            }
        }
        for ring in self.rings.values_mut() {
            if ring.raising.is_some_and(|ready| ready <= moment) {
                ring.level += 1;
                ring.lost = 0;
                ring.raising = None;
            }
        }
    }

    /// The idle fleet of `owner` at its home `world`, made if there is none.
    fn orbit_fleet(&mut self, owner: PlayerId, world: Place, universe: &Universe) -> u32 {
        let found = self.fleets.iter().find(|(_, fleet)| {
            fleet.owner == owner && fleet.home == world && fleet.place == world && fleet.task == Task::Idle
        });
        if let Some((id, _)) = found {
            return *id;
        }
        let id = self.take_id();
        let name = universe
            .planets
            .get(&world)
            .map_or_else(|| world.to_string(), |planet| planet.name.clone());
        self.fleets.insert(
            id,
            Fleet {
                owner,
                name: format!("Heimatflotte {name}"),
                home: world,
                place: world,
                ships: BTreeMap::new(),
                stance: Stance::Hold,
                focus: Focus::Small,
                commander: None,
                task: Task::Idle,
            },
        );
        id
    }

    /// Carries out the one happening due at `moment` that comes first: an
    /// arrival, else a round of a battle.
    pub fn happen(&mut self, settings: &Settings, moment: GameMs, universe: &mut Universe) {
        let rules = Rules { settings, moment };
        let arriving = self.fleets.iter().find_map(|(id, fleet)| match &fleet.task {
            Task::Flight(flight) if flight.arrive <= moment => Some(*id),
            Task::Idle | Task::Battle(_) | Task::Flight(_) | Task::Carried(_) => None,
        });
        if let Some(fleet) = arriving {
            self.arrive(fleet, rules, universe);
            return;
        }
        if self.mothers_happen(rules, universe) || self.captains_happen(rules, universe) {
            return;
        }
        let fighting = self
            .battles
            .iter()
            .find(|(_, fight)| fight.next <= moment)
            .map(|(id, _)| *id);
        if let Some(fight) = fighting {
            self.round(fight, rules, universe);
        }
    }

    fn arrive(&mut self, id: u32, rules: Rules<'_>, universe: &mut Universe) {
        let Some(fleet) = self.fleets.get_mut(&id) else {
            return;
        };
        let Task::Flight(flight) = std::mem::take(&mut fleet.task) else {
            return;
        };
        fleet.place = flight.target;
        let owner = fleet.owner;
        match flight.mission {
            Mission::Station => self.reinforce(id, flight.target),
            Mission::Return => {
                if let Some(planet) = universe
                    .planets
                    .get_mut(&flight.target)
                    .filter(|planet| planet.owner == Some(owner))
                {
                    for (good, amount) in &flight.loot {
                        let stock = planet.stock_of(*good);
                        planet.stock.insert(*good, stock.saturating_add(*amount));
                    }
                }
            }
            Mission::Assault => self.join_battle(id, flight.target, rules, universe),
        }
    }

    /// A fleet that stations where another player is attacked joins the
    /// defence of the running battle.
    fn reinforce(&mut self, fleet: u32, place: Place) {
        let Some((owner, size, stance)) = self
            .fleets
            .get(&fleet)
            .map(|found| (found.owner, found.size(), found.stance))
        else {
            return;
        };
        let running = self
            .battles
            .iter_mut()
            .find(|(_, fight)| fight.place == place && !fight.attacks(owner) && stance.defends());
        if let Some((id, fight)) = running {
            fight.start.insert(fleet, size);
            let id = *id;
            if let Some(found) = self.fleets.get_mut(&fleet) {
                found.task = Task::Battle(id);
            }
        }
    }

    fn join_battle(&mut self, fleet: u32, place: Place, rules: Rules<'_>, universe: &Universe) {
        let attacker = self.fleets.get(&fleet).map(|found| found.owner);
        let defender = universe.planets.get(&place).and_then(|planet| planet.owner);
        let (Some(owner), size) = (attacker, self.fleets.get(&fleet).map_or(0, Fleet::size)) else {
            return;
        };
        let (attacker, allies) = self
            .union_of_arrival(fleet)
            .map_or((owner, BTreeSet::new()), |(leader, members)| {
                (leader, members.into_iter().filter(|member| *member != leader).collect())
            });
        let running = self
            .battles
            .iter()
            .find(|(_, fight)| fight.place == place && fight.attacks(owner))
            .map(|(id, _)| *id);
        let id = running.unwrap_or_else(|| {
            let id = self.take_id();
            let mut start = BTreeMap::new();
            let held: Vec<(u32, i64)> = self
                .guards(place, attacker)
                .filter(|(_, found)| !allies.contains(&found.owner))
                .map(|(held, found)| (*held, found.size()))
                .collect();
            for (held, ships) in held {
                start.insert(held, ships);
                if let Some(found) = self.fleets.get_mut(&held) {
                    found.task = Task::Battle(id);
                }
            }
            let lances = self.rings.get(&place).map_or(0, |ring| ring.lances(rules));
            self.battles.insert(
                id,
                Battle {
                    place,
                    attacker,
                    defender,
                    begun: rules.moment,
                    round: 0,
                    next: rules.moment,
                    start,
                    lances,
                    wear: BTreeMap::new(),
                    lost: Losses::default(),
                    orders: BTreeMap::new(),
                    allies,
                },
            );
            id
        });
        if let Some(fight) = self.battles.get_mut(&id) {
            fight.start.insert(fleet, size);
        }
        if let Some(found) = self.fleets.get_mut(&fleet) {
            found.task = Task::Battle(id);
        }
    }

    fn side(&self, id: u32, fight: &Battle, attacking: bool, rules: Rules<'_>) -> Vec<(u32, Group)> {
        self.fleets
            .iter()
            .filter(|(_, fleet)| fleet.task == Task::Battle(id) && fight.attacks(fleet.owner) == attacking)
            .flat_map(|(fleet_id, fleet)| {
                let sheet = fight.sheet(fleet.owner);
                fleet.ships.iter().map(move |(model, many)| {
                    let stats = self.stats(*model, rules);
                    let class = if self.hull(*model).is_some_and(Hull::is_capital) {
                        Class::Large
                    } else {
                        Class::Small
                    };
                    let mut group = Group {
                        key: format!("{fleet_id}:{model}"),
                        class,
                        count: *many,
                        attack: stats.attack,
                        shield: stats.shield,
                        structure: stats.structure,
                    };
                    if let Some(sheet) = sheet {
                        sheet.shape(&mut group, rules);
                    }
                    (*fleet_id, group)
                })
            })
            .collect()
    }

    /// The priority of a side: the orders of its leader (the attacker, the
    /// owner of the world), else of any player of the side, else the
    /// priority of the leader's fleets, else of any fleet of the side.
    fn focus_of(&self, id: u32, fight: &Battle, attacking: bool) -> Focus {
        let ours = |owner: PlayerId| fight.attacks(owner) == attacking;
        let leader = if attacking {
            Some(fight.attacker)
        } else {
            fight.defender
        };
        let sheets = leader
            .and_then(|owner| fight.sheet(owner))
            .or_else(|| {
                fight
                    .orders
                    .keys()
                    .filter(|owner| ours(**owner))
                    .find_map(|owner| fight.sheet(*owner))
            })
            .map(|sheet| sheet.focus);
        let fighting: Vec<&Fleet> = self
            .fleets
            .values()
            .filter(|fleet| fleet.task == Task::Battle(id) && ours(fleet.owner))
            .collect();
        sheets
            .or_else(|| {
                fighting
                    .iter()
                    .find(|fleet| Some(fleet.owner) == leader)
                    .map(|fleet| fleet.focus)
            })
            .or_else(|| fighting.first().map(|fleet| fleet.focus))
            .unwrap_or_default()
    }

    fn order_battle(&mut self, player: PlayerId, id: u32, sheet: Sheet) -> Result<FleetEvent, FleetRefusal> {
        let fights = self
            .fleets
            .values()
            .any(|fleet| fleet.owner == player && fleet.task == Task::Battle(id));
        let fight = self
            .battles
            .get_mut(&id)
            .filter(|_| fights)
            .ok_or(FleetRefusal::NotInBattle)?;
        let sheet = Sheet {
            from: fight.coming(),
            ..sheet
        };
        fight.orders.insert(player, sheet);
        Ok(FleetEvent::BattleOrdered {
            player,
            battle: id,
            sheet,
        })
    }

    fn round(&mut self, id: u32, rules: Rules<'_>, universe: &mut Universe) {
        let Some(mut fight) = self.battles.remove(&id) else {
            return;
        };
        let ring_key = "ring".to_owned();
        let attackers = self.side(id, &fight, true, rules);
        let mut defenders = self.side(id, &fight, false, rules);
        let lances = self.rings.get(&fight.place).map_or(0, |ring| ring.lances(rules));
        defenders.push((
            0,
            Group {
                key: ring_key.clone(),
                class: Class::Tower,
                count: lances,
                attack: rules.value(Param::FleetsRingLanceDamage),
                shield: 0,
                structure: rules.value(Param::FleetsRingLanceStructure),
            },
        ));
        let mut attack_groups: Vec<Group> = attackers.iter().map(|(_, group)| group.clone()).collect();
        let mut defence_groups: Vec<Group> = defenders.iter().map(|(_, group)| group.clone()).collect();
        let attack_fire = battle::firepower(&attack_groups);
        let defence_fire = battle::firepower(&defence_groups);
        let bonus = rules.value(Param::FleetsFocusBonus);
        let attack_focus = self.focus_of(id, &fight, true);
        let defence_focus = self.focus_of(id, &fight, false);
        let defence_lost = battle::fire(attack_fire, attack_focus, bonus, &mut defence_groups, &mut fight.wear);
        let attack_lost = battle::fire(defence_fire, defence_focus, bonus, &mut attack_groups, &mut fight.wear);
        fight.lost.attacker += attack_lost.values().sum::<i64>();
        fight.lost.defender += defence_lost
            .iter()
            .filter(|(key, _)| **key != ring_key)
            .map(|(_, lost)| lost)
            .sum::<i64>();
        self.apply_losses(&attackers, &attack_groups);
        self.apply_losses(&defenders, &defence_groups);
        if let Some(lost) = defence_lost.get(&ring_key)
            && let Some(ring) = self.rings.get_mut(&fight.place)
        {
            ring.lost = ring.lost.saturating_add(*lost);
        }
        fight.round += 1;
        fight.next = GameMs(rules.moment.0.saturating_add(rules.value(Param::FleetsBattleRoundMs)));
        self.retreat(id, &fight, rules, universe);
        let attack_left = self
            .fleets
            .values()
            .any(|fleet| fight.attacks(fleet.owner) && fleet.task == Task::Battle(id));
        let defence_left = defence_groups.iter().any(|group| group.count > 0);
        let outcome = if !attack_left {
            Some(Outcome::DefenderHeld)
        } else if !defence_left {
            Some(Outcome::AttackerWon)
        } else if fight.round >= rules.value(Param::FleetsBattleRounds) {
            Some(Outcome::Undecided)
        } else {
            None
        };
        match outcome {
            None => {
                self.battles.insert(id, fight);
            }
            Some(outcome) => self.finish(id, &fight, outcome, rules, universe),
        }
    }

    fn apply_losses(&mut self, before: &[(u32, Group)], after: &[Group]) {
        for ((fleet, group), left) in before.iter().zip(after) {
            let Some(found) = self.fleets.get_mut(fleet) else {
                continue;
            };
            let model = group.key.split_once(':').and_then(|(_, model)| Model::parse(model));
            if let Some(model) = model {
                if left.count > 0 {
                    found.ships.insert(model, left.count);
                } else {
                    found.ships.remove(&model);
                }
            }
        }
        self.fleets.retain(|_, fleet| fleet.size() > 0);
    }

    fn retreat(&mut self, id: u32, fight: &Battle, rules: Rules<'_>, universe: &Universe) {
        let leaving: Vec<u32> = self
            .fleets
            .iter()
            .filter(|(_, fleet)| fight.attacks(fleet.owner) && fleet.task == Task::Battle(id))
            .filter(|(_, fleet)| !fight.sheet(fleet.owner).is_some_and(|sheet| sheet.hold))
            .filter(|(fleet, found)| {
                let start = fight.start.get(fleet).copied().unwrap_or_default().max(1);
                let lost = (start - found.size()).max(0).saturating_mul(PER_MILLE) / start;
                found.doctrine().retreat(rules).is_some_and(|limit| lost >= limit)
            })
            .map(|(fleet, _)| *fleet)
            .collect();
        for fleet in leaving {
            self.send_home(fleet, BTreeMap::new(), rules, universe);
        }
    }

    fn send_home(&mut self, id: u32, loot: BTreeMap<Good, i64>, rules: Rules<'_>, universe: &Universe) {
        let Some(fleet) = self.fleets.get(&id) else {
            return;
        };
        let home = fleet.home;
        let (span, _) = self.flight(fleet, home, universe, rules);
        if let Some(fleet) = self.fleets.get_mut(&id) {
            fleet.task = Task::Flight(Flight {
                target: home,
                mission: Mission::Return,
                depart: rules.moment,
                arrive: GameMs(rules.moment.0.saturating_add(span)),
                loot,
            });
        }
    }

    fn finish(&mut self, id: u32, fight: &Battle, outcome: Outcome, rules: Rules<'_>, universe: &mut Universe) {
        let renown = rules.value(Param::FleetsRenownBattle);
        let mut loot = BTreeMap::new();
        if outcome == Outcome::AttackerWon
            && let Some(planet) = universe.planets.get_mut(&fight.place)
            && planet.owner.is_some()
        {
            let share = rules.value(Param::FleetsPlunder);
            for good in Good::RAW {
                let taken = planet.stock_of(*good).saturating_mul(share) / PER_MILLE;
                if taken > 0 {
                    planet.stock.insert(*good, planet.stock_of(*good) - taken);
                    loot.insert(*good, taken);
                }
            }
        }
        let involved: Vec<(u32, PlayerId)> = self
            .fleets
            .iter()
            .filter(|(_, fleet)| fleet.task == Task::Battle(id))
            .map(|(fleet, found)| (*fleet, found.owner))
            .collect();
        let attacking: Vec<(u32, PlayerId)> = involved
            .iter()
            .filter(|(_, owner)| fight.attacks(*owner))
            .copied()
            .collect();
        let mut shares = share_loot(&loot, &attacking, &fight.start);
        let involved_owners: Vec<PlayerId> = involved.iter().map(|(_, owner)| *owner).collect();
        for (fleet, owner) in involved {
            if let Some(commander) = self.fleets.get_mut(&fleet).and_then(|found| found.commander.as_mut()) {
                commander.renown = commander.renown.saturating_add(renown);
            }
            if fight.attacks(owner) {
                self.send_home(fleet, shares.remove(&fleet).unwrap_or_default(), rules, universe);
            } else if let Some(found) = self.fleets.get_mut(&fleet) {
                found.task = Task::Idle;
            }
        }
        let lances_now = self.rings.get(&fight.place).map_or(0, |ring| ring.lances(rules));
        let report = Report {
            place: fight.place,
            ended: rules.moment,
            attacker: fight.attacker,
            defender: fight.defender,
            rounds: fight.round,
            outcome,
            lost: fight.lost,
            lances_lost: (fight.lances - lances_now).max(0),
            loot,
        };
        let kept = usize::try_from(rules.value(Param::FleetsReportsKept)).unwrap_or(usize::MAX);
        let mut told = vec![fight.attacker];
        for owner in fight.defender.into_iter().chain(involved_owners) {
            if !told.contains(&owner) {
                told.push(owner);
            }
        }
        for side in told {
            let list = self.reports.entry(side).or_default();
            list.push(report.clone());
            let surplus = list.len().saturating_sub(kept);
            list.drain(..surplus);
        }
        let ships = self.hulls_at(fight.place, fight.attacker);
        let attack = self
            .guards(fight.place, fight.attacker)
            .map(|(_, found)| self.attack(found, rules))
            .sum();
        self.sightings.entry(fight.attacker).or_default().insert(
            fight.place,
            Sighting {
                seen: rules.moment,
                lances: lances_now,
                ships,
                attack,
            },
        );
    }

    /// The ships that guard `place` against `attacker`, by hull.
    #[must_use]
    pub fn hulls_at(&self, place: Place, attacker: PlayerId) -> BTreeMap<Hull, i64> {
        let mut hulls = BTreeMap::new();
        for (_, fleet) in self.guards(place, attacker) {
            for (model, many) in &fleet.ships {
                if let Some(hull) = self.hull(*model) {
                    *hulls.entry(hull).or_default() += many;
                }
            }
        }
        hulls
    }
}

/// The loot of a won battle split among the attacking players by the ships
/// each brought into it (a joint attack); each player's part goes home with
/// the first of its fleets, and the first player takes what the division
/// leaves.
fn share_loot(
    loot: &BTreeMap<Good, i64>,
    fleets: &[(u32, PlayerId)],
    start: &BTreeMap<u32, i64>,
) -> BTreeMap<u32, BTreeMap<Good, i64>> {
    let mut players: Vec<(u32, PlayerId, i64)> = Vec::new();
    for (fleet, owner) in fleets {
        let ships = start.get(fleet).copied().unwrap_or_default().max(1);
        match players.iter_mut().find(|(_, player, _)| player == owner) {
            Some(found) => found.2 = found.2.saturating_add(ships),
            None => players.push((*fleet, *owner, ships)),
        }
    }
    let total: i64 = players.iter().map(|(_, _, ships)| *ships).sum();
    let mut shares: BTreeMap<u32, BTreeMap<Good, i64>> = BTreeMap::new();
    for (good, amount) in loot {
        let mut left = *amount;
        for (carrier, _, ships) in players.iter().skip(1) {
            let part = amount.saturating_mul(*ships) / total.max(1);
            left -= part;
            shares.entry(*carrier).or_default().insert(*good, part);
        }
        if let Some((carrier, _, _)) = players.first() {
            shares.entry(*carrier).or_default().insert(*good, left);
        }
    }
    shares
}

/// What a battle would bring, from what is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Forecast {
    /// How it ends.
    pub outcome: Outcome,
    /// After how many rounds.
    pub rounds: i64,
    /// The attacking ships lost.
    pub lost: i64,
}

impl Navy {
    /// Plays the battle of `fleet` against what `seen` shows, with standard
    /// designs for the defending hulls and the attacker's doctrine.
    #[must_use]
    pub fn forecast(&self, fleet: &Fleet, seen: &Sighting, rules: Rules<'_>) -> Forecast {
        let mut attackers: Vec<Group> = fleet
            .ships
            .iter()
            .map(|(model, many)| {
                let stats = self.stats(*model, rules);
                Group {
                    key: format!("a:{model}"),
                    class: if self.hull(*model).is_some_and(Hull::is_capital) {
                        Class::Large
                    } else {
                        Class::Small
                    },
                    count: *many,
                    attack: stats.attack,
                    shield: stats.shield,
                    structure: stats.structure,
                }
            })
            .collect();
        let mut defenders: Vec<Group> = seen
            .ships
            .iter()
            .map(|(hull, many)| {
                let stats = self.stats(Model::Standard(*hull), rules);
                Group {
                    key: format!("d:{}", hull.code()),
                    class: if hull.is_capital() { Class::Large } else { Class::Small },
                    count: *many,
                    attack: stats.attack,
                    shield: stats.shield,
                    structure: stats.structure,
                }
            })
            .collect();
        defenders.push(Group {
            key: "ring".to_owned(),
            class: Class::Tower,
            count: seen.lances,
            attack: rules.value(Param::FleetsRingLanceDamage),
            shield: 0,
            structure: rules.value(Param::FleetsRingLanceStructure),
        });
        let start = fleet.size().max(1);
        let limit = fleet.doctrine().retreat(rules);
        let bonus = rules.value(Param::FleetsFocusBonus);
        let mut wear = BTreeMap::new();
        let mut rounds = 0;
        loop {
            rounds += 1;
            let attack = battle::firepower(&attackers);
            let defence = battle::firepower(&defenders);
            battle::fire(attack, fleet.focus, bonus, &mut defenders, &mut wear);
            battle::fire(defence, Focus::default(), bonus, &mut attackers, &mut wear);
            let left: i64 = attackers.iter().map(|group| group.count).sum();
            let lost = start - left;
            let outcome = if left <= 0 || limit.is_some_and(|limit| lost.saturating_mul(PER_MILLE) / start >= limit) {
                Some(Outcome::DefenderHeld)
            } else if defenders.iter().all(|group| group.count <= 0) {
                Some(Outcome::AttackerWon)
            } else if rounds >= rules.value(Param::FleetsBattleRounds) {
                Some(Outcome::Undecided)
            } else {
                None
            };
            if let Some(outcome) = outcome {
                return Forecast { outcome, rounds, lost };
            }
        }
    }
}

/// The distance between two worlds in map units: between their systems.
#[must_use]
pub fn distance(universe: &Universe, from: Place, target: Place) -> i64 {
    let spot = |place: Place| {
        universe
            .systems
            .get(&place.system_ref())
            .map(|star| (star.east, star.south))
    };
    match (spot(from), spot(target)) {
        (Some((east, south)), Some((east_to, south_to))) => {
            let (across, down) = (east_to - east, south_to - south);
            across
                .saturating_mul(across)
                .saturating_add(down.saturating_mul(down))
                .isqrt()
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleets::orders::Energy;
    use crate::universe::StarSystem;
    use crate::world::{Command, EventKind, Refusal, World};

    pub(super) fn settings() -> Settings {
        Settings::defaults()
    }

    pub(super) fn rules(settings: &Settings, moment: i64) -> Rules<'_> {
        Rules {
            settings,
            moment: GameMs(moment),
        }
    }

    pub(super) const LEA: PlayerId = PlayerId(1);
    pub(super) const TOM: PlayerId = PlayerId(2);

    /// Two realms; their capitals hold no facilities (no production) and a
    /// known stock, so prices and loot can be read exactly.
    pub(super) fn realms() -> (World, Settings, Place, Place) {
        let settings = settings();
        let mut world = World::default();
        for name in ["Lea", "Tom"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let lea = world.players[&LEA].capital.unwrap();
        let tom = world.players[&TOM].capital.unwrap();
        for seat in [LEA, TOM] {
            world
                .research
                .realms
                .entry(seat)
                .or_default()
                .done
                .insert(crate::research::Tech::Communication1);
        }
        for place in [lea, tom] {
            let planet = world.universe.planets.get_mut(&place).unwrap();
            planet.facilities.clear();
            planet.workshops.clear();
            planet.wants.clear();
            planet.stock = BTreeMap::from([
                (Good::Adamant, 1_000_000),
                (Good::Psikristall, 1_000_000),
                (Good::Promethium, 100_000),
            ]);
        }
        (world, settings, lea, tom)
    }

    pub(super) fn fleet(
        world: &mut World,
        settings: &Settings,
        moment: i64,
        command: FleetCommand,
    ) -> Result<FleetEvent, Refusal> {
        let events = world.apply(settings, GameMs(moment), &Command::Fleet(command))?;
        assert_eq!(events.len(), 1);
        match &events[0].kind {
            EventKind::Fleet(done) => Ok(done.clone()),
            other => panic!("{other:?}"),
        }
    }

    /// Puts a fleet of `ships` standard `hull`s of `owner` at `place`.
    pub(super) fn station(world: &mut World, owner: PlayerId, place: Place, hull: Hull, ships: i64) -> u32 {
        let id = world.navy.last_id + 1;
        let added = world.navy.add_fleet(Fleet {
            owner,
            name: format!("Flotte {id}"),
            home: place,
            place,
            ships: BTreeMap::from([(Model::Standard(hull), ships)]),
            stance: Stance::Hold,
            focus: Focus::Small,
            commander: None,
            task: Task::Idle,
        });
        assert_eq!(added, id);
        id
    }

    pub(super) fn stock(world: &World, place: Place, good: Good) -> i64 {
        world.universe.planets[&place].stock_of(good)
    }

    #[test]
    fn loot_goes_to_the_players_by_their_ships_and_home_with_their_first_fleet() {
        let loot = BTreeMap::from([(Good::Adamant, 1000), (Good::Promethium, 10)]);
        let start = BTreeMap::from([(4, 30), (5, 10), (6, 60)]);
        let alone = share_loot(&loot, &[(4, LEA), (5, LEA)], &start);
        assert_eq!(alone.len(), 1, "one player: its first fleet carries all");
        assert_eq!(alone[&4], loot);
        let joint = share_loot(&loot, &[(4, LEA), (5, LEA), (6, TOM)], &start);
        assert_eq!(joint[&6][&Good::Adamant], 600);
        assert_eq!(joint[&4][&Good::Adamant], 400);
        assert_eq!(joint[&6][&Good::Promethium], 6);
        assert_eq!(joint[&4][&Good::Promethium], 4);
        assert!(!joint.contains_key(&5));
        let unknown = share_loot(&loot, &[(7, LEA), (8, TOM)], &start);
        assert_eq!(
            unknown[&8][&Good::Adamant],
            500,
            "a fleet without a start counts one ship"
        );
        assert!(share_loot(&loot, &[], &start).is_empty());
    }

    #[test]
    fn models_read_and_write_their_codes() {
        assert_eq!(Model::parse("aj"), Some(Model::Standard(Hull::Interceptor)));
        assert_eq!(Model::parse("d12"), Some(Model::Custom(12)));
        assert_eq!(Model::parse("dx"), None);
        assert_eq!(Model::parse("x1"), None);
        assert_eq!(Model::Custom(7).to_string(), "d7");
        assert_eq!(Model::Standard(Hull::Cathedral).to_string(), "ks");
        let text = serde_json::to_string(&Model::Custom(3)).unwrap();
        assert_eq!(text, "\"d3\"");
        assert_eq!(serde_json::from_str::<Model>(&text).unwrap(), Model::Custom(3));
        assert!(serde_json::from_str::<Model>("\"zz\"").is_err());
        assert_eq!(String::from(Model::Custom(4)), "d4");
    }

    #[test]
    fn stances_and_doctrines() {
        for stance in Stance::ALL {
            assert_eq!(Stance::from_code(stance.code()), Some(*stance));
            assert_ne!(stance.label(), "");
            assert_ne!(stance.meaning(), "");
        }
        assert_eq!(Stance::from_code("x"), None);
        assert!(Stance::Hold.defends() && Stance::Escort.defends());
        assert!(!Stance::Raid.defends() && !Stance::Siege.defends());
        let settings = settings();
        let rules = rules(&settings, 0);
        assert_eq!(Doctrine::Cautious.retreat(rules), Some(300));
        assert_eq!(Doctrine::Balanced.retreat(rules), Some(500));
        assert_eq!(Doctrine::Bold.retreat(rules), None);
        for doctrine in [Doctrine::Cautious, Doctrine::Balanced, Doctrine::Bold] {
            assert_ne!(doctrine.label(), "");
        }
    }

    #[test]
    fn loyalty_is_the_ledger_within_bounds() {
        let settings = settings();
        let rules = rules(&settings, 0);
        let mut commander = Commander {
            name: "Ysolde Karn".to_owned(),
            doctrine: Doctrine::Cautious,
            character: "loyal".to_owned(),
            level: 3,
            renown: 55,
            facts: vec![
                Fact {
                    text: "befördert".to_owned(),
                    weight: 6,
                },
                Fact {
                    text: "ohne Auftrag".to_owned(),
                    weight: -2,
                },
            ],
        };
        assert_eq!(commander.loyalty(rules), 50 + 4 * 3);
        commander.facts.push(Fact {
            text: "Schwur".to_owned(),
            weight: 40,
        });
        assert_eq!(commander.loyalty(rules), 100);
        commander.facts.push(Fact {
            text: "Verrat".to_owned(),
            weight: -100,
        });
        assert_eq!(commander.loyalty(rules), 0);
    }

    #[test]
    fn a_draft_is_changed_then_developed_for_its_price() {
        let (mut world, settings, lea, _) = realms();
        let drafted = fleet(
            &mut world,
            &settings,
            0,
            FleetCommand::Draft {
                player: LEA,
                hull: Hull::Interceptor,
                name: " Stachelschwein ".to_owned(),
            },
        )
        .unwrap();
        let FleetEvent::Drafted { design, name, hull, .. } = drafted else {
            panic!("{drafted:?}")
        };
        assert_eq!((name.as_str(), hull), ("Stachelschwein", Hull::Interceptor));
        let refit = |world: &mut World, part, delta| {
            fleet(
                world,
                &settings,
                0,
                FleetCommand::Refit {
                    player: LEA,
                    design,
                    part,
                    delta,
                },
            )
        };
        assert_eq!(
            refit(&mut world, Part::Blaster, 18).unwrap(),
            FleetEvent::Refitted {
                player: LEA,
                design,
                part: Part::Blaster,
                count: 20
            }
        );
        refit(&mut world, Part::Wing, -2).unwrap();
        assert!(!world.navy.designs[&design].parts.contains_key(&Part::Wing));
        assert_eq!(
            refit(&mut world, Part::Wing, -1),
            Err(Refusal::Fleet(FleetRefusal::BadCount))
        );
        assert_eq!(
            refit(&mut world, Part::Armour, 40),
            Err(Refusal::Fleet(FleetRefusal::BadCount)),
            "21 + 40 parts are more than 60"
        );
        refit(&mut world, Part::Armour, 39).unwrap();
        refit(&mut world, Part::Armour, -39).unwrap();
        let before = stock(&world, lea, Good::Adamant);
        let developed = fleet(&mut world, &settings, 10, FleetCommand::Develop { player: LEA, design }).unwrap();
        let span = 3_600_000 + 20 * 600_000;
        assert_eq!(
            developed,
            FleetEvent::Developing {
                player: LEA,
                design,
                price: Price {
                    adamant: 5000,
                    psikristall: 1500
                },
                ready: GameMs(10 + span)
            }
        );
        assert_eq!(stock(&world, lea, Good::Adamant), before - 5000);
        assert_eq!(
            refit(&mut world, Part::Blaster, 1),
            Err(Refusal::Fleet(FleetRefusal::DesignFixed))
        );
        assert_eq!(
            fleet(&mut world, &settings, 10, FleetCommand::Develop { player: LEA, design }),
            Err(Refusal::Fleet(FleetRefusal::DesignFixed))
        );
        assert_eq!(
            fleet(&mut world, &settings, 10, FleetCommand::Develop { player: TOM, design }),
            Err(Refusal::Fleet(FleetRefusal::UnknownDesign))
        );
        assert!(!world.navy.designs[&design].buildable(GameMs(9 + span)));
        assert!(world.navy.designs[&design].buildable(GameMs(10 + span)));
    }

    #[test]
    fn a_draft_needs_a_name_a_change_an_engine_and_the_price() {
        let (mut world, mut settings, lea, _) = realms();
        let draft = |world: &mut World, settings: &Settings, name: &str| {
            fleet(
                world,
                settings,
                0,
                FleetCommand::Draft {
                    player: LEA,
                    hull: Hull::Frigate,
                    name: name.to_owned(),
                },
            )
        };
        assert_eq!(
            draft(&mut world, &settings, "  "),
            Err(Refusal::Fleet(FleetRefusal::BadName))
        );
        settings
            .change(Param::FleetsDesignNameMaxChars, 4, GameMs(0), true)
            .unwrap();
        assert_eq!(
            draft(&mut world, &settings, "Igelö"),
            Err(Refusal::Fleet(FleetRefusal::BadName))
        );
        let FleetEvent::Drafted { design, .. } = draft(&mut world, &settings, "Igel").unwrap() else {
            panic!()
        };
        let develop = |world: &mut World| fleet(world, &settings, 0, FleetCommand::Develop { player: LEA, design });
        assert_eq!(develop(&mut world), Err(Refusal::Fleet(FleetRefusal::Unchanged)));
        world.navy.designs.get_mut(&design).unwrap().parts.remove(&Part::Drive);
        assert_eq!(develop(&mut world), Err(Refusal::Fleet(FleetRefusal::NoDrive)));
        world
            .navy
            .designs
            .get_mut(&design)
            .unwrap()
            .parts
            .insert(Part::Drive, 2);
        world
            .universe
            .planets
            .get_mut(&lea)
            .unwrap()
            .stock
            .insert(Good::Adamant, 2149);
        assert_eq!(
            develop(&mut world),
            Err(Refusal::Fleet(FleetRefusal::CannotPay(Price {
                adamant: 2150,
                psikristall: 645
            })))
        );
        assert_eq!(world.navy.designs[&design].ordered, None);
        world.players.get_mut(&LEA).unwrap().capital = None;
        assert!(matches!(
            develop(&mut world),
            Err(Refusal::Fleet(FleetRefusal::CannotPay(_)))
        ));
        assert_eq!(
            fleet(
                &mut world,
                &settings,
                0,
                FleetCommand::Develop {
                    player: PlayerId(9),
                    design
                }
            ),
            Err(Refusal::UnknownPlayer)
        );
    }

    #[test]
    fn a_shipyard_builds_one_ship_after_the_other() {
        let (mut world, settings, lea, tom) = realms();
        let order = |world: &mut World, moment, count| {
            fleet(
                world,
                &settings,
                moment,
                FleetCommand::OrderShips {
                    player: LEA,
                    world: lea,
                    model: Model::Standard(Hull::Interceptor),
                    count,
                },
            )
        };
        let price = design::stats(
            Hull::Interceptor,
            &Hull::Interceptor.standard(rules(&settings, 0)),
            rules(&settings, 0),
        )
        .price;
        let before = stock(&world, lea, Good::Adamant);
        assert_eq!(
            order(&mut world, 1000, 3).unwrap(),
            FleetEvent::ShipsOrdered {
                player: LEA,
                world: lea,
                model: Model::Standard(Hull::Interceptor),
                count: 3,
                price: Price {
                    adamant: price.adamant * 3,
                    psikristall: price.psikristall * 3
                },
                done: GameMs(1000 + 3 * 60_000)
            }
        );
        assert_eq!(stock(&world, lea, Good::Adamant), before - 3 * price.adamant);
        let FleetEvent::ShipsOrdered { done, .. } = order(&mut world, 2000, 2).unwrap() else {
            panic!()
        };
        assert_eq!(done, GameMs(1000 + 5 * 60_000), "the second order waits for the first");
        world.advance(&settings, GameMs(1000 + 60_000 - 1));
        assert_eq!(world.navy.fleets.len(), 0);
        world.advance(&settings, GameMs(1000 + 2 * 60_000));
        let (id, home) = world.navy.fleets.iter().next().unwrap();
        assert_eq!(home.ships[&Model::Standard(Hull::Interceptor)], 2);
        assert_eq!(home.name, format!("Heimatflotte {}", world.universe.planets[&lea].name));
        assert_eq!((home.home, home.place, home.owner), (lea, lea, LEA));
        let id = *id;
        world.advance(&settings, GameMs(1000 + 5 * 60_000));
        assert_eq!(world.navy.fleets.len(), 1);
        assert_eq!(world.navy.fleets[&id].ships[&Model::Standard(Hull::Interceptor)], 5);
        assert_eq!(world.navy.orders.len(), 0);
        let FleetEvent::ShipsOrdered { done, .. } = order(&mut world, 1_000_000, 1).unwrap() else {
            panic!()
        };
        assert_eq!(done, GameMs(1_060_000), "an empty yard starts now");
        assert_eq!(order(&mut world, 0, 0), Err(Refusal::Fleet(FleetRefusal::BadCount)));
        assert_eq!(order(&mut world, 0, 1001), Err(Refusal::Fleet(FleetRefusal::BadCount)));
        assert!(order(&mut world, 0, 1000).is_err(), "too dear");
        let foreign = FleetCommand::OrderShips {
            player: LEA,
            world: tom,
            model: Model::Standard(Hull::Frigate),
            count: 1,
        };
        assert_eq!(
            fleet(&mut world, &settings, 0, foreign),
            Err(Refusal::Fleet(FleetRefusal::BadTarget))
        );
    }

    #[test]
    fn an_order_of_a_design_waits_for_its_development() {
        let (mut world, settings, lea, _) = realms();
        let FleetEvent::Drafted { design, .. } = fleet(
            &mut world,
            &settings,
            0,
            FleetCommand::Draft {
                player: LEA,
                hull: Hull::Interceptor,
                name: "Igel".to_owned(),
            },
        )
        .unwrap() else {
            panic!()
        };
        let order = |world: &mut World, player, moment| {
            fleet(
                world,
                &settings,
                moment,
                FleetCommand::OrderShips {
                    player,
                    world: lea,
                    model: Model::Custom(design),
                    count: 1,
                },
            )
        };
        assert_eq!(
            order(&mut world, LEA, 0),
            Err(Refusal::Fleet(FleetRefusal::NotDeveloped))
        );
        assert_eq!(
            order(&mut world, TOM, 0),
            Err(Refusal::Fleet(FleetRefusal::UnknownDesign))
        );
        world.navy.designs.get_mut(&design).unwrap().ready = Some(GameMs(5));
        assert_eq!(
            order(&mut world, LEA, 4),
            Err(Refusal::Fleet(FleetRefusal::NotDeveloped))
        );
        assert!(order(&mut world, LEA, 5).is_ok());
        assert_eq!(world.navy.model_name(Model::Custom(design)), "Igel");
        assert_eq!(world.navy.model_name(Model::Custom(99)), "d99");
        assert_eq!(world.navy.model_name(Model::Standard(Hull::Frigate)), "Fregatte");
        assert_eq!(world.navy.hull(Model::Custom(99)), None);
        assert_eq!(
            world.navy.stats(Model::Custom(99), rules(&settings, 0)),
            Stats::default()
        );
    }

    #[test]
    fn stance_and_priority_belong_to_the_owner() {
        let (mut world, settings, lea, _) = realms();
        let id = station(&mut world, LEA, lea, Hull::Frigate, 3);
        let stance = |world: &mut World, player| {
            fleet(
                world,
                &settings,
                0,
                FleetCommand::SetStance {
                    player,
                    fleet: id,
                    stance: Stance::Raid,
                },
            )
        };
        assert_eq!(stance(&mut world, TOM), Err(Refusal::Fleet(FleetRefusal::UnknownFleet)));
        assert!(stance(&mut world, LEA).is_ok());
        assert_eq!(world.navy.fleets[&id].stance, Stance::Raid);
        let focus = FleetCommand::SetFocus {
            player: LEA,
            fleet: id,
            focus: Focus::Towers,
        };
        assert_eq!(
            fleet(&mut world, &settings, 0, focus).unwrap(),
            FleetEvent::FocusSet {
                player: LEA,
                fleet: id,
                focus: Focus::Towers
            }
        );
        assert_eq!(world.navy.fleets[&id].focus, Focus::Towers);
        assert_eq!(
            world.navy.defence(lea, Some(LEA), rules(&settings, 0)),
            0,
            "a raider does not defend"
        );
    }

    #[test]
    fn the_ring_grows_level_by_level() {
        let (mut world, mut settings, lea, tom) = realms();
        let raise = |world: &mut World, settings: &Settings, moment, place| {
            fleet(
                world,
                settings,
                moment,
                FleetCommand::RaiseRing {
                    player: LEA,
                    world: place,
                },
            )
        };
        assert_eq!(
            world.navy.ring_price(lea, rules(&settings, 0)),
            Price {
                adamant: 8000,
                psikristall: 2400
            }
        );
        assert_eq!(
            raise(&mut world, &settings, 0, lea).unwrap(),
            FleetEvent::RingRaising {
                player: LEA,
                world: lea,
                level: 1,
                price: Price {
                    adamant: 8000,
                    psikristall: 2400
                },
                ready: GameMs(7_200_000)
            }
        );
        assert_eq!(stock(&world, lea, Good::Adamant), 1_000_000 - 8000);
        assert_eq!(
            raise(&mut world, &settings, 5, lea),
            Err(Refusal::Fleet(FleetRefusal::RingBusy))
        );
        world.advance(&settings, GameMs(7_199_999));
        assert_eq!(world.navy.rings[&lea].level, 0);
        world.advance(&settings, GameMs(7_200_000));
        assert_eq!(world.navy.rings[&lea].level, 1);
        assert_eq!(world.navy.ring_price(lea, rules(&settings, 0)).adamant, 12_000);
        assert_eq!(world.navy.defence(lea, Some(LEA), rules(&settings, 0)), 4 * 400);
        station(&mut world, LEA, lea, Hull::Interceptor, 10);
        assert_eq!(world.navy.defence(lea, Some(LEA), rules(&settings, 0)), 4 * 400 + 160);
        assert_eq!(world.navy.defence(lea, None, rules(&settings, 0)), 4 * 400);
        assert_eq!(
            raise(&mut world, &settings, 8_000_000, tom),
            Err(Refusal::Fleet(FleetRefusal::BadTarget))
        );
        settings
            .change(Param::FleetsRingLevels, 1, GameMs(8_000_000), true)
            .unwrap();
        assert_eq!(
            raise(&mut world, &settings, 8_000_000, lea),
            Err(Refusal::Fleet(FleetRefusal::RingBusy))
        );
        settings
            .change(Param::FleetsRingLevels, 2, GameMs(8_000_000), true)
            .unwrap();
        world
            .universe
            .planets
            .get_mut(&lea)
            .unwrap()
            .stock
            .insert(Good::Adamant, 11_999);
        assert_eq!(
            raise(&mut world, &settings, 8_000_000, lea),
            Err(Refusal::Fleet(FleetRefusal::CannotPay(Price {
                adamant: 12_000,
                psikristall: 3600
            })))
        );
        let ring = Ring {
            level: 1,
            lost: 9,
            raising: None,
        };
        assert_eq!(ring.lances(rules(&settings, 0)), 0);
    }

    /// A universe of two systems 3,000 units apart, one world each.
    fn line() -> (World, Settings, Place, Place) {
        let (mut world, settings, lea, tom) = realms();
        for (place, east) in [(lea, 0), (tom, 3000)] {
            world
                .universe
                .systems
                .insert(place.system_ref(), StarSystem { east, south: 0 });
        }
        (world, settings, lea, tom)
    }

    #[test]
    fn distance_is_measured_between_systems() {
        let (mut world, _, lea, tom) = line();
        assert_eq!(distance(&world.universe, lea, tom), 3000);
        world
            .universe
            .systems
            .insert(tom.system_ref(), StarSystem { east: 300, south: 400 });
        assert_eq!(distance(&world.universe, tom, lea), 500);
        let nowhere = Place {
            galaxy: 99,
            system: 1,
            position: 1,
        };
        assert_eq!(distance(&world.universe, lea, nowhere), 0);
    }

    #[test]
    fn a_flight_costs_time_and_promethium() {
        let (mut world, settings, lea, tom) = line();
        let id = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let speed = world.navy.speed(&world.navy.fleets[&id], rules(&settings, 0));
        assert_eq!(speed, 1000 * (1000 + 150) / 1000);
        let (span, fuel) = world
            .navy
            .flight(&world.navy.fleets[&id], tom, &world.universe, rules(&settings, 0));
        assert_eq!(span, 3000 * 3_600_000 / 1150);
        assert_eq!(fuel, 10 * 4 * 3000 * 10 / 1000);
        let launched = fleet(
            &mut world,
            &settings,
            100,
            FleetCommand::Launch {
                player: LEA,
                fleet: id,
                target: tom,
                mission: Mission::Assault,
            },
        )
        .unwrap();
        assert_eq!(
            launched,
            FleetEvent::Launched {
                player: LEA,
                fleet: id,
                target: tom,
                mission: Mission::Assault,
                arrive: GameMs(100 + span),
                fuel
            }
        );
        assert_eq!(stock(&world, lea, Good::Promethium), 100_000 - fuel);
        assert_eq!(world.navy.next_due(), Some(GameMs(100 + span)));
        let again = FleetCommand::Launch {
            player: LEA,
            fleet: id,
            target: tom,
            mission: Mission::Assault,
        };
        assert_eq!(
            fleet(&mut world, &settings, 200, again),
            Err(Refusal::Fleet(FleetRefusal::Busy))
        );
        let mut near = world.clone();
        near.universe
            .systems
            .insert(tom.system_ref(), StarSystem { east: 1, south: 0 });
        let (short, _) = near
            .navy
            .flight(&near.navy.fleets[&id], tom, &near.universe, rules(&settings, 0));
        assert_eq!(short, 600_000, "never shorter than the shortest flight");
    }

    #[test]
    fn a_grumbling_marshal_lengthens_a_flight() {
        let (mut world, settings, lea, tom) = line();
        let id = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let advisor = crate::politics::realm_mut(&mut world, LEA)
            .council
            .get_mut(&crate::politics::Office::Marshal)
            .unwrap();
        advisor.loyalty = settings.value(Param::PoliticsLoyaltyOutput, GameMs(0)) - 1;
        let (span, _) = world
            .navy
            .flight(&world.navy.fleets[&id], tom, &world.universe, rules(&settings, 0));
        let launched = fleet(
            &mut world,
            &settings,
            100,
            FleetCommand::Launch {
                player: LEA,
                fleet: id,
                target: tom,
                mission: Mission::Assault,
            },
        )
        .unwrap();
        let FleetEvent::Launched { arrive, .. } = launched else {
            panic!("not launched: {launched:?}")
        };
        let slower = span * settings.value(Param::PoliticsOutputMalus, GameMs(0)) / PER_MILLE;
        assert_eq!(arrive, GameMs(100 + span + slower));
    }

    #[test]
    fn a_launch_needs_a_fitting_target_and_fuel() {
        let (mut world, settings, lea, tom) = line();
        let id = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let launch = |world: &mut World, player, target, mission| {
            fleet(
                world,
                &settings,
                0,
                FleetCommand::Launch {
                    player,
                    fleet: id,
                    target,
                    mission,
                },
            )
        };
        let refused = |reason| Err(Refusal::Fleet(reason));
        assert_eq!(
            launch(&mut world, TOM, tom, Mission::Assault),
            refused(FleetRefusal::UnknownFleet)
        );
        assert_eq!(
            launch(&mut world, LEA, tom, Mission::Station),
            refused(FleetRefusal::BadTarget)
        );
        assert_eq!(
            launch(&mut world, LEA, tom, Mission::Return),
            refused(FleetRefusal::BadTarget)
        );
        assert_eq!(
            launch(&mut world, LEA, lea, Mission::Station),
            refused(FleetRefusal::BadTarget)
        );
        let nowhere = Place {
            galaxy: 99,
            system: 1,
            position: 1,
        };
        assert_eq!(
            launch(&mut world, LEA, nowhere, Mission::Assault),
            refused(FleetRefusal::BadTarget)
        );
        world
            .universe
            .planets
            .get_mut(&lea)
            .unwrap()
            .stock
            .insert(Good::Promethium, 1199);
        assert_eq!(
            launch(&mut world, LEA, tom, Mission::Assault),
            refused(FleetRefusal::NoFuel(1200))
        );
        world.universe.grant(lea, None);
        assert_eq!(
            launch(&mut world, LEA, tom, Mission::Assault),
            refused(FleetRefusal::NoFuel(1200))
        );
        world.universe.grant(lea, Some(LEA));
        world.navy.fleets.get_mut(&id).unwrap().ships.clear();
        assert_eq!(
            launch(&mut world, LEA, tom, Mission::Assault),
            refused(FleetRefusal::Busy)
        );
    }

    #[test]
    fn a_fleet_moves_to_an_own_world_and_stays() {
        let (mut world, settings, lea, tom) = line();
        world.universe.grant(tom, Some(LEA));
        let id = station(&mut world, LEA, lea, Hull::Interceptor, 4);
        let FleetEvent::Launched { arrive, .. } = fleet(
            &mut world,
            &settings,
            0,
            FleetCommand::Launch {
                player: LEA,
                fleet: id,
                target: tom,
                mission: Mission::Station,
            },
        )
        .unwrap() else {
            panic!()
        };
        assert_eq!(
            fleet(
                &mut world,
                &settings,
                5,
                FleetCommand::Recall { player: LEA, fleet: id }
            ),
            Err(Refusal::Fleet(FleetRefusal::NotFlying)),
            "only an attack turns back"
        );
        world.advance(&settings, arrive);
        let moved = &world.navy.fleets[&id];
        assert_eq!((moved.place, moved.home, &moved.task), (tom, lea, &Task::Idle));
        assert_eq!(world.navy.battles.len(), 0);
        assert_eq!(
            fleet(
                &mut world,
                &settings,
                arrive.0,
                FleetCommand::Recall { player: LEA, fleet: id }
            ),
            Err(Refusal::Fleet(FleetRefusal::NotFlying))
        );
    }

    #[test]
    fn a_recalled_attack_flies_home_as_long_as_it_flew() {
        let (mut world, settings, lea, tom) = line();
        let id = station(&mut world, LEA, lea, Hull::Interceptor, 4);
        let launch = FleetCommand::Launch {
            player: LEA,
            fleet: id,
            target: tom,
            mission: Mission::Assault,
        };
        fleet(&mut world, &settings, 1000, launch).unwrap();
        assert_eq!(
            fleet(
                &mut world,
                &settings,
                5000,
                FleetCommand::Recall { player: LEA, fleet: id }
            )
            .unwrap(),
            FleetEvent::Recalled {
                player: LEA,
                fleet: id,
                arrive: GameMs(9000)
            }
        );
        world.advance(&settings, GameMs(9000));
        let back = &world.navy.fleets[&id];
        assert_eq!((back.place, &back.task), (lea, &Task::Idle));
        assert_eq!((world.navy.battles.len(), world.navy.reports.len()), (0, 0));
    }

    fn attack(world: &mut World, settings: &Settings, id: u32, target: Place) -> GameMs {
        let launched = fleet(
            world,
            settings,
            0,
            FleetCommand::Launch {
                player: LEA,
                fleet: id,
                target,
                mission: Mission::Assault,
            },
        )
        .unwrap();
        let FleetEvent::Launched { arrive, .. } = launched else {
            panic!()
        };
        arrive
    }

    #[test]
    fn an_undefended_world_is_plundered_and_the_loot_flies_home() {
        let (mut world, settings, lea, tom) = line();
        let id = station(&mut world, LEA, lea, Hull::Frigate, 10);
        world
            .universe
            .planets
            .get_mut(&tom)
            .unwrap()
            .stock
            .insert(Good::Psikristall, 1001);
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, arrive);
        assert_eq!(world.navy.battles.len(), 0, "nothing defends: over in the first round");
        let report = &world.navy.reports[&LEA][0];
        assert_eq!(report.outcome, Outcome::AttackerWon);
        assert_eq!(
            (report.rounds, report.lost, report.lances_lost),
            (1, Losses::default(), 0)
        );
        assert_eq!(report.ended, arrive);
        assert_eq!(world.navy.reports[&TOM], vec![report.clone()]);
        assert_eq!(
            report.loot,
            BTreeMap::from([
                (Good::Adamant, 300_000),
                (Good::Psikristall, 300),
                (Good::Promethium, 30_000)
            ])
        );
        assert_eq!(stock(&world, tom, Good::Psikristall), 701);
        let seen = &world.navy.sightings[&LEA][&tom];
        assert_eq!((seen.seen, seen.lances, seen.attack), (arrive, 0, 0));
        let Task::Flight(back) = &world.navy.fleets[&id].task else {
            panic!()
        };
        assert_eq!((back.mission, back.target, back.depart), (Mission::Return, lea, arrive));
        let home = back.arrive;
        let before = stock(&world, lea, Good::Adamant);
        world.advance(&settings, home);
        assert_eq!(stock(&world, lea, Good::Adamant), before + 300_000);
        assert_eq!(world.navy.fleets[&id].task, Task::Idle);
    }

    #[test]
    fn loot_is_lost_when_the_home_fell() {
        let (mut world, settings, lea, tom) = line();
        let id = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, arrive);
        world.universe.grant(lea, Some(TOM));
        let before = stock(&world, lea, Good::Adamant);
        world.advance(&settings, GameMs(arrive.0 * 3));
        assert_eq!(stock(&world, lea, Good::Adamant), before);
    }

    #[test]
    fn a_strong_ring_destroys_the_attackers() {
        let (mut world, settings, lea, tom) = line();
        world.navy.rings.insert(
            tom,
            Ring {
                level: 10,
                lost: 0,
                raising: None,
            },
        );
        let defender = station(&mut world, TOM, tom, Hull::Interceptor, 5);
        let id = station(&mut world, LEA, lea, Hull::Interceptor, 20);
        world.navy.fleets.get_mut(&id).unwrap().commander = Some(Commander {
            name: "Varek Sunde".to_owned(),
            doctrine: Doctrine::Bold,
            character: "ehrgeizig".to_owned(),
            level: 1,
            renown: 0,
            facts: Vec::new(),
        });
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, arrive);
        assert!(
            !world.navy.fleets.contains_key(&id),
            "40 lances at 400 against 20 hulls of 400"
        );
        let report = &world.navy.reports[&TOM][0];
        assert_eq!(report.outcome, Outcome::DefenderHeld);
        assert_eq!(report.lost.attacker, 20);
        assert_eq!(report.rounds, 1);
        assert_eq!(world.navy.fleets[&defender].task, Task::Idle);
        assert_eq!(report.loot.len(), 0);
    }

    #[test]
    fn a_cautious_commander_retreats_and_the_ring_keeps_its_scars() {
        let (mut world, settings, lea, tom) = line();
        world.navy.rings.insert(
            tom,
            Ring {
                level: 1,
                lost: 0,
                raising: None,
            },
        );
        // 4 lances at 400 kill 4 interceptors a round; 10 interceptors at 16
        // wear the lances down.
        let id = station(&mut world, LEA, lea, Hull::Interceptor, 10);
        world.navy.fleets.get_mut(&id).unwrap().commander = Some(Commander {
            name: "Ysolde Karn".to_owned(),
            doctrine: Doctrine::Cautious,
            character: "loyal".to_owned(),
            level: 1,
            renown: 10,
            facts: Vec::new(),
        });
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, arrive);
        let left = &world.navy.fleets[&id];
        assert_eq!(left.size(), 6);
        let Task::Flight(back) = &left.task else {
            panic!("{:?}", left.task)
        };
        assert_eq!(back.mission, Mission::Return);
        assert_eq!(back.loot.len(), 0);
        let report = &world.navy.reports[&LEA][0];
        assert_eq!(report.outcome, Outcome::DefenderHeld);
        assert_eq!(
            report.lost,
            Losses {
                attacker: 4,
                defender: 0
            }
        );
        assert_eq!(
            left.commander.as_ref().unwrap().renown,
            10,
            "a retreat is no battle won or held"
        );
    }

    #[test]
    fn a_battle_runs_its_rounds_and_ends_undecided() {
        let (mut world, mut settings, lea, tom) = line();
        settings.change(Param::FleetsBattleRounds, 3, GameMs(0), true).unwrap();
        let defender = station(&mut world, TOM, tom, Hull::Cathedral, 1);
        let id = station(&mut world, LEA, lea, Hull::Cathedral, 1);
        world.navy.fleets.get_mut(&id).unwrap().commander = Some(Commander {
            name: "Hadrun Pell".to_owned(),
            doctrine: Doctrine::Bold,
            character: "eigensinnig".to_owned(),
            level: 1,
            renown: 0,
            facts: Vec::new(),
        });
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, arrive);
        let (fight, battle) = world.navy.battles.iter().next().unwrap();
        assert_eq!((battle.round, battle.next), (1, GameMs(arrive.0 + 3_600_000)));
        assert_eq!(battle.start, BTreeMap::from([(defender, 1), (id, 1)]));
        assert_eq!(world.navy.fleets[&defender].task, Task::Battle(*fight));
        assert_eq!(world.navy.next_due(), Some(GameMs(arrive.0 + 3_600_000)));
        let mut stepwise = world.clone();
        for round in 1..=2 {
            stepwise.advance(&settings, GameMs(arrive.0 + round * 3_600_000));
        }
        world.advance(&settings, GameMs(arrive.0 + 2 * 3_600_000));
        assert_eq!(world, stepwise, "advancing in steps or at once is the same");
        assert_eq!(world.navy.battles.len(), 0);
        let report = &world.navy.reports[&LEA][0];
        assert_eq!((report.outcome, report.rounds), (Outcome::Undecided, 3));
        assert_eq!(world.navy.fleets[&id].commander.as_ref().unwrap().renown, 45);
        assert_eq!(world.navy.fleets[&defender].task, Task::Idle);
        assert!(matches!(world.navy.fleets[&id].task, Task::Flight(_)));
    }

    #[test]
    fn a_second_fleet_joins_the_battle_of_its_realm() {
        let (mut world, settings, lea, tom) = line();
        station(&mut world, TOM, tom, Hull::Cathedral, 3);
        let first = station(&mut world, LEA, lea, Hull::Frigate, 2);
        let second = station(&mut world, LEA, lea, Hull::Frigate, 3);
        world.navy.fleets.get_mut(&second).unwrap().focus = Focus::Large;
        let arrive = attack(&mut world, &settings, first, tom);
        attack(&mut world, &settings, second, tom);
        world.advance(&settings, GameMs(arrive.0));
        assert_eq!(world.navy.battles.len(), 1);
        let battle = world.navy.battles.values().next().unwrap();
        assert!(battle.start.contains_key(&first) && battle.start.contains_key(&second));
    }

    #[test]
    fn the_priority_picks_the_targets() {
        let (mut world, settings, lea, tom) = line();
        let small = station(&mut world, TOM, tom, Hull::Interceptor, 500);
        let large = station(&mut world, TOM, tom, Hull::Cathedral, 1);
        let id = station(&mut world, LEA, lea, Hull::Cathedral, 20);
        world.navy.fleets.get_mut(&id).unwrap().focus = Focus::Large;
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, arrive);
        assert!(!world.navy.fleets.contains_key(&large), "the capital ship goes first");
        assert!(world.navy.fleets.contains_key(&small));
        assert!(world.navy.fleets[&small].size() < 500);
    }

    #[test]
    fn reports_are_kept_up_to_their_limit() {
        let (mut world, mut settings, lea, tom) = line();
        settings.change(Param::FleetsReportsKept, 2, GameMs(0), true).unwrap();
        let id = station(&mut world, LEA, lea, Hull::Interceptor, 5);
        for _ in 0..3 {
            let moment = world.settled.0.max(world.navy.next_due().map_or(0, |due| due.0));
            let launched = fleet(
                &mut world,
                &settings,
                moment,
                FleetCommand::Launch {
                    player: LEA,
                    fleet: id,
                    target: tom,
                    mission: Mission::Assault,
                },
            )
            .unwrap();
            let FleetEvent::Launched { arrive, .. } = launched else {
                panic!()
            };
            world.advance(&settings, arrive);
            let Task::Flight(back) = world.navy.fleets[&id].task.clone() else {
                panic!()
            };
            world.advance(&settings, back.arrive);
        }
        assert_eq!(world.navy.reports[&LEA].len(), 2);
        assert!(world.navy.reports[&LEA][0].ended < world.navy.reports[&LEA][1].ended);
    }

    #[test]
    fn an_attack_on_a_free_world_takes_nothing() {
        let (mut world, settings, lea, tom) = line();
        world.universe.grant(tom, None);
        let id = station(&mut world, LEA, lea, Hull::Interceptor, 5);
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, arrive);
        let report = &world.navy.reports[&LEA][0];
        assert_eq!((report.outcome, report.defender), (Outcome::AttackerWon, None));
        assert_eq!(report.loot.len(), 0);
        assert!(!world.navy.reports.contains_key(&TOM));
    }

    #[test]
    fn commands_name_their_player() {
        let commands = [
            FleetCommand::Recall { player: TOM, fleet: 1 },
            FleetCommand::Develop { player: TOM, design: 1 },
        ];
        for command in commands {
            assert_eq!(command.player(), TOM);
        }
        let event = FleetEvent::Recalled {
            player: TOM,
            fleet: 1,
            arrive: GameMs(0),
        };
        assert_eq!(event.player(), TOM);
        assert_eq!(
            Refusal::Fleet(FleetRefusal::NoFuel(5)).to_string(),
            "Zu wenig Promethium: 5 nötig"
        );
    }

    #[test]
    fn an_order_counts_its_ships_by_time() {
        let order = Order {
            owner: LEA,
            world: Place {
                galaxy: 1,
                system: 1,
                position: 1,
            },
            model: Model::Standard(Hull::Frigate),
            count: 3,
            delivered: 0,
            start: GameMs(100),
            each_ms: 10,
        };
        assert_eq!(order.done_by(GameMs(99)), 0);
        assert_eq!(order.done_by(GameMs(109)), 0);
        assert_eq!(order.done_by(GameMs(110)), 1);
        assert_eq!(order.done_by(GameMs(1000)), 3);
        assert_eq!(order.finish(), GameMs(130));
    }

    #[test]
    fn the_forecast_plays_the_known_defence() {
        let (mut world, settings, lea, _) = line();
        let id = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let rules = rules(&settings, 0);
        let empty = Sighting {
            seen: GameMs(0),
            lances: 0,
            ships: BTreeMap::new(),
            attack: 0,
        };
        let navy = &world.navy;
        let frigates = &navy.fleets[&id];
        assert_eq!(
            navy.forecast(frigates, &empty, rules),
            Forecast {
                outcome: Outcome::AttackerWon,
                rounds: 1,
                lost: 0
            }
        );
        let ring = Sighting {
            lances: 40,
            ..empty.clone()
        };
        let lost = navy.forecast(frigates, &ring, rules);
        assert_eq!(lost.outcome, Outcome::DefenderHeld);
        assert_eq!((lost.rounds, lost.lost), (1, 5), "balanced: retreat at half");
        let mut bold = frigates.clone();
        bold.commander = Some(Commander {
            name: "Kühn".to_owned(),
            doctrine: Doctrine::Bold,
            character: String::new(),
            level: 1,
            renown: 0,
            facts: Vec::new(),
        });
        let crushed = navy.forecast(&bold, &ring, rules);
        assert_eq!((crushed.outcome, crushed.lost), (Outcome::DefenderHeld, 10));
        let even = Sighting {
            ships: BTreeMap::from([(Hull::Cathedral, 1)]),
            ..empty.clone()
        };
        let mut capital = bold.clone();
        capital.ships = BTreeMap::from([(Model::Standard(Hull::Cathedral), 1)]);
        let stalled = navy.forecast(&capital, &even, rules);
        assert_eq!((stalled.outcome, stalled.rounds), (Outcome::Undecided, 6));
        let mut mixed = bold;
        mixed.ships.insert(Model::Standard(Hull::Cathedral), 2);
        assert_eq!(navy.forecast(&mixed, &even, rules).outcome, Outcome::AttackerWon);
    }

    #[test]
    fn supply_reaches_as_far_as_its_range() {
        let (mut world, mut settings, lea, tom) = line();
        let id = station(&mut world, LEA, tom, Hull::Frigate, 1);
        let fleet = world.navy.fleets[&id].clone();
        assert_eq!(
            world.navy.supplied(&fleet, &world.universe, rules(&settings, 0)),
            Some(lea)
        );
        settings
            .change(Param::FleetsSupplyRange, 2999, GameMs(0), true)
            .unwrap();
        assert_eq!(world.navy.supplied(&fleet, &world.universe, rules(&settings, 0)), None);
        world.universe.grant(tom, Some(LEA));
        assert_eq!(
            world.navy.supplied(&fleet, &world.universe, rules(&settings, 0)),
            Some(tom)
        );
    }

    #[test]
    fn test_data_takes_the_next_id() {
        let mut navy = Navy::default();
        let design = navy.add_design(Design {
            owner: LEA,
            name: "Igel".to_owned(),
            hull: Hull::Interceptor,
            parts: design::Parts::new(),
            ordered: None,
            ready: None,
        });
        assert_eq!((design, navy.last_id), (1, 1));
        assert_eq!(navy.designs[&1].name, "Igel");
    }

    #[test]
    fn the_names_of_stances_and_doctrines() {
        let stances: Vec<(&str, &str)> = Stance::ALL
            .iter()
            .map(|stance| (stance.label(), stance.meaning()))
            .collect();
        assert_eq!(
            stances,
            vec![
                ("Halten", "bleibt am Ort und verteidigt"),
                ("Geleit", "schützt Routen und Frachter und verteidigt"),
                ("Raubzug", "plündert Routen, meidet die Schlacht und verteidigt nicht"),
                ("Belagern", "stützt Landeinheiten und bindet die Verteidigung"),
            ]
        );
        assert_eq!(
            [Doctrine::Cautious, Doctrine::Balanced, Doctrine::Bold].map(Doctrine::label),
            ["vorsichtig", "ausgewogen", "kühn"]
        );
    }

    #[test]
    fn an_order_before_its_start_has_nothing_done() {
        let order = Order {
            owner: LEA,
            world: Place {
                galaxy: 1,
                system: 1,
                position: 1,
            },
            model: Model::Standard(Hull::Frigate),
            count: 3,
            delivered: 0,
            start: GameMs(100),
            each_ms: 10,
        };
        assert_eq!(order.done_by(GameMs(80)), 0);
        assert_eq!(order.done_by(GameMs(100)), 0);
    }

    #[test]
    fn an_empty_entry_does_not_slow_a_fleet() {
        let (mut world, settings, lea, _) = line();
        let id = station(&mut world, LEA, lea, Hull::Interceptor, 3);
        world
            .navy
            .fleets
            .get_mut(&id)
            .unwrap()
            .ships
            .insert(Model::Standard(Hull::Mothership), 0);
        let fleet = &world.navy.fleets[&id];
        assert_eq!(world.navy.speed(fleet, rules(&settings, 0)), 1875);
        let empty = Fleet {
            ships: BTreeMap::new(),
            ..fleet.clone()
        };
        assert_eq!(world.navy.speed(&empty, rules(&settings, 0)), 0);
    }

    #[test]
    fn the_fleets_of_a_player_are_only_theirs() {
        let (mut world, _, lea, tom) = line();
        let own = station(&mut world, LEA, lea, Hull::Interceptor, 3);
        station(&mut world, TOM, tom, Hull::Interceptor, 3);
        let listed: Vec<u32> = world.navy.fleets_of(LEA).map(|(id, _)| *id).collect();
        assert_eq!(listed, vec![own]);
    }

    #[test]
    fn an_order_may_reach_its_limit_and_a_launch_its_last_promethium() {
        let (mut world, mut settings, lea, tom) = line();
        settings.change(Param::FleetsOrderMaxShips, 2, GameMs(0), true).unwrap();
        let order = FleetCommand::OrderShips {
            player: LEA,
            world: lea,
            model: Model::Standard(Hull::Interceptor),
            count: 2,
        };
        assert!(fleet(&mut world, &settings, 0, order).is_ok());
        let id = station(&mut world, LEA, lea, Hull::Frigate, 10);
        world
            .universe
            .planets
            .get_mut(&lea)
            .unwrap()
            .stock
            .insert(Good::Promethium, 1200);
        let launch = FleetCommand::Launch {
            player: LEA,
            fleet: id,
            target: tom,
            mission: Mission::Assault,
        };
        assert!(fleet(&mut world, &settings, 0, launch).is_ok());
        assert_eq!(stock(&world, lea, Good::Promethium), 0);
    }

    #[test]
    fn new_ships_find_only_the_idle_home_fleet_of_their_owner() {
        let (mut world, settings, lea, tom) = line();
        let decoys = [
            station(&mut world, TOM, lea, Hull::Interceptor, 1),
            station(&mut world, LEA, tom, Hull::Interceptor, 1),
            station(&mut world, LEA, lea, Hull::Interceptor, 1),
            station(&mut world, LEA, lea, Hull::Interceptor, 1),
        ];
        world.navy.fleets.get_mut(&decoys[1]).unwrap().place = lea;
        world.navy.fleets.get_mut(&decoys[2]).unwrap().place = tom;
        world.navy.fleets.get_mut(&decoys[3]).unwrap().task = Task::Battle(99);
        let order = FleetCommand::OrderShips {
            player: LEA,
            world: lea,
            model: Model::Standard(Hull::Frigate),
            count: 1,
        };
        fleet(&mut world, &settings, 0, order).unwrap();
        world.advance(&settings, GameMs(300_000));
        assert_eq!(world.navy.fleets.len(), 5);
        for decoy in decoys {
            assert!(
                !world.navy.fleets[&decoy]
                    .ships
                    .contains_key(&Model::Standard(Hull::Frigate))
            );
        }
    }

    #[test]
    fn a_later_flight_waits_for_its_own_arrival() {
        let (mut world, settings, lea, tom) = line();
        let slow = station(&mut world, LEA, lea, Hull::Cathedral, 1);
        let fast = station(&mut world, LEA, lea, Hull::Interceptor, 1);
        world.universe.grant(tom, Some(LEA));
        let mut arrivals = Vec::new();
        for id in [slow, fast] {
            let launched = fleet(
                &mut world,
                &settings,
                0,
                FleetCommand::Launch {
                    player: LEA,
                    fleet: id,
                    target: tom,
                    mission: Mission::Station,
                },
            )
            .unwrap();
            let FleetEvent::Launched { arrive, .. } = launched else {
                panic!()
            };
            arrivals.push(arrive);
        }
        assert!(arrivals[1] < arrivals[0]);
        world.advance(&settings, arrivals[1]);
        assert_eq!(world.navy.fleets[&fast].task, Task::Idle);
        assert!(matches!(world.navy.fleets[&slow].task, Task::Flight(_)));
    }

    #[test]
    fn battles_at_two_worlds_stay_apart() {
        let (mut world, settings, lea, tom) = line();
        let other = *world
            .universe
            .planets
            .iter()
            .find(|(place, planet)| planet.owner.is_none() && place.system_ref() == tom.system_ref())
            .or_else(|| world.universe.planets.iter().find(|(_, planet)| planet.owner.is_none()))
            .unwrap()
            .0;
        world
            .universe
            .systems
            .insert(other.system_ref(), StarSystem { east: 3000, south: 0 });
        world.universe.grant(other, Some(TOM));
        for place in [tom, other] {
            station(&mut world, TOM, place, Hull::Cathedral, 1);
        }
        let first = station(&mut world, LEA, lea, Hull::Cathedral, 1);
        let second = station(&mut world, LEA, lea, Hull::Cathedral, 1);
        let arrive = attack(&mut world, &settings, first, tom);
        let other_arrive = attack(&mut world, &settings, second, other);
        world.advance(&settings, arrive.max(other_arrive));
        assert_eq!(world.navy.battles.len(), 2);
    }

    #[test]
    fn the_report_counts_the_ships_of_the_defender() {
        let (mut world, settings, lea, tom) = line();
        station(&mut world, TOM, tom, Hull::Interceptor, 1);
        let id = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, arrive);
        let report = &world.navy.reports[&LEA][0];
        assert_eq!(
            (report.outcome, report.lost, report.lances_lost),
            (
                Outcome::AttackerWon,
                Losses {
                    attacker: 0,
                    defender: 1
                },
                0
            )
        );
    }

    #[test]
    fn supply_prefers_the_world_the_fleet_stands_at() {
        let (mut world, settings, lea, _) = line();
        let planet = world.universe.planets[&lea].clone();
        let beside = Place {
            position: lea.position + 50,
            ..lea
        };
        world.universe.planets.insert(beside, planet);
        let id = station(&mut world, LEA, beside, Hull::Frigate, 1);
        let fleet = world.navy.fleets[&id].clone();
        assert_eq!(
            world.navy.supplied(&fleet, &world.universe, rules(&settings, 0)),
            Some(beside)
        );
    }

    #[test]
    fn a_wiped_model_leaves_the_fleet() {
        let (mut world, _, lea, _) = line();
        let id = station(&mut world, LEA, lea, Hull::Frigate, 3);
        world
            .navy
            .fleets
            .get_mut(&id)
            .unwrap()
            .ships
            .insert(Model::Standard(Hull::Interceptor), 5);
        let group = |model: &str, count| Group {
            key: format!("{id}:{model}"),
            class: Class::Small,
            count,
            attack: 1,
            shield: 0,
            structure: 1,
        };
        let before = [(id, group("aj", 5)), (id, group("fr", 3))];
        world.navy.apply_losses(&before, &[group("aj", 0), group("fr", 2)]);
        assert_eq!(
            world.navy.fleets[&id].ships,
            BTreeMap::from([(Model::Standard(Hull::Frigate), 2)])
        );
    }

    #[test]
    fn only_attackers_of_this_battle_over_their_limit_retreat() {
        let (mut world, settings, lea, tom) = line();
        let mut place = |owner, ships, task| {
            let id = station(&mut world, owner, lea, Hull::Frigate, ships);
            world.navy.fleets.get_mut(&id).unwrap().task = task;
            id
        };
        let light = place(LEA, 8, Task::Battle(7));
        let defender = place(TOM, 2, Task::Battle(7));
        let elsewhere = place(LEA, 2, Task::Idle);
        let beaten = place(LEA, 4, Task::Battle(7));
        let fight = Battle {
            place: tom,
            attacker: LEA,
            defender: Some(TOM),
            begun: GameMs(0),
            round: 1,
            next: GameMs(0),
            start: [light, defender, elsewhere, beaten]
                .into_iter()
                .map(|fleet| (fleet, 10))
                .collect(),
            lances: 0,
            wear: BTreeMap::new(),
            lost: Losses::default(),
            orders: BTreeMap::new(),
            allies: std::collections::BTreeSet::new(),
        };
        world.navy.retreat(7, &fight, rules(&settings, 0), &world.universe);
        let tasks: Vec<bool> = [light, defender, elsewhere, beaten]
            .iter()
            .map(|fleet| matches!(world.navy.fleets[fleet].task, Task::Flight(_)))
            .collect();
        assert_eq!(tasks, [false, false, false, true]);
    }

    #[test]
    fn no_stock_no_loot() {
        let (mut world, settings, lea, tom) = line();
        let id = station(&mut world, LEA, lea, Hull::Frigate, 10);
        world
            .universe
            .planets
            .get_mut(&tom)
            .unwrap()
            .stock
            .insert(Good::Promethium, 0);
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, arrive);
        let report = &world.navy.reports[&LEA][0];
        assert!(!report.loot.contains_key(&Good::Promethium));
        assert_eq!(stock(&world, tom, Good::Promethium), 0);
    }

    #[test]
    fn the_report_counts_the_lost_lances() {
        let (mut world, settings, lea, tom) = line();
        world.navy.rings.insert(
            tom,
            Ring {
                level: 2,
                lost: 0,
                raising: None,
            },
        );
        let id = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, GameMs(arrive.0 + 100_000_000));
        let report = &world.navy.reports[&LEA][0];
        assert_eq!((report.outcome, report.lances_lost), (Outcome::Undecided, 4));
    }

    #[test]
    fn hulls_at_add_up_the_defenders() {
        let (mut world, _, lea, _) = line();
        station(&mut world, LEA, lea, Hull::Frigate, 3);
        station(&mut world, LEA, lea, Hull::Frigate, 4);
        station(&mut world, LEA, lea, Hull::Hunter, 2);
        assert_eq!(
            world.navy.hulls_at(lea, TOM),
            BTreeMap::from([(Hull::Frigate, 7), (Hull::Hunter, 2)])
        );
    }

    #[test]
    fn the_forecast_holds_on_below_the_retreat_limit() {
        let (mut world, settings, lea, _) = line();
        let id = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let seen = Sighting {
            seen: GameMs(0),
            lances: 12,
            ships: BTreeMap::new(),
            attack: 0,
        };
        assert_eq!(
            world.navy.forecast(&world.navy.fleets[&id], &seen, rules(&settings, 0)),
            Forecast {
                outcome: Outcome::Undecided,
                rounds: 6,
                lost: 3
            }
        );
    }

    #[test]
    fn distance_counts_both_axes() {
        let (mut world, _, lea, tom) = line();
        world
            .universe
            .systems
            .insert(lea.system_ref(), StarSystem { east: 0, south: 100 });
        world
            .universe
            .systems
            .insert(tom.system_ref(), StarSystem { east: 0, south: 400 });
        assert_eq!(distance(&world.universe, lea, tom), 300);
    }

    #[test]
    fn a_fleet_command_belongs_to_the_fleets() {
        let command = Command::Fleet(FleetCommand::Recall { player: LEA, fleet: 1 });
        assert_eq!(command.system(), Some(crate::System::Fleets));
    }

    fn ring_at(world: &mut World, place: Place, level: i64) {
        world.navy.rings.insert(
            place,
            Ring {
                level,
                lost: 0,
                raising: None,
            },
        );
    }

    fn order(
        world: &mut World,
        settings: &Settings,
        moment: i64,
        battle: u32,
        sheet: Sheet,
    ) -> Result<FleetEvent, Refusal> {
        fleet(
            world,
            settings,
            moment,
            FleetCommand::OrderBattle {
                player: LEA,
                battle,
                sheet,
            },
        )
    }

    fn ring_battle(hold: bool) -> (World, Settings, u32, GameMs) {
        let (mut world, settings, lea, tom) = line();
        ring_at(&mut world, tom, 1);
        let id = station(&mut world, LEA, lea, Hull::Interceptor, 10);
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, arrive);
        let battle = *world.navy.battles.keys().next().unwrap();
        assert_eq!(
            (world.navy.battles[&battle].round, world.navy.fleets[&id].size()),
            (1, 6)
        );
        if hold {
            let event = order(
                &mut world,
                &settings,
                arrive.0,
                battle,
                Sheet {
                    from: 99,
                    hold: true,
                    ..Sheet::default()
                },
            )
            .unwrap();
            assert_eq!(
                event,
                FleetEvent::BattleOrdered {
                    player: LEA,
                    battle,
                    sheet: Sheet {
                        from: 2,
                        hold: true,
                        ..Sheet::default()
                    }
                }
            );
        }
        world.advance(&settings, GameMs(arrive.0 + 100_000_000));
        (world, settings, id, arrive)
    }

    #[test]
    fn without_orders_the_doctrine_retreats() {
        let (world, _, id, _) = ring_battle(false);
        let report = &world.navy.reports[&LEA][0];
        assert_eq!((report.rounds, report.outcome), (2, Outcome::DefenderHeld));
        assert_eq!(world.navy.fleets[&id].size(), 1, "one interceptor came home");
    }

    #[test]
    fn to_the_bitter_end_nobody_retreats() {
        let (world, _, id, _) = ring_battle(true);
        let report = &world.navy.reports[&LEA][0];
        assert_eq!((report.rounds, report.lost.attacker), (3, 10));
        assert!(!world.navy.fleets.contains_key(&id));
    }

    #[test]
    fn only_a_fighter_gives_orders() {
        let (mut world, settings, lea, tom) = line();
        ring_at(&mut world, tom, 1);
        let id = station(&mut world, LEA, lea, Hull::Interceptor, 10);
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, arrive);
        let battle = *world.navy.battles.keys().next().unwrap();
        assert_eq!(
            order(&mut world, &settings, arrive.0, battle + 1, Sheet::default()),
            Err(Refusal::Fleet(FleetRefusal::NotInBattle))
        );
        let refused = fleet(
            &mut world,
            &settings,
            arrive.0,
            FleetCommand::OrderBattle {
                player: TOM,
                battle,
                sheet: Sheet::default(),
            },
        );
        assert_eq!(refused, Err(Refusal::Fleet(FleetRefusal::NotInBattle)));
    }

    #[test]
    fn an_order_holds_from_the_coming_round() {
        let mut fight = Battle {
            place: Place {
                galaxy: 1,
                system: 1,
                position: 1,
            },
            attacker: LEA,
            defender: None,
            begun: GameMs(0),
            round: 2,
            next: GameMs(0),
            start: BTreeMap::new(),
            lances: 0,
            wear: BTreeMap::new(),
            lost: Losses::default(),
            orders: BTreeMap::new(),
            allies: std::collections::BTreeSet::new(),
        };
        let later = Sheet {
            from: 4,
            ..Sheet::default()
        };
        fight.orders.insert(LEA, later);
        assert_eq!(fight.coming(), 3);
        assert_eq!(fight.sheet(LEA), None);
        fight.round = 3;
        assert_eq!(fight.sheet(LEA), Some(&later));
    }

    #[test]
    fn guests_guard_the_world_they_stand_at_and_hear_of_it() {
        let (mut world, settings, lea, tom) = line();
        let guest = PlayerId(3);
        world
            .apply(
                &settings,
                GameMs(0),
                &Command::Join {
                    name: "Gorrim".to_owned(),
                },
            )
            .unwrap();
        let guard = station(&mut world, guest, tom, Hull::Frigate, 5);
        let id = station(&mut world, LEA, lea, Hull::Interceptor, 4);
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, GameMs(arrive.0 + 100_000_000));
        let report = &world.navy.reports[&guest][0];
        assert_eq!(report.outcome, Outcome::DefenderHeld);
        assert_eq!(world.navy.reports[&TOM][0], report.clone());
        assert_eq!(world.navy.fleets[&guard].task, Task::Idle);
        assert_eq!(
            world.navy.sightings[&LEA][&tom].ships,
            BTreeMap::from([(Hull::Frigate, 5)])
        );
    }

    #[test]
    fn a_fleet_stationed_at_a_battle_reinforces_the_defence() {
        let (mut world, settings, lea, tom) = line();
        ring_at(&mut world, tom, 1);
        let id = station(&mut world, LEA, lea, Hull::Interceptor, 10);
        let arrive = attack(&mut world, &settings, id, tom);
        world.advance(&settings, arrive);
        let battle = *world.navy.battles.keys().next().unwrap();
        let helper = station(&mut world, TOM, lea, Hull::Frigate, 3);
        world.navy.fleets.get_mut(&helper).unwrap().task = Task::Flight(Flight {
            target: tom,
            mission: Mission::Station,
            depart: arrive,
            arrive,
            loot: BTreeMap::new(),
        });
        world
            .navy
            .arrive(helper, rules(&settings, arrive.0), &mut world.universe);
        assert_eq!(world.navy.fleets[&helper].task, Task::Battle(battle));
        assert_eq!(world.navy.battles[&battle].start[&helper], 3);
        let raider = station(&mut world, TOM, lea, Hull::Frigate, 1);
        world.navy.fleets.get_mut(&raider).unwrap().stance = Stance::Raid;
        world.navy.fleets.get_mut(&raider).unwrap().task = Task::Flight(Flight {
            target: tom,
            mission: Mission::Station,
            depart: arrive,
            arrive,
            loot: BTreeMap::new(),
        });
        world
            .navy
            .arrive(raider, rules(&settings, arrive.0), &mut world.universe);
        assert_eq!(world.navy.fleets[&raider].task, Task::Idle, "a raider does not defend");
    }

    #[test]
    fn the_side_follows_its_leaders_orders() {
        let (mut world, _, lea, tom) = line();
        let guest = PlayerId(3);
        let mine = station(&mut world, TOM, tom, Hull::Frigate, 1);
        let theirs = station(&mut world, guest, tom, Hull::Frigate, 1);
        let attacker = station(&mut world, LEA, lea, Hull::Frigate, 1);
        for fleet in [mine, theirs, attacker] {
            world.navy.fleets.get_mut(&fleet).unwrap().task = Task::Battle(5);
        }
        world.navy.fleets.get_mut(&theirs).unwrap().focus = Focus::Towers;
        world.navy.fleets.get_mut(&attacker).unwrap().focus = Focus::Large;
        let mut fight = Battle {
            place: tom,
            attacker: LEA,
            defender: Some(TOM),
            begun: GameMs(0),
            round: 0,
            next: GameMs(0),
            start: BTreeMap::new(),
            lances: 0,
            wear: BTreeMap::new(),
            lost: Losses::default(),
            orders: BTreeMap::new(),
            allies: std::collections::BTreeSet::new(),
        };
        let navy = &world.navy;
        assert_eq!(navy.focus_of(5, &fight, true), Focus::Large);
        assert_eq!(navy.focus_of(5, &fight, false), Focus::Small, "the owner's fleet");
        let towers = Sheet {
            focus: Focus::Towers,
            ..Sheet::default()
        };
        fight.orders.insert(guest, towers);
        assert_eq!(navy.focus_of(5, &fight, false), Focus::Towers, "a guest's orders");
        fight.orders.insert(
            TOM,
            Sheet {
                focus: Focus::Large,
                ..Sheet::default()
            },
        );
        assert_eq!(navy.focus_of(5, &fight, false), Focus::Large, "the owner's orders");
        fight.orders.insert(LEA, towers);
        assert_eq!(navy.focus_of(5, &fight, true), Focus::Towers);
        fight.defender = None;
        fight.orders.clear();
        assert_eq!(
            navy.focus_of(5, &fight, false),
            Focus::Small,
            "the first fleet of the side"
        );
        let mut empty = world.navy.clone();
        empty.fleets.clear();
        assert_eq!(empty.focus_of(5, &fight, false), Focus::Small);
    }

    #[test]
    fn orders_change_the_groups_of_their_player() {
        let (mut world, settings, lea, tom) = line();
        let defender = station(&mut world, TOM, tom, Hull::Frigate, 2);
        let attacker = station(&mut world, LEA, lea, Hull::Frigate, 2);
        for fleet in [defender, attacker] {
            world.navy.fleets.get_mut(&fleet).unwrap().task = Task::Battle(5);
        }
        let mut fight = Battle {
            place: tom,
            attacker: LEA,
            defender: Some(TOM),
            begun: GameMs(0),
            round: 0,
            next: GameMs(0),
            start: BTreeMap::new(),
            lances: 0,
            wear: BTreeMap::new(),
            lost: Losses::default(),
            orders: BTreeMap::new(),
            allies: std::collections::BTreeSet::new(),
        };
        fight.orders.insert(
            LEA,
            Sheet {
                energy: Energy::Weapons,
                ..Sheet::default()
            },
        );
        let rules = rules(&settings, 0);
        let plain = world.navy.side(5, &fight, false, rules)[0].1.attack;
        let attack = world.navy.side(5, &fight, true, rules);
        assert_eq!(attack.len(), 1);
        assert_eq!(attack[0].1.attack, plain.saturating_mul(1300) / 1000);
    }

    #[test]
    fn only_other_players_idle_and_defending_guard_a_place() {
        let (mut world, _, lea, tom) = line();
        let guard = station(&mut world, TOM, tom, Hull::Frigate, 1);
        station(&mut world, LEA, tom, Hull::Frigate, 1);
        station(&mut world, TOM, lea, Hull::Frigate, 1);
        let guards: Vec<u32> = world.navy.guards(tom, LEA).map(|(id, _)| *id).collect();
        assert_eq!(guards, [guard]);
    }

    #[test]
    fn the_fallback_priority_is_taken_from_the_own_side() {
        let (mut world, _, lea, tom) = line();
        let attacker = station(&mut world, LEA, lea, Hull::Frigate, 1);
        let defender = station(&mut world, TOM, tom, Hull::Frigate, 1);
        let idle = station(&mut world, TOM, tom, Hull::Frigate, 1);
        world.navy.fleets.get_mut(&attacker).unwrap().focus = Focus::Large;
        world.navy.fleets.get_mut(&idle).unwrap().focus = Focus::Large;
        world.navy.fleets.get_mut(&defender).unwrap().focus = Focus::Towers;
        for fleet in [attacker, defender] {
            world.navy.fleets.get_mut(&fleet).unwrap().task = Task::Battle(5);
        }
        let fight = Battle {
            place: tom,
            attacker: LEA,
            defender: None,
            begun: GameMs(0),
            round: 0,
            next: GameMs(0),
            start: BTreeMap::new(),
            lances: 0,
            wear: BTreeMap::new(),
            lost: Losses::default(),
            orders: BTreeMap::new(),
            allies: std::collections::BTreeSet::new(),
        };
        assert_eq!(world.navy.focus_of(5, &fight, false), Focus::Towers);
    }

    /// The refusal of a command of the space flight before Kommunikation 1
    /// (first hours, stage „Erster Flug“, E/v3-first-hours/3).
    const NO_FLIGHT: &str = "Die Raumfahrt beginnt erst mit Kommunikation 1";

    /// The line of two realms before the first flight: nobody knows
    /// Kommunikation 1 yet.
    fn bare_line() -> (World, Settings, Place, Place) {
        let (mut world, settings, lea, tom) = line();
        world.research.realms.clear();
        (world, settings, lea, tom)
    }

    fn learn(world: &mut World, player: PlayerId, tech: crate::research::Tech) {
        world.research.realms.entry(player).or_default().done.insert(tech);
    }

    fn refusal(outcome: Result<FleetEvent, Refusal>) -> String {
        match outcome {
            Ok(done) => panic!("allowed: {done:?}"),
            Err(refused) => refused.to_string(),
        }
    }

    #[test]
    fn without_communication_one_no_ship_is_drafted_built_or_launched() {
        let (mut world, settings, lea, tom) = bare_line();
        let home = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let adamant = stock(&world, lea, Good::Adamant);
        let draft = FleetCommand::Draft {
            player: LEA,
            hull: Hull::Interceptor,
            name: "Stachelschwein".to_owned(),
        };
        assert_eq!(refusal(fleet(&mut world, &settings, 0, draft)), NO_FLIGHT);
        let yard = FleetCommand::OrderShips {
            player: LEA,
            world: lea,
            model: Model::Standard(Hull::Interceptor),
            count: 1,
        };
        assert_eq!(refusal(fleet(&mut world, &settings, 0, yard)), NO_FLIGHT);
        let launch = FleetCommand::Launch {
            player: LEA,
            fleet: home,
            target: tom,
            mission: Mission::Assault,
        };
        assert_eq!(refusal(fleet(&mut world, &settings, 0, launch)), NO_FLIGHT);
        assert!(world.navy.designs.is_empty(), "no draft");
        assert_eq!(stock(&world, lea, Good::Adamant), adamant, "nothing paid");
        assert_eq!(world.navy.fleets[&home].task, Task::Idle, "the fleet stays home");
        learn(&mut world, LEA, crate::research::Tech::Communication2);
        learn(&mut world, LEA, crate::research::Tech::Communication3);
        let still = FleetCommand::OrderShips {
            player: LEA,
            world: lea,
            model: Model::Standard(Hull::Interceptor),
            count: 1,
        };
        assert_eq!(
            refusal(fleet(&mut world, &settings, 0, still)),
            NO_FLIGHT,
            "only Kommunikation 1 itself opens the yard"
        );
    }

    #[test]
    fn without_communication_one_the_home_still_defends_itself() {
        let (mut world, settings, lea, _) = bare_line();
        let home = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let stance = FleetCommand::SetStance {
            player: LEA,
            fleet: home,
            stance: Stance::Hold,
        };
        assert!(fleet(&mut world, &settings, 0, stance).is_ok());
        let ring = FleetCommand::RaiseRing {
            player: LEA,
            world: lea,
        };
        assert!(fleet(&mut world, &settings, 0, ring).is_ok());
    }

    #[test]
    fn communication_one_opens_the_yard_and_the_first_flight() {
        let (mut world, settings, lea, tom) = bare_line();
        learn(&mut world, LEA, crate::research::Tech::Communication1);
        let drafted = fleet(
            &mut world,
            &settings,
            0,
            FleetCommand::Draft {
                player: LEA,
                hull: Hull::Interceptor,
                name: "Stachelschwein".to_owned(),
            },
        );
        assert!(matches!(drafted, Ok(FleetEvent::Drafted { .. })), "{drafted:?}");
        let ordered = fleet(
            &mut world,
            &settings,
            0,
            FleetCommand::OrderShips {
                player: LEA,
                world: lea,
                model: Model::Standard(Hull::Interceptor),
                count: 1,
            },
        );
        assert!(matches!(ordered, Ok(FleetEvent::ShipsOrdered { .. })), "{ordered:?}");
        let home = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let launched = fleet(
            &mut world,
            &settings,
            0,
            FleetCommand::Launch {
                player: LEA,
                fleet: home,
                target: tom,
                mission: Mission::Assault,
            },
        );
        assert!(matches!(launched, Ok(FleetEvent::Launched { .. })), "{launched:?}");
        let other = FleetCommand::Draft {
            player: TOM,
            hull: Hull::Interceptor,
            name: "Igel".to_owned(),
        };
        assert_eq!(
            refusal(fleet(&mut world, &settings, 0, other)),
            NO_FLIGHT,
            "the research of one realm opens nothing for another"
        );
    }
}
