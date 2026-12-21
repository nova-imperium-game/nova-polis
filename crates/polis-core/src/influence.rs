//! Influence along corridors (ideas §83; okf/features/influence.md).
//!
//! Influence is not a circle. It flows from the system of the capital along
//! the corridors of a realm (warp routes, trade routes, the corridors of
//! allies) and loses points on every jump: more over a plundered route that no
//! escort guards, less over an ally's corridor, most through the stream to
//! another galaxy. Beacons cut the loss of the jump to their system. Several
//! powers share a system; the shares decide what a realm may do there.

use std::collections::{BTreeMap, BTreeSet};

use polis_config::{GameMs, Param, Settings};

use crate::universe::{Good, Place, SystemRef};
use crate::world::{PlayerId, World};

/// What a corridor is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Lane {
    /// A warp route the realm surveyed.
    Warp,
    /// A trade route (laid by the trade of the game).
    Trade,
    /// The corridor of an allied power.
    Ally,
}

/// A corridor of a realm between two systems.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Corridor {
    /// Whose.
    pub owner: PlayerId,
    /// One end.
    pub from: SystemRef,
    /// The other end.
    pub until: SystemRef,
    /// What it is.
    pub lane: Lane,
    /// Its name, e.g. a trade route „Kaltmark-Pass“.
    pub name: String,
    /// Whether it is plundered or halted.
    pub plundered: bool,
    /// Whether an escort guards it.
    pub escorted: bool,
    /// Whether it is torn (a broken alliance).
    pub torn: bool,
}

impl Corridor {
    /// Whether the corridor touches `system`.
    #[must_use]
    pub fn touches(&self, system: SystemRef) -> bool {
        self.from == system || self.until == system
    }
}

/// A beacon that extends influence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BeaconKind {
    /// „Astropathenchor“: the smallest loss.
    Choir,
    /// „Relais“: fresh reports.
    Relay,
    /// „Navigatorhaus“: faster fleets.
    Navigators,
}

impl BeaconKind {
    /// Every kind.
    pub const ALL: &[BeaconKind] = &[BeaconKind::Choir, BeaconKind::Relay, BeaconKind::Navigators];

    /// The key in actions.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            BeaconKind::Choir => "chor",
            BeaconKind::Relay => "relais",
            BeaconKind::Navigators => "nav",
        }
    }

    /// The kind of a key.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.code() == code)
    }

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            BeaconKind::Choir => "Astropathenchor",
            BeaconKind::Relay => "Relais",
            BeaconKind::Navigators => "Navigatorhaus",
        }
    }

    /// What else it does.
    #[must_use]
    pub fn benefit(self) -> &'static str {
        match self {
            BeaconKind::Choir => "Der Einfluss fällt auf dem Sprung hierher am wenigsten.",
            BeaconKind::Relay => "Berichte von hier bleiben frisch.",
            BeaconKind::Navigators => "Deine Flotten fliegen hier zusätzlich schneller.",
        }
    }

    /// The loss on the jump to it.
    #[must_use]
    pub fn loss(self, settings: &Settings, moment: GameMs) -> i64 {
        settings.value(
            match self {
                BeaconKind::Choir => Param::InfluenceLossChoir,
                BeaconKind::Relay => Param::InfluenceLossRelay,
                BeaconKind::Navigators => Param::InfluenceLossNavigators,
            },
            moment,
        )
    }

    /// What it costs `player`, by good; the Adamant scales with the economy (#167).
    #[must_use]
    pub fn price(self, world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> Vec<(Good, i64)> {
        let value = |param| settings.value(param, moment);
        let adamant = |param| crate::pricing::price(world, settings, moment, player, param);
        let price = match self {
            BeaconKind::Choir => vec![(Good::Psikristall, value(Param::InfluenceChoirPsikristall))],
            BeaconKind::Relay => vec![(Good::Adamant, adamant(Param::InfluenceRelayAdamant))],
            BeaconKind::Navigators => vec![
                (Good::Adamant, adamant(Param::InfluenceNavigatorsAdamant)),
                (Good::Promethium, value(Param::InfluenceNavigatorsPromethium)),
            ],
        };
        price.into_iter().filter(|(_, amount)| *amount > 0).collect()
    }
}

/// A beacon standing in a system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Beacon {
    /// Whose.
    pub owner: PlayerId,
    /// What.
    pub kind: BeaconKind,
}

/// The influence of a round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Influence {
    /// Every corridor.
    pub corridors: Vec<Corridor>,
    /// The shares of powers led by the game, by system and name, in %.
    pub powers: BTreeMap<SystemRef, BTreeMap<String, i64>>,
    /// The powers allied to a realm; they count as one side with it.
    pub allies: BTreeMap<PlayerId, BTreeSet<String>>,
    /// The beacons, at most one per system.
    pub beacons: BTreeMap<SystemRef, Beacon>,
}

/// Who holds a share.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Holder {
    /// A realm of a player.
    Realm(PlayerId),
    /// A power led by the game.
    Power(String),
}

/// What a realm may do in a system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Under the presence threshold.
    Nothing,
    /// Present: only seeing.
    Presence,
    /// A say: trade rights, spies, beacons.
    Say,
    /// Control: taxes and building.
    Control,
}

impl Level {
    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Level::Nothing => "kein Einfluss",
            Level::Presence => "Präsenz",
            Level::Say => "Mitsprache",
            Level::Control => "Kontrolle",
        }
    }

    /// What the realm may do.
    #[must_use]
    pub fn rights(self) -> &'static str {
        match self {
            Level::Nothing => "nichts",
            Level::Presence => "nur sehen",
            Level::Say => "Handelsrechte und Spione, Leuchtfeuer bauen",
            Level::Control => "Steuern, Bauen, Handelsrechte und Spione",
        }
    }
}

/// A system as one realm sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    /// The system.
    pub system: SystemRef,
    /// The own share in %.
    pub ours: i64,
    /// Every share, the largest first.
    pub shares: Vec<(Holder, i64)>,
    /// What the realm may do.
    pub level: Level,
    /// Whether two sides hold the contested share or more.
    pub contested: bool,
}

fn capital_system(world: &World, player: PlayerId) -> Option<SystemRef> {
    world
        .players
        .get(&player)
        .and_then(|seat| seat.capital)
        .map(Place::system_ref)
}

/// The loss of the jump along `corridor` into `target`.
#[must_use]
pub fn loss(influence: &Influence, settings: &Settings, moment: GameMs, corridor: &Corridor, target: SystemRef) -> i64 {
    let value = |param| settings.value(param, moment);
    if let Some(beacon) = influence.beacons.get(&target)
        && beacon.owner == corridor.owner
    {
        return beacon.kind.loss(settings, moment);
    }
    if corridor.from.galaxy != corridor.until.galaxy {
        value(Param::InfluenceLossStream)
    } else if corridor.plundered && !corridor.escorted {
        value(Param::InfluenceLossPlundered)
    } else if corridor.lane == Lane::Ally {
        value(Param::InfluenceLossAlly)
    } else {
        value(Param::InfluenceLossJump)
    }
}

/// The trade routes of `player` to a world as corridors, derived from
/// `World.trade.routes` on the fly and never stored: plundered while the
/// route crosses a pirate area that takes anything and no detour flies round
/// it, escorted with its escort. A closed route is gone with them.
fn trade_lanes(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> Vec<Corridor> {
    let terms = crate::trade::Terms::new(settings, moment);
    world
        .trade
        .routes
        .iter()
        .filter(|(_, route)| route.owner == player)
        .filter(|(_, route)| matches!(route.target, crate::trade::Target::World(_)))
        .filter_map(|(_, route)| {
            let until = crate::trade::routes::target_system(world, &route.target)?;
            Some(Corridor {
                owner: route.owner,
                from: route.from.system_ref(),
                until,
                lane: Lane::Trade,
                name: route.name.clone(),
                plundered: crate::trade::routes::route_risk(world, &terms, route).0 > 0,
                escorted: route.escorted,
                torn: false,
            })
        })
        .collect()
}

/// Every corridor of `player`: the stored ones and the trade routes.
fn lanes_of(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> Vec<Corridor> {
    let mut found: Vec<Corridor> = world
        .influence
        .corridors
        .iter()
        .filter(|corridor| corridor.owner == player)
        .cloned()
        .collect();
    found.extend(trade_lanes(world, settings, moment, player));
    found
}

/// How far the influence of `player` reaches, raw points by system.
#[must_use]
pub fn reach(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> BTreeMap<SystemRef, i64> {
    let mut points = BTreeMap::new();
    let Some(home) = capital_system(world, player) else {
        return points;
    };
    points.insert(home, settings.value(Param::InfluenceSource, moment));
    let corridors: Vec<Corridor> = lanes_of(world, settings, moment, player)
        .into_iter()
        .filter(|corridor| !corridor.torn)
        .collect();
    // every round raises some system by at least a point, below the source:
    // the relaxation ends
    loop {
        let mut changed = false;
        for corridor in &corridors {
            for (start, target) in [(corridor.from, corridor.until), (corridor.until, corridor.from)] {
                let Some(source) = points.get(&start).copied() else {
                    continue;
                };
                let arrived = source - loss(&world.influence, settings, moment, corridor, target);
                if arrived > points.get(&target).copied().unwrap_or(0) {
                    points.insert(target, arrived);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    points
}

/// The realms that can have influence in `system`: a capital there or a
/// corridor touching it.
fn realms_in(world: &World, system: SystemRef) -> BTreeSet<PlayerId> {
    let mut found: BTreeSet<PlayerId> = world
        .influence
        .corridors
        .iter()
        .filter(|corridor| corridor.touches(system))
        .map(|corridor| corridor.owner)
        .collect();
    // the ends of the trade lanes, without weighing their danger
    found.extend(
        world
            .trade
            .routes
            .values()
            .filter(|route| matches!(route.target, crate::trade::Target::World(_)))
            .filter(|route| {
                [
                    Some(route.from.system_ref()),
                    crate::trade::routes::target_system(world, &route.target),
                ]
                .contains(&Some(system))
            })
            .map(|route| route.owner),
    );
    found.extend(
        world
            .players
            .keys()
            .filter(|seat| capital_system(world, **seat) == Some(system)),
    );
    found
}

/// Every share of `system`, the largest first, scaled to the whole when they
/// add up to more.
#[must_use]
pub fn shares(world: &World, settings: &Settings, moment: GameMs, system: SystemRef) -> Vec<(Holder, i64)> {
    let full = settings.value(Param::InfluenceSource, moment);
    let mut found: Vec<(Holder, i64)> = realms_in(world, system)
        .into_iter()
        .filter_map(|seat| {
            reach(world, settings, moment, seat)
                .get(&system)
                .map(|points| (Holder::Realm(seat), *points))
        })
        .collect();
    if let Some(powers) = world.influence.powers.get(&system) {
        found.extend(
            powers
                .iter()
                .filter(|(_, share)| **share > 0)
                .map(|(name, share)| (Holder::Power(name.clone()), *share)),
        );
    }
    // scaled down to the whole when they add up to more, rounded to the
    // nearest whole point (below the whole this keeps every share)
    let total: i64 = found.iter().map(|(_, share)| *share).sum::<i64>().max(full).max(1);
    for (_, share) in &mut found {
        *share = (*share * full * (1 + 1) + total) / (total * (1 + 1));
    }
    found.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    found
}

/// The level a share gives.
fn level_of(settings: &Settings, moment: GameMs, share: i64) -> Level {
    let value = |param| settings.value(param, moment);
    if share >= value(Param::InfluenceControl) {
        Level::Control
    } else if share >= value(Param::InfluenceSay) {
        Level::Say
    } else if share >= value(Param::InfluencePresence) {
        Level::Presence
    } else {
        Level::Nothing
    }
}

/// The system `system` as `player` sees it.
#[must_use]
pub fn standing(world: &World, settings: &Settings, moment: GameMs, player: PlayerId, system: SystemRef) -> Standing {
    let value = |param| settings.value(param, moment);
    let found = shares(world, settings, moment, system);
    let mine = found
        .iter()
        .find(|(holder, _)| *holder == Holder::Realm(player))
        .map_or(0, |(_, share)| *share);
    let level = level_of(settings, moment, mine);
    let allies = world.influence.allies.get(&player);
    let sides: BTreeSet<String> = found
        .iter()
        .filter(|(_, share)| *share >= value(Param::InfluenceContested))
        .map(|(holder, _)| match holder {
            Holder::Realm(seat) if *seat == player => String::new(),
            Holder::Power(name) if allies.is_some_and(|names| names.contains(name)) => String::new(),
            Holder::Realm(seat) => format!("#{}", seat.0),
            Holder::Power(name) => name.clone(),
        })
        .collect();
    Standing {
        system,
        ours: mine,
        shares: found,
        level,
        contested: sides.len() > 1,
    }
}

/// Every system where `player` holds influence or a corridor ends, or a power
/// sits next to it.
#[must_use]
pub fn systems_of(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> Vec<SystemRef> {
    let mut found: BTreeSet<SystemRef> = reach(world, settings, moment, player).into_keys().collect();
    for corridor in lanes_of(world, settings, moment, player) {
        found.insert(corridor.from);
        found.insert(corridor.until);
    }
    found.into_iter().collect()
}

/// How much faster the fleets of a realm fly to `system`, in ‰: a share of
/// the own share, more with own navigators (§83).
#[must_use]
pub fn speed_bonus(world: &World, settings: &Settings, moment: GameMs, player: PlayerId, system: SystemRef) -> i64 {
    let seen = standing(world, settings, moment, player, system);
    if seen.level == Level::Nothing {
        return 0;
    }
    let mut bonus = seen.ours * settings.value(Param::InfluenceSpeedPermilleOfShare, moment)
        / settings.value(Param::InfluenceSource, moment).max(1);
    if world
        .influence
        .beacons
        .get(&system)
        .is_some_and(|beacon| beacon.owner == player && beacon.kind == BeaconKind::Navigators)
    {
        bonus += settings.value(Param::InfluenceNavigatorsSpeedPermille, moment);
    }
    bonus
}

/// [`speed_bonus`] in % of the flight time.
#[must_use]
pub fn speed_percent(world: &World, settings: &Settings, moment: GameMs, player: PlayerId, system: SystemRef) -> i64 {
    speed_bonus(world, settings, moment, player, system) * settings.value(Param::InfluenceSource, moment)
        / crate::universe::PER_MILLE
}

/// A change of the influence in one system.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The system.
    pub system: SystemRef,
    /// The own share before.
    pub before: i64,
    /// The own share after.
    pub after: i64,
    /// Contested before.
    pub was_contested: bool,
    /// Contested after.
    pub contested: bool,
    /// The level after.
    pub level: Level,
    /// The level before.
    pub was_level: Level,
}

impl Change {
    /// „1:39 von 55 auf 62 %, nicht mehr umstritten“.
    #[must_use]
    pub fn text(&self) -> String {
        let tail = if self.was_contested && !self.contested {
            ", nicht mehr umstritten"
        } else if !self.was_contested && self.contested {
            ", dann umstritten"
        } else {
            ""
        };
        let level = if tail.is_empty() && self.level != self.was_level {
            format!(", dann {}", self.level.label())
        } else {
            String::new()
        };
        format!("{} von {} auf {} %{tail}{level}", self.system, self.before, self.after)
    }
}

/// „1:39 von 55 auf 62 % · …“ or that nothing changes.
#[must_use]
pub fn changes_text(changes: &[Change]) -> String {
    if changes.is_empty() {
        "ändert den Einfluss nicht".to_owned()
    } else {
        changes.iter().map(Change::text).collect::<Vec<_>>().join(" · ")
    }
}

/// What `change` would do to the influence of `player`, without doing it.
#[must_use]
pub fn preview(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    change: impl FnOnce(&mut Influence),
) -> Vec<Change> {
    let mut later = world.clone();
    change(&mut later.influence);
    let mut systems: BTreeSet<SystemRef> = systems_of(world, settings, moment, player).into_iter().collect();
    systems.extend(systems_of(&later, settings, moment, player));
    systems
        .into_iter()
        .filter_map(|system| {
            let earlier = standing(world, settings, moment, player, system);
            let then = standing(&later, settings, moment, player, system);
            (earlier.ours != then.ours || earlier.contested != then.contested).then_some(Change {
                system,
                before: earlier.ours,
                after: then.ours,
                was_contested: earlier.contested,
                contested: then.contested,
                level: then.level,
                was_level: earlier.level,
            })
        })
        .collect()
}

/// A command of influence.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum InfluenceCommand {
    /// Survey a warp corridor between two known systems.
    OpenCorridor {
        /// Who.
        player: PlayerId,
        /// From a system the realm reaches.
        from: SystemRef,
        /// To a known system.
        until: SystemRef,
    },
    /// Build a beacon in a system where the realm has a say.
    BuildBeacon {
        /// Who.
        player: PlayerId,
        /// Where.
        system: SystemRef,
        /// What.
        kind: BeaconKind,
    },
    /// Put an escort on a plundered corridor, or take it off.
    Escort {
        /// Who.
        player: PlayerId,
        /// The number of the corridor in the list of the round.
        corridor: usize,
    },
}

impl InfluenceCommand {
    /// The player who gives the command.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            InfluenceCommand::OpenCorridor { player, .. }
            | InfluenceCommand::BuildBeacon { player, .. }
            | InfluenceCommand::Escort { player, .. } => *player,
        }
    }
}

/// What happened to influence.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum InfluenceEvent {
    /// A corridor was surveyed.
    CorridorOpened {
        /// Whose.
        player: PlayerId,
        /// One end.
        from: SystemRef,
        /// The other end.
        until: SystemRef,
        /// The Adamant it cost.
        cost: i64,
    },
    /// A beacon went up.
    BeaconBuilt {
        /// Whose.
        player: PlayerId,
        /// Where.
        system: SystemRef,
        /// What.
        kind: BeaconKind,
    },
    /// An escort went on or off a corridor.
    Escorted {
        /// Whose.
        player: PlayerId,
        /// The name of the corridor.
        name: String,
        /// On or off.
        guarded: bool,
    },
    /// The influence of a realm in a system moved.
    Shifted {
        /// Whose.
        player: PlayerId,
        /// Where.
        system: SystemRef,
        /// The share before.
        before: i64,
        /// The share after.
        after: i64,
        /// Whether the system is contested now.
        contested: bool,
    },
}

/// Why influence refused a command.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum InfluenceRefusal {
    /// The realm does not know the system.
    #[error("Dieses System kennst du nicht")]
    Unknown,
    /// The realm's influence does not reach the start.
    #[error("Dein Einfluss reicht nicht bis {0}")]
    OutOfReach(String),
    /// The corridor exists.
    #[error("Diesen Korridor gibt es schon")]
    Exists,
    /// A beacon needs a say.
    #[error("Ein Leuchtfeuer braucht Mitsprache im System")]
    NoSay,
    /// One beacon per system.
    #[error("Hier steht schon ein Leuchtfeuer")]
    BeaconStands,
    /// The capital does not hold the price.
    #[error("Auf der Hauptwelt fehlt: {0}")]
    CannotPay(String),
    /// No such corridor of the realm.
    #[error("Diesen Korridor gibt es nicht")]
    NoCorridor,
    /// Only a plundered corridor needs an escort.
    #[error("Diese Route wird nicht geplündert")]
    NotPlundered,
}

/// „60.000 Psikristall und …“.
#[must_use]
pub fn price_text(price: &[(Good, i64)]) -> String {
    price
        .iter()
        .map(|(good, amount)| format!("{} {}", grouped(*amount), good.label()))
        .collect::<Vec<_>>()
        .join(" und ")
}

/// Numbers as Germans write them: 60.000.
#[must_use]
pub fn grouped(number: i64) -> String {
    let digits = number.unsigned_abs().to_string();
    let group = "000".len();
    let mut written = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(group) {
            written.push('.');
        }
        written.push(digit);
    }
    if number < 0 { format!("-{written}") } else { written }
}

fn pay_price(world: &mut World, player: PlayerId, price: &[(Good, i64)]) -> Result<(), InfluenceRefusal> {
    let refused = || InfluenceRefusal::CannotPay(price_text(price));
    let home = world
        .players
        .get(&player)
        .and_then(|seat| seat.capital)
        .ok_or_else(refused)?;
    let planet = world.universe.planets.get_mut(&home).ok_or_else(refused)?;
    if price.iter().any(|(good, amount)| planet.stock_of(*good) < *amount) {
        return Err(refused());
    }
    for (good, amount) in price {
        *planet.stock.entry(*good).or_default() -= amount;
    }
    Ok(())
}

/// Applies a command of influence at `moment`; every system whose own share
/// moved gets a `Shifted` event.
///
/// # Errors
///
/// Refuses what the rules do not allow.
pub fn apply(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    command: &InfluenceCommand,
) -> Result<Vec<InfluenceEvent>, InfluenceRefusal> {
    let player = command.player();
    let before: BTreeMap<SystemRef, Standing> = systems_of(world, settings, moment, player)
        .into_iter()
        .map(|system| (system, standing(world, settings, moment, player, system)))
        .collect();
    let mut events = vec![match command {
        InfluenceCommand::OpenCorridor { player, from, until } => {
            open_corridor(world, settings, moment, *player, *from, *until)?
        }
        InfluenceCommand::BuildBeacon { player, system, kind } => {
            build_beacon(world, settings, moment, *player, *system, *kind)?
        }
        InfluenceCommand::Escort { player, corridor } => escort(world, *player, *corridor)?,
    }];
    for system in systems_of(world, settings, moment, player) {
        let current = standing(world, settings, moment, player, system);
        let (earlier, was_contested) = before
            .get(&system)
            .map_or((0, false), |seen| (seen.ours, seen.contested));
        if current.contested && !was_contested {
            contest(world, settings, moment, system);
        }
        if earlier != current.ours || was_contested != current.contested {
            events.push(InfluenceEvent::Shifted {
                player,
                system,
                before: earlier,
                after: current.ours,
                contested: current.contested,
            });
        }
    }
    Ok(events)
}

/// §83: a system that has become contested costs every owned world there
/// mood ([`crate::politics::Cause::Contested`]).
fn contest(world: &mut World, settings: &Settings, moment: GameMs, system: SystemRef) {
    let weight = settings.value(Param::InfluenceContestedWeight, moment);
    let owned: Vec<Place> = world
        .universe
        .planets
        .iter()
        .filter(|(place, planet)| place.system_ref() == system && planet.owner.is_some())
        .map(|(place, _)| *place)
        .collect();
    for place in owned {
        crate::politics::remember(
            world,
            settings,
            place,
            crate::politics::Cause::Contested,
            -weight,
            moment,
        );
    }
}

fn open_corridor(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    from: SystemRef,
    until: SystemRef,
) -> Result<InfluenceEvent, InfluenceRefusal> {
    if from == until || !world.universe.systems.contains_key(&until) || !world.universe.knows(player, until) {
        return Err(InfluenceRefusal::Unknown);
    }
    if !reach(world, settings, moment, player).contains_key(&from) {
        return Err(InfluenceRefusal::OutOfReach(from.to_string()));
    }
    if world
        .influence
        .corridors
        .iter()
        .any(|corridor| corridor.owner == player && corridor.touches(from) && corridor.touches(until))
    {
        return Err(InfluenceRefusal::Exists);
    }
    let cost = crate::pricing::price(world, settings, moment, player, Param::InfluenceCorridorAdamant);
    pay_price(world, player, &[(Good::Adamant, cost)])?;
    world.influence.corridors.push(Corridor {
        owner: player,
        from,
        until,
        lane: Lane::Warp,
        name: format!("Warp-Route {from} – {until}"),
        plundered: false,
        escorted: false,
        torn: false,
    });
    Ok(InfluenceEvent::CorridorOpened {
        player,
        from,
        until,
        cost,
    })
}

fn build_beacon(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    system: SystemRef,
    kind: BeaconKind,
) -> Result<InfluenceEvent, InfluenceRefusal> {
    if world.influence.beacons.contains_key(&system) {
        return Err(InfluenceRefusal::BeaconStands);
    }
    if standing(world, settings, moment, player, system).level < Level::Say {
        return Err(InfluenceRefusal::NoSay);
    }
    let price = kind.price(world, settings, moment, player);
    pay_price(world, player, &price)?;
    world.influence.beacons.insert(system, Beacon { owner: player, kind });
    Ok(InfluenceEvent::BeaconBuilt { player, system, kind })
}

fn escort(world: &mut World, player: PlayerId, index: usize) -> Result<InfluenceEvent, InfluenceRefusal> {
    let corridor = world
        .influence
        .corridors
        .get_mut(index)
        .filter(|corridor| corridor.owner == player)
        .ok_or(InfluenceRefusal::NoCorridor)?;
    if !corridor.plundered {
        return Err(InfluenceRefusal::NotPlundered);
    }
    corridor.escorted = !corridor.escorted;
    Ok(InfluenceEvent::Escorted {
        player,
        name: corridor.name.clone(),
        guarded: corridor.escorted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Command;

    fn system(text: &str) -> SystemRef {
        text.parse().unwrap()
    }

    /// The situation of the study (jsZ48): home 1:27, a plundered route to
    /// 1:39 where Kaltmark holds 44 %, on to 1:22.
    fn study() -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        // the study's realm lies in galaxy 1
        let capital = *world
            .universe
            .planets
            .keys()
            .find(|place| place.galaxy == 1 && place.system != 39 && place.system != 22)
            .unwrap();
        let old = world.players[&PlayerId(1)].capital.unwrap();
        let stock = world.universe.planets[&old].stock.clone();
        world.universe.grant(capital, Some(PlayerId(1)));
        world.universe.planets.get_mut(&capital).unwrap().stock = stock;
        world.players.get_mut(&PlayerId(1)).unwrap().capital = Some(capital);
        let home = capital.system_ref();
        let near = system("1:39");
        let far = system("1:22");
        for (from, until, plundered) in [(home, near, true), (near, far, false)] {
            world.influence.corridors.push(Corridor {
                owner: PlayerId(1),
                from,
                until,
                lane: Lane::Trade,
                name: "Kaltmark-Pass".to_owned(),
                plundered,
                escorted: false,
                torn: false,
            });
        }
        world
            .influence
            .powers
            .entry(near)
            .or_default()
            .insert("Kaltmark".to_owned(), 44);
        world
            .influence
            .powers
            .entry(far)
            .or_default()
            .insert("Kaltmark".to_owned(), 35);
        (world, settings)
    }

    #[test]
    fn influence_falls_by_jump_and_more_over_a_plundered_route() {
        let (world, settings) = study();
        let points = reach(&world, &settings, GameMs(0), PlayerId(1));
        assert_eq!(points[&system("1:39")], 55);
        assert_eq!(points[&system("1:22")], 27);
        let seen = standing(&world, &settings, GameMs(0), PlayerId(1), system("1:39"));
        assert_eq!(seen.ours, 55);
        assert_eq!(seen.level, Level::Control);
        assert!(seen.contested, "Kaltmark 44 % and the realm 55 %");
        assert_eq!(seen.shares[1], (Holder::Power("Kaltmark".to_owned()), 44));
    }

    #[test]
    fn an_escort_calms_the_contested_system() {
        let (world, settings) = study();
        let changes = preview(&world, &settings, GameMs(0), PlayerId(1), |influence| {
            influence.corridors[0].escorted = true;
        });
        assert_eq!(changes[0].text(), "1:22 von 27 auf 44 %");
        assert_eq!(changes[1].text(), "1:39 von 55 auf 62 %, nicht mehr umstritten");
    }

    #[test]
    fn a_choir_needs_a_say_and_carries_further() {
        let (mut world, settings) = study();
        let home = world.players[&PlayerId(1)].capital.unwrap();
        world
            .universe
            .planets
            .get_mut(&home)
            .unwrap()
            .stock
            .insert(Good::Psikristall, 60_000);
        let changes = preview(&world, &settings, GameMs(0), PlayerId(1), |influence| {
            influence.beacons.insert(
                system("1:39"),
                Beacon {
                    owner: PlayerId(1),
                    kind: BeaconKind::Choir,
                },
            );
        });
        assert!(changes_text(&changes).contains("1:22 von 27 auf"), "{changes:?}");
        let events = world
            .apply(
                &settings,
                GameMs(0),
                &Command::Influence(InfluenceCommand::BuildBeacon {
                    player: PlayerId(1),
                    system: system("1:39"),
                    kind: BeaconKind::Choir,
                }),
            )
            .unwrap();
        assert_eq!(events.len(), 1 + changes.len());
        assert_eq!(world.universe.planets[&home].stock_of(Good::Psikristall), 0);
        let again = world.apply(
            &settings,
            GameMs(0),
            &Command::Influence(InfluenceCommand::BuildBeacon {
                player: PlayerId(1),
                system: system("1:22"),
                kind: BeaconKind::Relay,
            }),
        );
        assert!(again.is_err(), "no Adamant left for a relay, or no say");
    }

    #[test]
    fn a_corridor_touches_both_ends_only() {
        let (world, _) = study();
        let corridor = &world.influence.corridors[0];
        let ends = [corridor.from, corridor.until];
        assert!(ends.iter().all(|end| corridor.touches(*end)));
        let other = SystemRef {
            galaxy: corridor.from.galaxy + corridor.until.galaxy + 1,
            system: 1,
        };
        assert!(!corridor.touches(other));
    }

    fn act(
        world: &mut World,
        settings: &Settings,
        command: &InfluenceCommand,
    ) -> Result<Vec<InfluenceEvent>, InfluenceRefusal> {
        apply(world, settings, GameMs(0), command)
    }

    fn rich(world: &mut World) {
        let home = world.players[&PlayerId(1)].capital.unwrap();
        let planet = world.universe.planets.get_mut(&home).unwrap();
        for good in [Good::Adamant, Good::Psikristall, Good::Promethium] {
            planet.stock.insert(good, 1_000_000);
        }
    }

    fn home(world: &World, seat: u32) -> SystemRef {
        world.players[&PlayerId(seat)].capital.unwrap().system_ref()
    }

    #[test]
    fn texts_levels_and_prices() {
        let settings = Settings::defaults();
        assert_eq!(
            format!("{} · {}", BeaconKind::Choir.label(), BeaconKind::Choir.benefit()),
            "Astropathenchor · Der Einfluss fällt auf dem Sprung hierher am wenigsten."
        );
        assert_eq!(
            BeaconKind::Choir.loss(&settings, GameMs(0)),
            settings.value(Param::InfluenceLossChoir, GameMs(0))
        );
        assert_eq!(
            format!("{} · {}", Level::Say.label(), Level::Say.rights()),
            "Mitsprache · Handelsrechte und Spione, Leuchtfeuer bauen"
        );
        let levels: Vec<Level> = [0, 9, 10, 24, 25, 49, 50]
            .into_iter()
            .map(|share| level_of(&settings, GameMs(0), share))
            .collect();
        assert_eq!(
            levels,
            [
                Level::Nothing,
                Level::Nothing,
                Level::Presence,
                Level::Presence,
                Level::Say,
                Level::Say,
                Level::Control
            ]
        );
        assert_eq!(
            price_text(&BeaconKind::Choir.price(&World::default(), &settings, GameMs(0), PlayerId(1))),
            "60.000 Psikristall"
        );
        let mut free = settings.clone();
        free.change(Param::InfluenceChoirPsikristall, 0, GameMs(0), false)
            .unwrap();
        assert_eq!(
            BeaconKind::Choir.price(&World::default(), &free, GameMs(0), PlayerId(1)),
            []
        );
        assert_eq!(
            [grouped(600_000), grouped(-1500), grouped(0)],
            ["600.000", "-1.500", "0"]
        );
        let change = Change {
            system: system("1:39"),
            before: 55,
            after: 60,
            was_contested: true,
            contested: true,
            level: Level::Control,
            was_level: Level::Control,
        };
        assert_eq!(change.text(), "1:39 von 55 auf 60 %");
    }

    #[test]
    fn reach_walks_corridors_in_any_order_and_skips_torn_and_foreign_ones() {
        let (mut world, settings) = study();
        world.influence.corridors.reverse();
        let points = reach(&world, &settings, GameMs(0), PlayerId(1));
        assert_eq!(points[&system("1:22")], 27, "found in a second round");
        world.influence.corridors[0].torn = true;
        assert!(!reach(&world, &settings, GameMs(0), PlayerId(1)).contains_key(&system("1:22")));
        world.influence.corridors[0].torn = false;
        world.influence.corridors[0].owner = PlayerId(2);
        assert!(!reach(&world, &settings, GameMs(0), PlayerId(1)).contains_key(&system("1:22")));
    }

    #[test]
    fn two_realms_contest_a_system_and_keep_their_own_corridors() {
        let (mut world, mut settings) = study();
        for param in [Param::InfluenceLossStream, Param::InfluenceLossJump] {
            settings.change(param, 18, GameMs(0), false).unwrap();
        }
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Tom".to_owned() })
            .unwrap();
        let theirs = home(&world, 2);
        let alone = shares(&world, &settings, GameMs(0), theirs);
        assert_eq!(
            alone,
            [(Holder::Realm(PlayerId(2)), 100)],
            "a capital is a source of its own"
        );
        let beyond = system("1:22");
        world.influence.corridors.push(Corridor {
            owner: PlayerId(2),
            from: theirs,
            until: beyond,
            lane: Lane::Warp,
            name: "Toms Route".to_owned(),
            plundered: false,
            escorted: false,
            torn: false,
        });
        world.influence.corridors.push(Corridor {
            owner: PlayerId(1),
            from: home(&world, 1),
            until: theirs,
            lane: Lane::Warp,
            name: "Leas Route".to_owned(),
            plundered: false,
            escorted: false,
            torn: false,
        });
        world
            .influence
            .powers
            .entry(theirs)
            .or_default()
            .insert("Leer".to_owned(), 0);
        let seen = standing(&world, &settings, GameMs(0), PlayerId(1), theirs);
        assert_eq!(seen.shares.len(), 2, "no empty power: {:?}", seen.shares);
        assert!(seen.contested, "{:?}", seen.shares);
        let mine = systems_of(&world, &settings, GameMs(0), PlayerId(1));
        let toms = systems_of(&world, &settings, GameMs(0), PlayerId(2));
        assert!(toms.contains(&beyond) && !toms.contains(&system("1:39")), "{toms:?}");
        assert!(mine.contains(&theirs));
    }

    #[test]
    fn a_system_that_becomes_contested_costs_its_worlds_mood() {
        let (mut world, mut settings) = study();
        for param in [Param::InfluenceLossStream, Param::InfluenceLossJump] {
            settings.change(param, 18, GameMs(0), false).unwrap();
        }
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Tom".to_owned() })
            .unwrap();
        rich(&mut world);
        let theirs = home(&world, 2);
        world.universe.knowledge.entry(PlayerId(1)).or_default().insert(theirs);
        let capital = world.players[&PlayerId(2)].capital.unwrap();
        let feeling = |world: &World| crate::politics::mood(world, &settings, GameMs(0), capital);
        let before = feeling(&world);
        let leas = world.players[&PlayerId(1)].capital.unwrap();
        let elsewhere = crate::politics::mood(&world, &settings, GameMs(0), leas);
        let open = InfluenceCommand::OpenCorridor {
            player: PlayerId(1),
            from: home(&world, 1),
            until: theirs,
        };
        act(&mut world, &settings, &open).unwrap();
        assert!(standing(&world, &settings, GameMs(0), PlayerId(1), theirs).contested);
        let weight = settings.value(Param::InfluenceContestedWeight, GameMs(0));
        assert_eq!(feeling(&world), before - weight, "contested once");
        assert_eq!(
            crate::politics::mood(&world, &settings, GameMs(0), leas),
            elsewhere,
            "a world in another system"
        );
        assert!(
            world.politics.worlds.keys().all(|place| world
                .universe
                .planets
                .get(place)
                .is_some_and(|planet| planet.owner.is_some())),
            "no memory for an unowned world"
        );
        world.influence.corridors.last_mut().unwrap().escorted = true;
        let again = InfluenceCommand::Escort {
            player: PlayerId(1),
            corridor: world.influence.corridors.len() - 1,
        };
        let _ = act(&mut world, &settings, &again);
        assert_eq!(feeling(&world), before - weight, "still contested: no second memory");
    }

    #[test]
    fn navigators_of_the_realm_add_speed() {
        let (mut world, settings) = study();
        let near = system("1:39");
        let permille = settings.value(Param::InfluenceSpeedPermilleOfShare, GameMs(0));
        let base = 55 * permille / 100;
        let extra = settings.value(Param::InfluenceNavigatorsSpeedPermille, GameMs(0));
        let mut speed = |owner: u32, kind: BeaconKind| {
            world.influence.beacons.insert(
                near,
                Beacon {
                    owner: PlayerId(owner),
                    kind,
                },
            );
            let ours = standing(&world, &settings, GameMs(0), PlayerId(1), near).ours;
            (
                ours * permille / 100,
                speed_bonus(&world, &settings, GameMs(0), PlayerId(1), near),
                speed_percent(&world, &settings, GameMs(0), PlayerId(1), near),
            )
        };
        let (share, bonus, percent) = speed(1, BeaconKind::Navigators);
        assert_eq!((bonus, percent), (share + extra, (share + extra) / 10));
        assert_eq!(speed(2, BeaconKind::Navigators), (base, base, base / 10));
        let (share, bonus, _) = speed(1, BeaconKind::Choir);
        assert_eq!(bonus, share);
    }

    #[test]
    fn corridors_need_a_known_target_in_reach_and_only_once() {
        let (mut world, settings) = study();
        rich(&mut world);
        let start = home(&world, 1);
        let target = *world
            .universe
            .systems
            .keys()
            .find(|other| **other != start && world.universe.knows(PlayerId(1), **other))
            .unwrap();
        let hidden = *world
            .universe
            .systems
            .keys()
            .find(|other| !world.universe.knows(PlayerId(1), **other))
            .unwrap();
        let open = |from: SystemRef, until: SystemRef| InfluenceCommand::OpenCorridor {
            player: PlayerId(1),
            from,
            until,
        };
        let nowhere = SystemRef { galaxy: 0, system: 0 };
        world.universe.knowledge.entry(PlayerId(1)).or_default().insert(nowhere);
        for (from, until) in [
            (start, start),
            (start, hidden),
            (start, nowhere),
            (system("9:9"), target),
        ] {
            assert!(
                act(&mut world, &settings, &open(from, until)).is_err(),
                "{from} – {until}"
            );
        }
        let events = act(&mut world, &settings, &open(start, target)).unwrap();
        assert!(
            events
                .iter()
                .any(|event| matches!(event, InfluenceEvent::Shifted { system, before: 0, .. } if *system == target)),
            "{events:?}"
        );
        assert_eq!(
            act(&mut world, &settings, &open(start, target)),
            Err(InfluenceRefusal::Exists)
        );
        world.influence.corridors.last_mut().unwrap().owner = PlayerId(2);
        assert!(
            act(&mut world, &settings, &open(start, target)).is_ok(),
            "another realm's corridor is not ours"
        );
    }

    #[test]
    fn beacons_need_a_say_and_escorts_a_plundered_corridor_of_the_own() {
        let (mut world, settings) = study();
        rich(&mut world);
        let build = |system: SystemRef| InfluenceCommand::BuildBeacon {
            player: PlayerId(1),
            system,
            kind: BeaconKind::Relay,
        };
        assert_eq!(
            act(&mut world, &settings, &build(system("9:9"))),
            Err(InfluenceRefusal::NoSay)
        );
        assert!(
            act(&mut world, &settings, &build(system("1:22"))).is_ok(),
            "27 % is a say"
        );
        let escort = |player: u32, corridor: usize| InfluenceCommand::Escort {
            player: PlayerId(player),
            corridor,
        };
        assert_eq!(
            act(&mut world, &settings, &escort(2, 0)),
            Err(InfluenceRefusal::NoCorridor)
        );
        assert_eq!(
            act(&mut world, &settings, &escort(1, 1)),
            Err(InfluenceRefusal::NotPlundered)
        );
        act(&mut world, &settings, &escort(1, 0)).unwrap();
        assert!(world.influence.corridors[0].escorted);
        act(&mut world, &settings, &escort(1, 0)).unwrap();
        assert!(!world.influence.corridors[0].escorted, "taken off again");
    }

    #[test]
    fn allies_count_as_one_side() {
        let (mut world, settings) = study();
        world
            .influence
            .allies
            .entry(PlayerId(1))
            .or_default()
            .insert("Kaltmark".to_owned());
        assert!(!standing(&world, &settings, GameMs(0), PlayerId(1), system("1:39")).contested);
    }

    #[test]
    fn the_fleets_fly_faster_by_a_share_of_the_share() {
        let (world, settings) = study();
        let bonus = speed_bonus(&world, &settings, GameMs(0), PlayerId(1), system("1:39"));
        assert_eq!(
            bonus,
            55 * settings.value(Param::InfluenceSpeedPermilleOfShare, GameMs(0)) / 100
        );
        assert_eq!(speed_bonus(&world, &settings, GameMs(0), PlayerId(1), system("9:9")), 0);
    }

    #[test]
    fn beacon_codes_read_back() {
        for kind in BeaconKind::ALL {
            assert_eq!(BeaconKind::from_code(kind.code()), Some(*kind));
        }
        assert_eq!(grouped(60_000), "60.000");
    }
}
