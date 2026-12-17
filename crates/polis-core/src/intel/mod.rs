//! Scouting and espionage (okf/features/intel.md): probes („Spähschädel“)
//! fly from the capital to a system to explore it, to a foreign world to spy
//! on it, or to steal its owner's star chart. What they bring back is a report
//! whose parts age at different speeds (section 13 of the study ideas). A
//! realm guards its worlds with its Abwehr, which catches probes or feeds
//! them false reports (section 90). Star charts pass the knowledge of systems
//! between realms, and the trace map collects the traces of the signal.
//!
//! The landing of a probe is no command: it follows from the time, like the
//! output of a world. [`settle`] lands every probe due by a moment.

pub mod border;
pub mod traces;

use std::collections::{BTreeMap, BTreeSet};

use polis_config::{GameMs, Param, Settings};

use crate::rng::Rng;
use crate::universe::{Facility, Good, PER_MILLE, Place, Price, SystemRef};
use crate::world::{Event, EventKind, PlayerId, Refusal, World};
pub use traces::{TRACES, TraceSpec, TraceState, Traces};

/// Where a probe flies and what it does there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Target {
    /// Explore a system: who settles there („Erkunden“).
    System(SystemRef),
    /// Spy on a world: stock and buildings („Ausspähen“).
    World(Place),
    /// Steal the star chart of the world's owner.
    Chart(Place),
}

impl Target {
    /// The system the probe flies to.
    #[must_use]
    pub fn system(self) -> SystemRef {
        match self {
            Self::System(system) => system,
            Self::World(place) | Self::Chart(place) => place.system_ref(),
        }
    }
}

/// A probe in flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Probe {
    /// The number of the probe in the round.
    pub id: u64,
    /// Whose.
    pub owner: PlayerId,
    /// The world it started from.
    pub from: Place,
    /// Where it flies.
    pub target: Target,
    /// When it started.
    pub launched: GameMs,
    /// When it arrives.
    pub arrives: GameMs,
}

/// How a realm guards its worlds against probes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Guard {
    /// No Abwehr.
    #[default]
    Off,
    /// Catches probes with the shown chance.
    Watch,
    /// Catches probes with the same chance and feeds them a false report.
    Deceive,
}

/// What a report says.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Finding {
    /// A system was explored: its worlds and their owners at that moment.
    Explored {
        /// The system.
        system: SystemRef,
        /// The worlds with an owner.
        settled: Vec<(Place, PlayerId)>,
        /// The traces found there.
        traces: Vec<String>,
    },
    /// A world was spied on. A false report looks the same to its owner.
    Spied {
        /// The world.
        world: Place,
        /// Its owner.
        holder: Option<PlayerId>,
        /// The stock.
        stock: BTreeMap<Good, i64>,
        /// The buildings by level.
        facilities: BTreeMap<Facility, i64>,
        /// The workshops.
        workshops: u32,
        /// Whether it is true; the Abwehr of a deceiving realm makes it false.
        /// Never shown to the owner of the report.
        genuine: bool,
    },
    /// A star chart was stolen: the systems its owner knew.
    ChartStolen {
        /// The world the probe went to.
        world: Place,
        /// Whose chart.
        holder: PlayerId,
        /// How many systems were new.
        systems: u32,
    },
    /// The probe did not come back.
    Lost {
        /// Where it flew.
        target: Target,
    },
    /// The Abwehr caught a foreign probe at an own world.
    Caught {
        /// The world.
        world: Place,
        /// Whose probe.
        intruder: PlayerId,
        /// Whether it was fed a false report and let go.
        deceived: bool,
    },
}

/// A report of a realm.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Report {
    /// The number of the report in the round.
    pub id: u64,
    /// Whose.
    pub owner: PlayerId,
    /// When the probe arrived.
    pub taken: GameMs,
    /// What it says.
    pub finding: Finding,
}

/// The kind of knowledge, by how fast it ages (section 13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    /// Stars, worlds, owners: once seen, they stay.
    Lasting,
    /// Buildings and defence: fade over days.
    Slow,
    /// Stock and fleets: fade within hours.
    Fleeting,
}

/// How fresh a piece of knowledge is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Freshness {
    /// As good as new.
    Fresh,
    /// Still useful, but fading.
    Ageing,
    /// Worthless.
    Stale,
}

impl Category {
    /// All three, in the order of the map key.
    pub const ALL: &[Self] = &[Self::Lasting, Self::Slow, Self::Fleeting];

    /// The freshness of this kind of knowledge `elapsed` ms after the report.
    #[must_use]
    pub fn freshness(self, settings: &Settings, moment: GameMs, elapsed: i64) -> Freshness {
        let (fresh, stale) = match self {
            Self::Lasting => return Freshness::Fresh,
            Self::Slow => (Param::KnowledgeSlowFreshMs, Param::KnowledgeSlowStaleMs),
            Self::Fleeting => (Param::KnowledgeFleetingFreshMs, Param::KnowledgeFleetingStaleMs),
        };
        if elapsed <= settings.value(fresh, moment) {
            Freshness::Fresh
        } else if elapsed < settings.value(stale, moment) {
            Freshness::Ageing
        } else {
            Freshness::Stale
        }
    }
}

/// What a realm knows beyond the fog, and the probes and traces of a round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Intel {
    /// The probes in flight, in the order they arrive.
    #[serde(default)]
    pub probes: Vec<Probe>,
    /// The reports of every realm, oldest first.
    #[serde(default)]
    pub reports: Vec<Report>,
    /// Until when a realm sees who settles in an explored system.
    #[serde(default)]
    pub sightings: BTreeMap<PlayerId, BTreeMap<SystemRef, GameMs>>,
    /// The Abwehr of each realm.
    #[serde(default)]
    pub guards: BTreeMap<PlayerId, Guard>,
    /// The renown („Ansehen“) of each realm for shared traces.
    #[serde(default)]
    pub renown: BTreeMap<PlayerId, i64>,
    /// The trace map.
    #[serde(default)]
    pub traces: Traces,
    /// The number of the last probe or report.
    #[serde(default)]
    pub last_id: u64,
}

/// A command of scouting and espionage.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum IntelCommand {
    /// Send a probe from the capital.
    Send {
        /// Who.
        player: PlayerId,
        /// Where and what for.
        target: Target,
    },
    /// Set the Abwehr of the realm.
    Guard {
        /// Who.
        player: PlayerId,
        /// How.
        guard: Guard,
    },
    /// Give the own star chart to another realm.
    GiveChart {
        /// Who gives.
        player: PlayerId,
        /// Who gets it.
        receiver: PlayerId,
    },
    /// Share a found trace into the trace map.
    ShareTrace {
        /// Who.
        player: PlayerId,
        /// Which.
        trace: String,
    },
}

/// What a command of scouting did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum IntelEvent {
    /// A probe started.
    ProbeSent {
        /// Whose.
        player: PlayerId,
        /// The probe.
        probe: u64,
        /// Where and what for.
        target: Target,
        /// When it arrives.
        arrives: GameMs,
        /// The Adamant it cost.
        cost: i64,
    },
    /// The Abwehr was set.
    Guarded {
        /// Whose.
        player: PlayerId,
        /// How.
        guard: Guard,
        /// The Adamant it cost.
        cost: i64,
    },
    /// A star chart was given.
    ChartGiven {
        /// Who gave it.
        player: PlayerId,
        /// Who got it.
        receiver: PlayerId,
        /// How many systems were new to the receiver.
        systems: u32,
    },
    /// A trace was shared into the map.
    TraceShared {
        /// Who.
        player: PlayerId,
        /// Which.
        trace: String,
        /// The renown it gave.
        renown: i64,
    },
}

/// Why a command of scouting was refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum IntelRefusal {
    /// The realm has no capital to start from.
    #[error("Du hast keine Hauptwelt, von der ein Spähschädel starten kann")]
    NoCapital,
    /// The system does not exist.
    #[error("Dieses System gibt es nicht")]
    UnknownSystem,
    /// The target lies in the fog.
    #[error("Dieses System liegt im Nebel. Erkunde es zuerst.")]
    InFog,
    /// The world is the player's own.
    #[error("Das ist deine eigene Welt")]
    OwnWorld,
    /// The world has no owner whose chart could be stolen.
    #[error("Diese Welt gehört keinem Reich")]
    NoHolder,
    /// A probe already flies there.
    #[error("Ein Spähschädel ist schon unterwegs")]
    Underway,
    /// Too many probes in flight.
    #[error("Schon {0} Spähschädel unterwegs")]
    TooMany(i64),
    /// The Abwehr is already set so.
    #[error("Die Abwehr steht schon so")]
    Unchanged,
    /// The receiver of a chart is the giver.
    #[error("Die eigene Sternkarte kennst du schon")]
    SelfChart,
    /// The trace is not the player's to share.
    #[error("Diese Spur hast du nicht gefunden")]
    TraceNotFound,
    /// The trace is in the map already.
    #[error("Diese Spur steht schon in der Karte")]
    AlreadyShared,
}

impl From<IntelRefusal> for Refusal {
    fn from(refusal: IntelRefusal) -> Self {
        Self::Intel(refusal)
    }
}

/// The map distance between two systems, in map units.
#[must_use]
pub fn distance(world: &World, from: SystemRef, destination: SystemRef) -> Option<i64> {
    let start = world.universe.systems.get(&from)?;
    let finish = world.universe.systems.get(&destination)?;
    let (east, south) = (finish.east - start.east, finish.south - start.south);
    let square = east.saturating_mul(east).saturating_add(south.saturating_mul(south));
    Some(square.isqrt())
}

/// The flight time of a probe from `from` to `destination`.
#[must_use]
pub fn flight_ms(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    from: SystemRef,
    destination: SystemRef,
) -> Option<i64> {
    let length = distance(world, from, destination)?;
    Some(
        settings
            .value(Param::IntelFlightBaseMs, moment)
            .saturating_add(length.saturating_mul(settings.value(Param::IntelFlightMsPerUnit, moment))),
    )
}

/// How a realm sees a system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Sight {
    /// Not known: only that a star is there, if at all.
    Hidden,
    /// Known, but who settles there is not.
    Known,
    /// Explored: who settles there is visible until then.
    Scouted(GameMs),
    /// An own world lies there: always visible.
    Full,
}

impl Sight {
    /// Whether the owners of the worlds there are visible.
    #[must_use]
    pub fn sees_owners(self) -> bool {
        matches!(self, Self::Scouted(_) | Self::Full)
    }
}

/// How `player` sees `system` at `moment`.
#[must_use]
pub fn sight(world: &World, player: PlayerId, system: SystemRef, moment: GameMs) -> Sight {
    if world
        .universe
        .worlds_of(player)
        .any(|(place, _)| place.system_ref() == system)
    {
        return Sight::Full;
    }
    if let Some(until) = world
        .intel
        .sightings
        .get(&player)
        .and_then(|sighted| sighted.get(&system))
        .filter(|until| **until > moment)
    {
        return Sight::Scouted(*until);
    }
    if world.universe.knows(player, system) {
        Sight::Known
    } else {
        Sight::Hidden
    }
}

impl Intel {
    /// The reports of `player`, newest first.
    pub fn reports_of(&self, player: PlayerId) -> impl Iterator<Item = &Report> {
        self.reports.iter().rev().filter(move |report| report.owner == player)
    }

    /// The report with this number, if it is `player`'s.
    #[must_use]
    pub fn report(&self, player: PlayerId, id: u64) -> Option<&Report> {
        self.reports_of(player).find(|report| report.id == id)
    }

    /// The newest report of `player` on the world `place`.
    #[must_use]
    pub fn latest_on(&self, player: PlayerId, place: Place) -> Option<&Report> {
        self.reports_of(player)
            .find(|report| matches!(report.finding, Finding::Spied { world, .. } if world == place))
    }

    /// The probes of `player` in flight.
    pub fn probes_of(&self, player: PlayerId) -> impl Iterator<Item = &Probe> {
        self.probes.iter().filter(move |probe| probe.owner == player)
    }

    /// The probe of `player` flying to `target`.
    #[must_use]
    pub fn underway(&self, player: PlayerId, target: Target) -> Option<&Probe> {
        self.probes_of(player).find(|probe| probe.target == target)
    }

    /// The Abwehr of `player`.
    #[must_use]
    pub fn guard_of(&self, player: PlayerId) -> Guard {
        self.guards.get(&player).copied().unwrap_or_default()
    }

    fn next_id(&mut self) -> u64 {
        self.last_id += 1;
        self.last_id
    }

    fn file(&mut self, settings: &Settings, owner: PlayerId, taken: GameMs, finding: Finding) {
        let id = self.next_id();
        self.reports.push(Report {
            id,
            owner,
            taken,
            finding,
        });
        let kept = usize::try_from(settings.value(Param::IntelReportsKept, taken).max(1)).unwrap_or(usize::MAX);
        let count = self.reports.iter().filter(|report| report.owner == owner).count();
        let mut surplus = count.saturating_sub(kept);
        if surplus == 0 {
            return;
        }
        self.reports.retain(|report| {
            if surplus > 0 && report.owner == owner {
                surplus -= 1;
                false
            } else {
                true
            }
        });
    }

    /// The next moment something of scouting is due: a probe or the signal.
    #[must_use]
    pub fn next_due(&self, settings: &Settings, since: GameMs) -> Option<GameMs> {
        let signal = self
            .traces
            .appeared
            .is_none()
            .then(|| GameMs(settings.value(Param::SpurenSignalAfterMs, since)));
        self.probes.iter().map(|probe| probe.arrives).chain(signal).min()
    }
}

/// Applies a command of scouting.
///
/// # Errors
///
/// Refuses what the rules do not allow.
pub fn apply(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    command: &IntelCommand,
) -> Result<Vec<EventKind>, Refusal> {
    match command {
        IntelCommand::Send { player, target } => send(world, settings, moment, *player, *target),
        IntelCommand::Guard { player, guard } => set_guard(world, settings, moment, *player, *guard),
        IntelCommand::GiveChart { player, receiver } => give_chart(world, *player, *receiver),
        IntelCommand::ShareTrace { player, trace } => share_trace(world, settings, moment, *player, trace),
    }
}

fn capital(world: &World, player: PlayerId) -> Result<Place, Refusal> {
    if !world.players.contains_key(&player) {
        return Err(Refusal::UnknownPlayer);
    }
    world
        .players
        .get(&player)
        .and_then(|seat| seat.capital)
        .filter(|place| {
            world
                .universe
                .planets
                .get(place)
                .is_some_and(|planet| planet.owner == Some(player))
        })
        .ok_or(IntelRefusal::NoCapital.into())
}

fn pay_adamant(world: &mut World, place: Place, adamant: i64) -> Result<(), Refusal> {
    let price = Price {
        adamant,
        psikristall: 0,
    };
    let planet = world.universe.planets.get_mut(&place).ok_or(Refusal::UnknownWorld)?;
    if !planet.affords(price) {
        return Err(Refusal::CannotPay(price));
    }
    planet.pay_price(price);
    Ok(())
}

fn check_target(world: &World, player: PlayerId, target: Target, moment: GameMs) -> Result<(), Refusal> {
    let system = target.system();
    if !world.universe.systems.contains_key(&system) {
        return Err(IntelRefusal::UnknownSystem.into());
    }
    let (Target::World(place) | Target::Chart(place)) = target else {
        return Ok(());
    };
    let planet = world.universe.planets.get(&place).ok_or(Refusal::UnknownWorld)?;
    if planet.owner == Some(player) {
        return Err(IntelRefusal::OwnWorld.into());
    }
    if sight(world, player, system, moment) == Sight::Hidden {
        return Err(IntelRefusal::InFog.into());
    }
    if matches!(target, Target::Chart(_)) && planet.owner.is_none() {
        return Err(IntelRefusal::NoHolder.into());
    }
    Ok(())
}

fn send(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    target: Target,
) -> Result<Vec<EventKind>, Refusal> {
    let from = capital(world, player)?;
    check_target(world, player, target, moment)?;
    if world.intel.underway(player, target).is_some() {
        return Err(IntelRefusal::Underway.into());
    }
    let most = settings.value(Param::IntelProbesMax, moment);
    if i64::try_from(world.intel.probes_of(player).count()).unwrap_or(i64::MAX) >= most {
        return Err(IntelRefusal::TooMany(most).into());
    }
    let flight =
        flight_ms(world, settings, moment, from.system_ref(), target.system()).ok_or(IntelRefusal::UnknownSystem)?;
    let cost = settings.value(Param::IntelProbeCostAdamant, moment);
    pay_adamant(world, from, cost)?;
    let probe = world.intel.next_id();
    let arrives = GameMs(moment.0.saturating_add(flight));
    world.intel.probes.push(Probe {
        id: probe,
        owner: player,
        from,
        target,
        launched: moment,
        arrives,
    });
    world.intel.probes.sort_by_key(|flying| (flying.arrives, flying.id));
    Ok(vec![EventKind::Intel(IntelEvent::ProbeSent {
        player,
        probe,
        target,
        arrives,
        cost,
    })])
}

fn set_guard(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    guard: Guard,
) -> Result<Vec<EventKind>, Refusal> {
    let from = capital(world, player)?;
    if world.intel.guard_of(player) == guard {
        return Err(IntelRefusal::Unchanged.into());
    }
    let cost = if guard == Guard::Off {
        0
    } else {
        settings.value(Param::IntelGuardCostAdamant, moment)
    };
    pay_adamant(world, from, cost)?;
    world.intel.guards.insert(player, guard);
    Ok(vec![EventKind::Intel(IntelEvent::Guarded { player, guard, cost })])
}

fn learn(world: &mut World, receiver: PlayerId, systems: &BTreeSet<SystemRef>) -> u32 {
    let mut fresh = 0;
    for system in systems {
        if !world.universe.knows(receiver, *system) {
            world.universe.reveal(receiver, *system);
            fresh += 1;
        }
    }
    fresh
}

fn give_chart(world: &mut World, player: PlayerId, receiver: PlayerId) -> Result<Vec<EventKind>, Refusal> {
    if !world.players.contains_key(&player) || !world.players.contains_key(&receiver) {
        return Err(Refusal::UnknownPlayer);
    }
    if player == receiver {
        return Err(IntelRefusal::SelfChart.into());
    }
    let chart = world.universe.knowledge.get(&player).cloned().unwrap_or_default();
    let systems = learn(world, receiver, &chart);
    Ok(vec![EventKind::Intel(IntelEvent::ChartGiven {
        player,
        receiver,
        systems,
    })])
}

fn share_trace(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    trace: &str,
) -> Result<Vec<EventKind>, Refusal> {
    if !world.players.contains_key(&player) {
        return Err(Refusal::UnknownPlayer);
    }
    let field = traces::spec(trace).ok_or(IntelRefusal::TraceNotFound)?;
    if !field.needs.is_empty() || !world.intel.traces.found_by(player, trace) {
        return Err(IntelRefusal::TraceNotFound.into());
    }
    if world.intel.traces.shared.contains_key(trace) {
        return Err(IntelRefusal::AlreadyShared.into());
    }
    world.intel.traces.shared.insert(trace.to_owned(), player);
    let renown = settings.value(Param::SpurenShareRenown, moment);
    *world.intel.renown.entry(player).or_default() += renown;
    Ok(vec![EventKind::Intel(IntelEvent::TraceShared {
        player,
        trace: trace.to_owned(),
        renown,
    })])
}

/// Lands every probe due by `until` and lets the signal appear, each at its
/// own moment after the worlds have yielded up to it.
pub fn settle(world: &mut World, settings: &Settings, until: GameMs) {
    while let Some(next) = world
        .intel
        .next_due(settings, world.settled)
        .filter(|next| *next <= until)
    {
        // The signal falls due by the number valid when `next_due` named it.
        let signal = GameMs(settings.value(Param::SpurenSignalAfterMs, world.settled));
        world.produce(settings, next);
        if world.intel.traces.appeared.is_none() && signal <= next {
            appear(world, settings, next);
            continue;
        }
        let Some(index) = world.intel.probes.iter().position(|probe| probe.arrives <= next) else {
            return;
        };
        let probe = world.intel.probes.remove(index);
        land(world, settings, probe);
    }
}

fn appear(world: &mut World, settings: &Settings, moment: GameMs) {
    let systems: Vec<SystemRef> = world.universe.systems.keys().copied().collect();
    let seed = u64::try_from(settings.value(Param::UniverseSeed, moment)).unwrap_or(0);
    let mut random = Rng::new(seed);
    world.intel.traces.place(&systems, &mut random);
    world.intel.traces.appeared = Some(moment);
}

fn land(world: &mut World, settings: &Settings, probe: Probe) {
    let moment = probe.arrives;
    let finding = match probe.target {
        Target::System(system) => explore(world, settings, probe.owner, system, moment),
        Target::World(place) | Target::Chart(place) => {
            let holder = world.universe.planets.get(&place).and_then(|planet| planet.owner);
            match holder.filter(|holder| world.intel.guard_of(*holder) != Guard::Off) {
                Some(guard) if caught(settings, &probe) => intercept(world, settings, &probe, place, guard),
                _ => spy_on(world, settings, probe.owner, probe.target, place, true),
            }
        }
    };
    world.intel.file(settings, probe.owner, moment, finding);
}

fn caught(settings: &Settings, probe: &Probe) -> bool {
    let seed = u64::try_from(settings.value(Param::UniverseSeed, probe.arrives)).unwrap_or(0);
    let roll = Rng::new(seed.wrapping_add(probe.id)).below(u64::try_from(PER_MILLE).unwrap_or(1));
    i64::try_from(roll).unwrap_or(i64::MAX) < settings.value(Param::IntelGuardCatchPermille, probe.arrives)
}

fn intercept(world: &mut World, settings: &Settings, probe: &Probe, place: Place, defender: PlayerId) -> Finding {
    let deceived = world.intel.guard_of(defender) == Guard::Deceive;
    world.intel.file(
        settings,
        defender,
        probe.arrives,
        Finding::Caught {
            world: place,
            intruder: probe.owner,
            deceived,
        },
    );
    if deceived {
        spy_on(world, settings, probe.owner, probe.target, place, false)
    } else {
        Finding::Lost { target: probe.target }
    }
}

fn explore(world: &mut World, settings: &Settings, player: PlayerId, system: SystemRef, moment: GameMs) -> Finding {
    world.universe.reveal(player, system);
    let until = GameMs(moment.0.saturating_add(settings.value(Param::IntelSightingMs, moment)));
    world.intel.sightings.entry(player).or_default().insert(system, until);
    let settled = world
        .universe
        .planets
        .iter()
        .filter(|(place, _)| place.system_ref() == system)
        .filter_map(|(place, planet)| planet.owner.map(|owner| (*place, owner)))
        .collect();
    let traces = if world.intel.traces.appeared.is_some() {
        world.intel.traces.explore(player, system)
    } else {
        Vec::new()
    };
    Finding::Explored {
        system,
        settled,
        traces,
    }
}

fn scaled(value: i64, permille: i64) -> i64 {
    value.saturating_mul(permille) / PER_MILLE
}

fn spy_on(
    world: &mut World,
    settings: &Settings,
    player: PlayerId,
    target: Target,
    place: Place,
    genuine: bool,
) -> Finding {
    let Some(planet) = world.universe.planets.get(&place) else {
        return Finding::Lost { target };
    };
    let holder = planet.owner;
    if let (Target::Chart(_), Some(holder)) = (target, holder) {
        let chart = world.universe.knowledge.get(&holder).cloned().unwrap_or_default();
        let chart = if genuine { chart } else { BTreeSet::new() };
        let systems = learn(world, player, &chart);
        return Finding::ChartStolen {
            world: place,
            holder,
            systems,
        };
    }
    let share = if genuine {
        PER_MILLE
    } else {
        settings.value(Param::IntelGuardFalsePermille, world.settled)
    };
    Finding::Spied {
        world: place,
        holder,
        stock: planet
            .stock
            .iter()
            .map(|(good, amount)| (*good, scaled(*amount, share)))
            .collect(),
        facilities: planet
            .facilities
            .iter()
            .map(|(facility, level)| (*facility, scaled(*level, share)))
            .collect(),
        workshops: u32::try_from(planet.workshops.len()).unwrap_or(u32::MAX),
        genuine,
    }
}

/// The events of a command of scouting, numbered.
pub fn numbered(world: &mut World, settings: &Settings, moment: GameMs, kinds: Vec<EventKind>) -> Vec<Event> {
    kinds
        .into_iter()
        .map(|kind| world.event(settings, moment, kind))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Command;

    const LEA: PlayerId = PlayerId(1);
    const KALT: PlayerId = PlayerId(2);

    fn round() -> (World, Settings) {
        let mut world = World::default();
        let settings = Settings::defaults();
        for name in ["Lea", "Kaltmark"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        (world, settings)
    }

    fn play(world: &mut World, settings: &Settings, moment: i64, command: IntelCommand) -> Result<Vec<Event>, Refusal> {
        world.apply(settings, GameMs(moment), &Command::Intel(command))
    }

    fn home(world: &World, player: PlayerId) -> Place {
        world.players[&player].capital.unwrap()
    }

    fn send(target: Target) -> IntelCommand {
        IntelCommand::Send { player: LEA, target }
    }

    #[test]
    fn exploring_reveals_who_settles_for_a_while() {
        let (mut world, settings) = round();
        let foe = home(&world, KALT);
        let system = foe.system_ref();
        world.universe.knowledge.get_mut(&LEA).unwrap().remove(&system);
        assert_eq!(sight(&world, LEA, system, GameMs(0)), Sight::Hidden);
        let events = play(&mut world, &settings, 0, send(Target::System(system))).unwrap();
        let flight = flight_ms(&world, &settings, GameMs(0), home(&world, LEA).system_ref(), system).unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Intel(IntelEvent::ProbeSent {
                player: LEA,
                probe: 1,
                target: Target::System(system),
                arrives: GameMs(flight),
                cost: 500
            })
        );
        assert_eq!(
            world.universe.planets[&home(&world, LEA)].stock_of(Good::Adamant),
            19_500
        );
        assert_eq!(
            play(&mut world, &settings, 0, send(Target::System(system))),
            Err(Refusal::Intel(IntelRefusal::Underway))
        );
        let later = world.as_of(&settings, GameMs(flight));
        assert_eq!(later.intel.probes, Vec::new());
        assert_eq!(
            sight(&later, LEA, system, GameMs(flight)),
            Sight::Scouted(GameMs(flight + 86_400_000))
        );
        assert!(sight(&later, LEA, system, GameMs(flight)).sees_owners());
        assert_eq!(sight(&later, LEA, system, GameMs(flight + 86_400_000)), Sight::Known);
        let report = later.intel.reports_of(LEA).next().unwrap();
        assert_eq!(report.taken, GameMs(flight));
        let Finding::Explored { settled, .. } = &report.finding else {
            panic!("explored")
        };
        assert!(settled.contains(&(foe, KALT)));
        assert_eq!(sight(&later, KALT, system, GameMs(0)), Sight::Full);
        assert_eq!(
            later.intel.traces.appeared, None,
            "a probe does not bring the signal early"
        );
    }

    #[test]
    fn spying_needs_sight_and_reports_stock_and_buildings() {
        let (mut world, settings) = round();
        let foe = home(&world, KALT);
        world
            .universe
            .knowledge
            .get_mut(&LEA)
            .unwrap()
            .remove(&foe.system_ref());
        assert_eq!(
            play(&mut world, &settings, 0, send(Target::World(foe))),
            Err(Refusal::Intel(IntelRefusal::InFog))
        );
        world.universe.reveal(LEA, foe.system_ref());
        let mine = home(&world, LEA);
        assert_eq!(
            play(&mut world, &settings, 0, send(Target::World(mine))),
            Err(Refusal::Intel(IntelRefusal::OwnWorld))
        );
        play(&mut world, &settings, 0, send(Target::World(foe))).unwrap();
        let arrives = world.intel.probes[0].arrives;
        world.advance(&settings, arrives);
        let report = world.intel.latest_on(LEA, foe).unwrap();
        let Finding::Spied {
            holder,
            stock,
            facilities,
            genuine,
            ..
        } = &report.finding
        else {
            panic!("spied")
        };
        assert_eq!(*holder, Some(KALT));
        assert!(*genuine);
        assert_eq!(
            stock[&Good::Adamant],
            world.universe.planets[&foe].stock_of(Good::Adamant)
        );
        assert_eq!(facilities[&Facility::SunCathedral], 2);
        assert_eq!(world.intel.report(LEA, report.id), Some(report));
        assert_eq!(world.intel.report(KALT, report.id), None);
    }

    #[test]
    fn the_abwehr_catches_or_deceives() {
        let (mut world, mut settings) = round();
        let foe = home(&world, KALT);
        world.universe.reveal(LEA, foe.system_ref());
        settings
            .change(Param::IntelGuardCatchPermille, 1000, GameMs(0), true)
            .unwrap();
        let guard = |guard| IntelCommand::Guard { player: KALT, guard };
        let events = play(&mut world, &settings, 0, guard(Guard::Watch)).unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Intel(IntelEvent::Guarded {
                player: KALT,
                guard: Guard::Watch,
                cost: 2000
            })
        );
        assert_eq!(
            play(&mut world, &settings, 0, guard(Guard::Watch)),
            Err(Refusal::Intel(IntelRefusal::Unchanged))
        );
        play(&mut world, &settings, 0, send(Target::World(foe))).unwrap();
        let arrives = world.intel.probes[0].arrives;
        world.advance(&settings, arrives);
        assert_eq!(
            world.intel.reports_of(LEA).next().unwrap().finding,
            Finding::Lost {
                target: Target::World(foe)
            }
        );
        assert_eq!(
            world.intel.reports_of(KALT).next().unwrap().finding,
            Finding::Caught {
                world: foe,
                intruder: LEA,
                deceived: false
            }
        );
        play(&mut world, &settings, arrives.0, guard(Guard::Deceive)).unwrap();
        play(&mut world, &settings, arrives.0, send(Target::World(foe))).unwrap();
        let second = world.intel.probes[0].arrives;
        world.advance(&settings, second);
        let Finding::Spied { stock, genuine, .. } = &world.intel.reports_of(LEA).next().unwrap().finding else {
            panic!("a false report")
        };
        assert!(!genuine);
        let truth = world.universe.planets[&foe].stock_of(Good::Psikristall);
        assert_eq!(stock[&Good::Psikristall], truth * 400 / 1000);
        let events = play(&mut world, &settings, second.0, guard(Guard::Off)).unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Intel(IntelEvent::Guarded {
                player: KALT,
                guard: Guard::Off,
                cost: 0
            })
        );
    }

    #[test]
    fn a_chart_is_given_or_stolen() {
        let (mut world, settings) = round();
        let foe = home(&world, KALT);
        let theirs = world.universe.knowledge[&KALT].clone();
        let events = play(
            &mut world,
            &settings,
            0,
            IntelCommand::GiveChart {
                player: KALT,
                receiver: LEA,
            },
        )
        .unwrap();
        let EventKind::Intel(IntelEvent::ChartGiven { systems, .. }) = events[0].kind else {
            panic!("given")
        };
        assert!(systems > 0);
        assert!(theirs.iter().all(|system| world.universe.knows(LEA, *system)));
        assert_eq!(
            play(
                &mut world,
                &settings,
                0,
                IntelCommand::GiveChart {
                    player: LEA,
                    receiver: LEA
                }
            ),
            Err(Refusal::Intel(IntelRefusal::SelfChart))
        );
        world.universe.reveal(KALT, SystemRef { galaxy: 3, system: 7 });
        play(&mut world, &settings, 0, send(Target::Chart(foe))).unwrap();
        let arrives = world.intel.probes[0].arrives;
        world.advance(&settings, arrives);
        assert_eq!(
            world.intel.reports_of(LEA).next().unwrap().finding,
            Finding::ChartStolen {
                world: foe,
                holder: KALT,
                systems: 1
            }
        );
        let free = *world
            .universe
            .planets
            .iter()
            .find(|(place, planet)| planet.owner.is_none() && world.universe.knows(LEA, place.system_ref()))
            .unwrap()
            .0;
        assert_eq!(
            play(&mut world, &settings, arrives.0, send(Target::Chart(free))),
            Err(Refusal::Intel(IntelRefusal::NoHolder))
        );
    }

    #[test]
    fn probes_are_limited_and_cost() {
        let (mut world, mut settings) = round();
        settings.change(Param::IntelProbesMax, 1, GameMs(0), true).unwrap();
        let systems: Vec<SystemRef> = world.universe.systems.keys().copied().take(2).collect();
        play(&mut world, &settings, 0, send(Target::System(systems[0]))).unwrap();
        assert_eq!(
            play(&mut world, &settings, 0, send(Target::System(systems[1]))),
            Err(Refusal::Intel(IntelRefusal::TooMany(1)))
        );
        settings.change(Param::IntelProbesMax, 9, GameMs(0), true).unwrap();
        settings
            .change(Param::IntelProbeCostAdamant, 50_000_000, GameMs(0), true)
            .unwrap();
        assert!(matches!(
            play(&mut world, &settings, 0, send(Target::System(systems[1]))),
            Err(Refusal::CannotPay(_))
        ));
        let nowhere = SystemRef { galaxy: 99, system: 1 };
        assert_eq!(
            play(&mut world, &settings, 0, send(Target::System(nowhere))),
            Err(Refusal::Intel(IntelRefusal::UnknownSystem))
        );
        let stranger = IntelCommand::Send {
            player: PlayerId(9),
            target: Target::System(systems[1]),
        };
        assert_eq!(play(&mut world, &settings, 0, stranger), Err(Refusal::UnknownPlayer));
    }

    #[test]
    fn only_the_newest_reports_are_kept() {
        let (mut world, mut settings) = round();
        settings.change(Param::IntelReportsKept, 2, GameMs(0), true).unwrap();
        for _ in 0..3 {
            world.intel.file(
                &settings,
                LEA,
                GameMs(0),
                Finding::Lost {
                    target: Target::System(SystemRef { galaxy: 1, system: 1 }),
                },
            );
        }
        world.intel.file(
            &settings,
            KALT,
            GameMs(0),
            Finding::Lost {
                target: Target::System(SystemRef { galaxy: 1, system: 1 }),
            },
        );
        let kept: Vec<u64> = world.intel.reports_of(LEA).map(|report| report.id).collect();
        assert_eq!(kept, vec![3, 2]);
        assert_eq!(world.intel.reports_of(KALT).count(), 1);
    }

    #[test]
    fn knowledge_ages_by_its_category() {
        let settings = Settings::defaults();
        let hour = 3_600_000;
        let at = |category: Category, age| category.freshness(&settings, GameMs(0), age);
        assert_eq!(at(Category::Lasting, 1000 * hour), Freshness::Fresh);
        assert_eq!(at(Category::Slow, 24 * hour), Freshness::Fresh);
        assert_eq!(at(Category::Slow, 25 * hour), Freshness::Ageing);
        assert_eq!(at(Category::Slow, 216 * hour), Freshness::Stale);
        assert_eq!(at(Category::Fleeting, 2 * hour), Freshness::Fresh);
        assert_eq!(at(Category::Fleeting, 3 * hour), Freshness::Ageing);
        assert_eq!(at(Category::Fleeting, 24 * hour), Freshness::Stale);
        assert_eq!(Category::ALL.len(), 3);
    }

    #[test]
    fn the_signal_appears_and_traces_are_found_and_shared() {
        let (mut world, mut settings) = round();
        settings
            .change(Param::SpurenSignalAfterMs, 1000, GameMs(0), true)
            .unwrap();
        assert_eq!(world.intel.next_due(&settings, GameMs(0)), Some(GameMs(1000)));
        world.advance(&settings, GameMs(2000));
        assert_eq!(world.intel.traces.appeared, Some(GameMs(1000)));
        assert_eq!(world.intel.traces.places.len(), 7);
        assert_eq!(world.players[&LEA].home.ore, 204, "the worlds yield around the signal");
        let share = |trace: &str| IntelCommand::ShareTrace {
            player: LEA,
            trace: trace.to_owned(),
        };
        let events = play(&mut world, &settings, 2000, share(traces::FIRST_SIGNAL)).unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Intel(IntelEvent::TraceShared {
                player: LEA,
                trace: traces::FIRST_SIGNAL.to_owned(),
                renown: 10
            })
        );
        assert_eq!(world.intel.renown[&LEA], 10);
        assert_eq!(
            play(&mut world, &settings, 2000, share(traces::FIRST_SIGNAL)),
            Err(Refusal::Intel(IntelRefusal::AlreadyShared))
        );
        assert_eq!(
            play(&mut world, &settings, 2000, share("sonde")),
            Err(Refusal::Intel(IntelRefusal::TraceNotFound))
        );
        assert_eq!(
            play(&mut world, &settings, 2000, share("auge")),
            Err(Refusal::Intel(IntelRefusal::TraceNotFound))
        );
        let probe = world.intel.traces.places["sonde"];
        play(&mut world, &settings, 2000, send(Target::System(probe))).unwrap();
        let arrives = world.intel.probes[0].arrives;
        world.advance(&settings, arrives);
        assert_eq!(world.intel.traces.state(LEA, "sonde"), TraceState::Mine);
        assert_eq!(world.intel.traces.state(KALT, "sonde"), TraceState::Held(LEA));
        play(&mut world, &settings, arrives.0, share("sonde")).unwrap();
        assert_eq!(world.intel.traces.state(KALT, "sonde"), TraceState::Open);
        assert_eq!(world.intel.next_due(&settings, arrives), None);
        assert_eq!(
            world.intel.traces.appeared,
            Some(GameMs(1000)),
            "the signal appears once"
        );
    }

    #[test]
    fn landing_is_the_same_step_by_step_and_at_once() {
        let (mut world, settings) = round();
        let foe = home(&world, KALT);
        world.universe.reveal(LEA, foe.system_ref());
        play(&mut world, &settings, 0, send(Target::World(foe))).unwrap();
        let arrives = world.intel.probes[0].arrives.0;
        let at_once = world.as_of(&settings, GameMs(arrives + 5000));
        let mut stepwise = world.clone();
        let mut moment = 0;
        while moment < arrives + 5000 {
            moment += 777;
            stepwise.advance(&settings, GameMs(moment.min(arrives + 5000)));
        }
        assert_eq!(at_once, stepwise);
    }

    #[test]
    fn distance_and_flight_follow_the_map() {
        let (mut world, settings) = round();
        let first = SystemRef { galaxy: 1, system: 1 };
        let second = SystemRef { galaxy: 1, system: 2 };
        world
            .universe
            .systems
            .insert(first, crate::universe::StarSystem { east: 100, south: 50 });
        world
            .universe
            .systems
            .insert(second, crate::universe::StarSystem { east: 400, south: 450 });
        assert_eq!(distance(&world, first, second), Some(500));
        assert_eq!(distance(&world, second, first), Some(500));
        assert_eq!(distance(&world, first, SystemRef { galaxy: 9, system: 9 }), None);
        assert_eq!(
            flight_ms(&world, &settings, GameMs(0), first, second),
            Some(600_000 + 500 * 900)
        );
    }

    #[test]
    fn only_scouted_or_own_systems_show_owners() {
        assert!(!Sight::Hidden.sees_owners());
        assert!(!Sight::Known.sees_owners());
        assert!(Sight::Full.sees_owners());
        assert!(Sight::Scouted(GameMs(1)).sees_owners());
    }

    #[test]
    fn the_limit_of_reports_counts_exactly() {
        let (mut world, mut settings) = round();
        let lost = || Finding::Lost {
            target: Target::System(SystemRef { galaxy: 1, system: 1 }),
        };
        settings.change(Param::IntelReportsKept, 2, GameMs(0), true).unwrap();
        world.intel.file(&settings, LEA, GameMs(0), lost());
        world.intel.file(&settings, LEA, GameMs(0), lost());
        assert_eq!(world.intel.reports_of(LEA).count(), 2, "exactly the limit stays");
        settings.change(Param::IntelReportsKept, 1, GameMs(0), true).unwrap();
        world.intel.file(&settings, LEA, GameMs(0), lost());
        let kept: Vec<u64> = world.intel.reports_of(LEA).map(|report| report.id).collect();
        assert_eq!(kept, vec![3], "two of three go");
    }

    #[test]
    fn a_chart_needs_two_known_realms() {
        let (mut world, settings) = round();
        for (player, receiver) in [(LEA, PlayerId(9)), (PlayerId(9), LEA)] {
            assert_eq!(
                play(&mut world, &settings, 0, IntelCommand::GiveChart { player, receiver }),
                Err(Refusal::UnknownPlayer)
            );
        }
    }

    #[test]
    fn the_catch_is_the_shown_chance_and_no_more() {
        let (mut world, mut settings) = round();
        let foe = home(&world, KALT);
        world.universe.reveal(LEA, foe.system_ref());
        world.intel.guards.insert(KALT, Guard::Watch);
        let seed = u64::try_from(settings.value(Param::UniverseSeed, GameMs(0))).unwrap();
        let roll = Rng::new(seed.wrapping_add(1)).below(1000);
        settings
            .change(
                Param::IntelGuardCatchPermille,
                i64::try_from(roll).unwrap(),
                GameMs(0),
                true,
            )
            .unwrap();
        play(&mut world, &settings, 0, send(Target::World(foe))).unwrap();
        let arrives = world.intel.probes[0].arrives;
        world.advance(&settings, arrives);
        assert!(
            matches!(
                world.intel.reports_of(LEA).next().unwrap().finding,
                Finding::Spied { genuine: true, .. }
            ),
            "a roll equal to the chance passes"
        );
        assert_eq!(world.intel.reports_of(KALT).count(), 0);
    }
}
