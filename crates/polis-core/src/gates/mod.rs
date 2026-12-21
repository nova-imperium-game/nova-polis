//! Jump gates, the guild of navigators and the dark matter streams between
//! the galaxies (okf/features/gates-ordal.md; sections 16, 30, 35, 37 to 40,
//! 89 and 90 of the ideas).
//!
//! A gate links two star systems. Each end is a side that wears by its idle
//! time and by the freight sent from it; the guild that keeps the gate
//! restores it with dark matter (inside a galaxy) or Richtquarz (a bridge
//! between galaxies). Wear, upkeep, the streams and Ordal run in pulses of
//! `gates.pulse_ms` on a fixed grid of game time, so the world is the same
//! whether it is read often or seldom.

pub mod chronicle;
pub mod drift;
pub mod guild;
pub mod marks;
pub mod orders;
pub mod purse;
pub mod travel;

use std::collections::{BTreeMap, BTreeSet};

use polis_config::{GameMs, Param, Settings};

pub use chronicle::Entry;
pub use drift::Conjunction;
pub use guild::{Career, Guild, GuildId};
pub use orders::{Happening, Order};

use crate::rng::Rng;
use crate::universe::{Good, PER_MILLE, SystemRef, Universe};
use crate::world::{PlayerId, World};

/// The number of a gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct GateId(pub u32);

/// What a gate spans.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Span {
    /// Two systems of one galaxy; kept with dark matter.
    Inner,
    /// Two galaxies; kept with Richtquarz.
    Bridge,
    /// The exit of a corridor: from a bridge to a third galaxy; half the
    /// cost, twice the wear.
    Exit {
        /// The bridge it leaves.
        bridge: GateId,
    },
}

impl Span {
    /// Whether Richtquarz keeps it (else dark matter).
    #[must_use]
    pub fn needs_quartz(self) -> bool {
        !matches!(self, Span::Inner)
    }
}

/// Where a gate is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stage {
    /// Ordered; the guild waits for the Richtquarz it needs.
    Waiting {
        /// The Richtquarz still missing (milli-units).
        quartz: i64,
    },
    /// The guild builds it.
    Building {
        /// When it opens.
        ready: GameMs,
    },
    /// In use.
    Open,
    /// Broken: a wreck in space, no route.
    Wreck,
}

/// One end of a gate.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Side {
    /// The system of this end; freight sent from here wears this side.
    pub from: SystemRef,
    /// The condition in milli-points (`gates.full` points is whole).
    pub condition: i64,
    /// Tonnes sent since the last pulse.
    pub freight: i64,
    /// Tonnes per pulse over the last week, newest last.
    pub recent: Vec<i64>,
    /// Points other players helped with this week.
    pub helped: i64,
}

impl Side {
    fn new(from: SystemRef, condition: i64) -> Self {
        Self {
            from,
            condition,
            freight: 0,
            recent: Vec::new(),
            helped: 0,
        }
    }

    /// The tonnes of the last week.
    #[must_use]
    pub fn week_freight(&self) -> i64 {
        self.recent.iter().sum()
    }
}

/// A jump gate.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Gate {
    /// The two ends.
    pub sides: Vec<Side>,
    /// What it spans.
    pub span: Span,
    /// Where it is in its life.
    pub stage: Stage,
    /// The guild it belongs to.
    pub keeper: GuildId,
    /// A player who took over the upkeep, if any.
    pub warden: Option<PlayerId>,
    /// Who ordered it; gets a share of the toll.
    pub orderer: Option<PlayerId>,
    /// Whether the guild locked it.
    pub locked: bool,
    /// Whether a fleet of the guild guards it.
    pub guarded: bool,
    /// Who hacked the lock.
    pub hackers: BTreeSet<PlayerId>,
    /// When it was last kept with Richtquarz or dark matter.
    pub fed_at: GameMs,
    /// Since when its upkeep is overdue.
    pub overdue: Option<GameMs>,
}

impl Gate {
    /// A new gate between `from` and `target`, whole, of the main guild.
    #[must_use]
    pub fn new(from: SystemRef, target: SystemRef, span: Span, full: i64, moment: GameMs) -> Self {
        Self {
            sides: vec![Side::new(from, full), Side::new(target, full)],
            span,
            stage: Stage::Open,
            keeper: guild::MAIN,
            warden: None,
            orderer: None,
            locked: false,
            guarded: false,
            hackers: BTreeSet::new(),
            fed_at: moment,
            overdue: None,
        }
    }

    /// The side that starts in `system`.
    #[must_use]
    pub fn side(&self, system: SystemRef) -> Option<&Side> {
        self.sides.iter().find(|side| side.from == system)
    }

    /// The end opposite `system`.
    #[must_use]
    pub fn other_end(&self, system: SystemRef) -> Option<SystemRef> {
        self.side(system)?;
        self.sides
            .iter()
            .map(|side| side.from)
            .find(|other_end| *other_end != system)
    }

    /// Whether it touches `system`.
    #[must_use]
    pub fn touches(&self, system: SystemRef) -> bool {
        self.side(system).is_some()
    }

    /// The weakest side, in milli-points.
    #[must_use]
    pub fn weakest(&self) -> i64 {
        self.sides.iter().map(|side| side.condition).min().unwrap_or(0)
    }

    /// Whether it carries traffic.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.stage == Stage::Open
    }

    /// The galaxies it joins, smaller first.
    #[must_use]
    pub fn galaxies(&self) -> (u32, u32) {
        let mut numbers: Vec<u32> = self.sides.iter().map(|side| side.from.galaxy).collect();
        numbers.sort_unstable();
        (
            numbers.first().copied().unwrap_or(0),
            numbers.last().copied().unwrap_or(0),
        )
    }
}

/// A stream of dark matter between two galaxies: a way for the pilots
/// (Lotsen) until it is mined out.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Stream {
    /// One galaxy.
    pub first: u32,
    /// The other.
    pub second: u32,
    /// The dark matter left (milli-units); at zero it carries no route.
    pub matter: i64,
}

impl Stream {
    /// Whether it still carries a route.
    #[must_use]
    pub fn carries(&self) -> bool {
        self.matter > 0
    }
}

/// A strike of the main guild: its gates stay shut until `ends`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Strike {
    /// When the gates open again.
    pub ends: GameMs,
    /// How many members voted for it.
    pub voted: i64,
    /// How many members the guild had.
    pub members: i64,
}

/// The gates, guilds and streams of a round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Gates {
    /// Whether the network was drawn (with the universe).
    pub founded: bool,
    /// The end of the last pulse.
    pub pulsed: GameMs,
    /// The gates.
    pub gates: BTreeMap<GateId, Gate>,
    /// The guilds of navigators.
    pub guilds: BTreeMap<GuildId, Guild>,
    /// The dark matter streams.
    pub streams: Vec<Stream>,
    /// The strike of the main guild under way, if any.
    #[serde(default)]
    pub strike: Option<Strike>,
    /// The careers of the navigators.
    pub careers: BTreeMap<PlayerId, Career>,
    /// What the Herold and the chronicle tell, newest last.
    pub chronicle: Vec<Entry>,
}

impl Gates {
    /// The strike of the main guild that still shuts its gates at `moment`:
    /// one whose end has passed no longer counts, even before the next
    /// Ordal pulse clears it.
    #[must_use]
    pub fn strike_at(&self, moment: GameMs) -> Option<Strike> {
        self.strike.filter(|strike| strike.ends > moment)
    }

    /// The next free number of a gate.
    #[must_use]
    pub fn next_id(&self) -> GateId {
        GateId(self.gates.keys().next_back().map_or(1, |last| last.0 + 1))
    }

    /// The gates that touch `system`.
    pub fn touching(&self, system: SystemRef) -> impl Iterator<Item = (&GateId, &Gate)> {
        self.gates.iter().filter(move |(_, gate)| gate.touches(system))
    }

    /// The gate between `from` and `target`, if any that is not a wreck.
    #[must_use]
    pub fn between(&self, from: SystemRef, target: SystemRef) -> Option<GateId> {
        self.gates
            .iter()
            .find(|(_, gate)| gate.stage != Stage::Wreck && gate.touches(from) && gate.touches(target))
            .map(|(id, _)| *id)
    }

    /// The main guild.
    #[must_use]
    pub fn main_guild(&self) -> Option<&Guild> {
        self.guilds.get(&guild::MAIN)
    }

    /// The standing of `player` with `guild`.
    #[must_use]
    pub fn standing(&self, settings: &Settings, moment: GameMs, guild: GuildId, player: PlayerId) -> i64 {
        self.guilds
            .get(&guild)
            .and_then(|kept| kept.standing.get(&player).copied())
            .unwrap_or_else(|| settings.value(Param::GatesStandingStart, moment))
    }

    /// Changes the standing of `player` with `guild` by `change`.
    pub fn shift_standing(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        guild: GuildId,
        player: PlayerId,
        change: i64,
    ) {
        let before = self.standing(settings, moment, guild, player);
        let full = settings.value(Param::GatesFull, moment);
        if let Some(kept) = self.guilds.get_mut(&guild) {
            kept.standing.insert(player, (before + change).clamp(0, full));
        }
    }

    /// Whether `player` is a navigator now: a member of a guild whose
    /// career has not lapsed.
    #[must_use]
    pub fn is_navigator(&self, settings: &Settings, moment: GameMs, player: PlayerId) -> bool {
        let lapse = settings.value(Param::GatesCareerLapseMs, moment);
        self.careers
            .get(&player)
            .is_some_and(|career| moment.0 - career.last.0 <= lapse)
    }

    /// Counts a deed of `player` towards the career of the navigators.
    pub fn deed(&mut self, player: PlayerId, moment: GameMs) {
        let career = self.careers.entry(player).or_insert(Career { deeds: 0, last: moment });
        career.deeds += 1;
        career.last = moment;
    }

    /// Writes `entry` to the chronicle, keeping its length.
    pub fn tell(&mut self, settings: &Settings, entry: Entry) {
        self.chronicle.push(entry);
        let keep = usize::try_from(settings.value(Param::GatesChronicleRows, entry.happened)).unwrap_or(usize::MAX);
        let surplus = self.chronicle.len().saturating_sub(keep);
        self.chronicle.drain(..surplus);
    }
}

/// `amount` per week, for one pulse.
#[must_use]
pub fn per_pulse(settings: &Settings, moment: GameMs, amount: i64) -> i64 {
    let week = settings.value(Param::GatesWeekMs, moment).max(1);
    let pulse = settings.value(Param::GatesPulseMs, moment);
    amount.saturating_mul(pulse) / week
}

/// Milli-points of `points`.
#[must_use]
pub fn milli(points: i64) -> i64 {
    points.saturating_mul(PER_MILLE)
}

/// `value` scaled by `share` ‰.
#[must_use]
pub fn share_of(value: i64, share: i64) -> i64 {
    value.saturating_mul(share) / PER_MILLE
}

fn draw_system(random: &mut Rng, galaxy: u32, systems: &[SystemRef]) -> Option<SystemRef> {
    let mine: Vec<SystemRef> = systems
        .iter()
        .copied()
        .filter(|system| system.galaxy == galaxy)
        .collect();
    let pick = usize::try_from(random.below(u64::try_from(mine.len()).unwrap_or(0))).unwrap_or(0);
    mine.get(pick).copied()
}

/// Draws the network of a new universe: a few gates per galaxy, the first
/// bridges, a stream between each pair of neighbouring galaxies, and the
/// guilds. Then Ordal is placed. Does nothing a second time.
pub fn found(world: &mut World, settings: &Settings, moment: GameMs) {
    if world.gates.founded || world.universe.systems.is_empty() {
        return;
    }
    let value = |param| settings.value(param, moment);
    let full = milli(value(Param::GatesFull));
    let mut random = Rng::new(u64::try_from(value(Param::UniverseSeed)).unwrap_or(0));
    let systems: Vec<SystemRef> = world.universe.systems.keys().copied().collect();
    let galaxies: Vec<u32> = world.universe.galaxies.keys().copied().collect();
    let mut gates = Gates {
        founded: true,
        pulsed: GameMs(moment.0 - moment.0 % value(Param::GatesPulseMs).max(1)),
        guilds: guild::founding(settings, moment),
        ..Gates::default()
    };
    for galaxy in &galaxies {
        for _ in 0..value(Param::GatesInnerLinks) {
            let (Some(from), Some(target)) = (
                draw_system(&mut random, *galaxy, &systems),
                draw_system(&mut random, *galaxy, &systems),
            ) else {
                continue;
            };
            if from == target || gates.between(from, target).is_some() {
                continue;
            }
            let id = gates.next_id();
            gates
                .gates
                .insert(id, Gate::new(from, target, Span::Inner, full, moment));
        }
    }
    for (first, second) in galaxies.iter().copied().zip(galaxies.iter().copied().skip(1)) {
        gates.streams.push(Stream {
            first,
            second,
            matter: milli(value(Param::GatesStreamMatter)),
        });
    }
    for (first, second) in galaxies
        .iter()
        .copied()
        .zip(galaxies.iter().copied().skip(1))
        .take(usize::try_from(value(Param::GatesBridges)).unwrap_or(0))
    {
        if let (Some(from), Some(target)) = (
            draw_system(&mut random, first, &systems),
            draw_system(&mut random, second, &systems),
        ) {
            let id = gates.next_id();
            gates
                .gates
                .insert(id, Gate::new(from, target, Span::Bridge, full, moment));
        }
    }
    world.gates = gates;
    crate::ordal::found(world, settings, moment);
}

/// Runs every pulse that ends by `until`: Ordal first (mining, unrest, the
/// siege), then the streams, the building sites, the wear and the upkeep.
pub fn pass(world: &mut World, settings: &Settings, until: GameMs) {
    if !world.gates.founded {
        return;
    }
    loop {
        let pulse = settings.value(Param::GatesPulseMs, world.gates.pulsed).max(1);
        let next = GameMs(world.gates.pulsed.0 + pulse);
        if next > until {
            return;
        }
        world.gates.pulsed = next;
        crate::ordal::pulse(world, settings, next);
        streams(world, settings, next);
        building(world, settings, next);
        wear(world, settings, next);
        upkeep(world, settings, next);
    }
}

fn streams(world: &mut World, settings: &Settings, moment: GameMs) {
    let loss = per_pulse(settings, moment, milli(settings.value(Param::GatesStreamLoss, moment)));
    let trickle = per_pulse(
        settings,
        moment,
        milli(settings.value(Param::GatesStreamTrickle, moment)),
    );
    let mut gained = 0;
    let mut dried = Vec::new();
    for stream in &mut world.gates.streams {
        if stream.carries() {
            let taken = loss.min(stream.matter);
            stream.matter -= taken;
            gained += taken;
            if !stream.carries() {
                dried.push(chronicle::What::StreamDry {
                    first: stream.first,
                    second: stream.second,
                });
            }
        } else {
            gained += trickle;
        }
    }
    if let Some(main) = world.gates.guilds.get_mut(&guild::MAIN) {
        main.matter += gained;
    }
    for what in dried {
        world.gates.tell(settings, Entry { happened: moment, what });
    }
}

fn building(world: &mut World, settings: &Settings, moment: GameMs) {
    let build = settings.value(Param::GatesBuildMs, moment);
    let mut opened = Vec::new();
    for (id, gate) in &mut world.gates.gates {
        match gate.stage {
            Stage::Waiting { quartz } => {
                if let Some(kept) = world.gates.guilds.get_mut(&gate.keeper)
                    && kept.quartz >= quartz
                {
                    kept.quartz -= quartz;
                    gate.stage = Stage::Building {
                        ready: GameMs(moment.0 + build),
                    };
                }
            }
            Stage::Building { ready } if ready <= moment => {
                gate.stage = Stage::Open;
                gate.fed_at = moment;
                opened.push(*id);
            }
            _ => {}
        }
    }
    for gate in opened {
        world.gates.tell(
            settings,
            Entry {
                happened: moment,
                what: chronicle::What::Opened { gate },
            },
        );
    }
}

fn wear(world: &mut World, settings: &Settings, moment: GameMs) {
    let value = |param| settings.value(param, moment);
    let idle = per_pulse(settings, moment, milli(value(Param::GatesIdleWear)));
    let per_point = value(Param::GatesFreightPerPoint).max(1);
    let keep = usize::try_from(value(Param::GatesWeekMs) / value(Param::GatesPulseMs).max(1)).unwrap_or(1);
    let new_week = moment.0 % value(Param::GatesWeekMs).max(1) < value(Param::GatesPulseMs);
    let visible = milli(value(Param::GatesVisibleBelow));
    let risky = milli(value(Param::GatesRiskyBelow));
    let conjunction = drift::current(&world.universe, settings, moment);
    let mut told = Vec::new();
    for (id, gate) in &mut world.gates.gates {
        if !gate.is_open() {
            continue;
        }
        let factor = if matches!(gate.span, Span::Exit { .. }) {
            value(Param::GatesExitWear)
        } else {
            PER_MILLE
        };
        let eased = conjunction.is_some_and(|near| gate.span.needs_quartz() && near.joins(gate.galaxies()));
        let idle_here = if eased {
            share_of(idle, PER_MILLE - value(Param::GatesConjunctionSaving))
        } else {
            idle
        };
        for side in &mut gate.sides {
            let before = side.condition;
            let worn = share_of(idle_here + milli(side.freight) / per_point, factor);
            side.condition = (side.condition - worn).max(0);
            side.recent.push(side.freight);
            if side.recent.len() > keep {
                side.recent.remove(0);
            }
            side.freight = 0;
            if new_week {
                side.helped = 0;
            }
            for (line, what) in [
                (
                    visible,
                    chronicle::What::Visible {
                        gate: *id,
                        side: side.from,
                    },
                ),
                (
                    risky,
                    chronicle::What::Risky {
                        gate: *id,
                        side: side.from,
                    },
                ),
            ] {
                if before >= line && side.condition < line && side.condition > 0 {
                    told.push(what);
                }
            }
        }
        if gate.sides.iter().any(|side| side.condition == 0) {
            gate.stage = Stage::Wreck;
            gate.locked = false;
            told.push(chronicle::What::Collapsed { gate: *id });
        }
    }
    for what in told {
        world.gates.tell(settings, Entry { happened: moment, what });
    }
}

/// What restoring a side takes: the material (milli-units) for the missing
/// milli-points at `points` per unit.
fn material_for(missing: i64, points: i64) -> i64 {
    missing / points.max(1)
}

fn upkeep(world: &mut World, settings: &Settings, moment: GameMs) {
    let value = |param| settings.value(param, moment);
    let full = milli(value(Param::GatesFull));
    let below = milli(value(Param::GatesTopupBelow));
    let gate_ids: Vec<GateId> = world.gates.gates.keys().copied().collect();
    for id in gate_ids {
        let Some(gate) = world.gates.gates.get(&id) else {
            continue;
        };
        if !gate.is_open() {
            continue;
        }
        let missing: i64 = gate
            .sides
            .iter()
            .filter(|side| side.condition < below)
            .map(|side| full - side.condition)
            .sum();
        if missing == 0 {
            continue;
        }
        let quartz = gate.span.needs_quartz();
        let points = milli(value(if quartz {
            Param::GatesQuartzPoints
        } else {
            Param::GatesMatterPoints
        }));
        let (keeper, warden) = (gate.keeper, gate.warden);
        let got_points = if quartz {
            let wanted = material_for(missing.saturating_mul(PER_MILLE), points);
            let gained = feed_quartz(world, settings, moment, keeper, warden, wanted);
            gained.saturating_mul(points) / PER_MILLE
        } else {
            feed_matter(world, settings, moment, keeper, warden, missing, points)
        };
        let Some(gate) = world.gates.gates.get_mut(&id) else {
            continue;
        };
        let mut left = got_points;
        for side in gate.sides.iter_mut().filter(|side| side.condition < below) {
            let restored = left.min(full - side.condition);
            side.condition += restored;
            left -= restored;
        }
        if got_points > 0 {
            gate.fed_at = moment;
            gate.overdue = None;
        } else {
            gate.overdue.get_or_insert(moment);
        }
    }
}

/// Richtquarz for a bridge: from the warden's own stock, else from the
/// keeper's, which buys on the market first. Returns milli-units.
fn feed_quartz(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    keeper: GuildId,
    warden: Option<PlayerId>,
    wanted: i64,
) -> i64 {
    if let Some(player) = warden {
        let stock = world.ordal.stock.entry(player).or_default();
        let taken = wanted.min(*stock);
        *stock -= taken;
        return taken;
    }
    let held = world.gates.guilds.get(&keeper).map_or(0, |kept| kept.quartz);
    crate::ordal::restock(world, settings, moment, keeper, (wanted - held).max(0));
    let Some(kept) = world.gates.guilds.get_mut(&keeper) else {
        return 0;
    };
    let taken = wanted.min(kept.quartz);
    kept.quartz -= taken;
    taken
}

/// Dark matter for a gate inside a galaxy. A guild pays `gates.guild_matter`
/// ‰ of it from its stock; a warden buys it at `gates.matter_price`. Returns
/// the milli-points restored.
fn feed_matter(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    keeper: GuildId,
    warden: Option<PlayerId>,
    missing: i64,
    points: i64,
) -> i64 {
    let needed = material_for(missing.saturating_mul(PER_MILLE), points);
    if let Some(player) = warden {
        let price = settings.value(Param::GatesMatterPrice, moment).max(1);
        let affordable = purse::held(world, player, Good::Adamant).saturating_mul(PER_MILLE) / price;
        let bought = needed.min(affordable);
        purse::spend(world, player, Good::Adamant, bought.saturating_mul(price) / PER_MILLE);
        return bought.saturating_mul(points) / PER_MILLE;
    }
    let cost = share_of(needed, settings.value(Param::GatesGuildMatter, moment));
    let Some(kept) = world.gates.guilds.get_mut(&keeper) else {
        return 0;
    };
    let paid = cost.min(kept.matter);
    kept.matter -= paid;
    if paid == cost {
        missing
    } else {
        missing.saturating_mul(paid) / cost.max(1)
    }
}

/// The mean distance from each galaxy to its nearest neighbour, in map units,
/// between the centres of their systems.
#[must_use]
pub fn mean_neighbour_distance(universe: &Universe) -> i64 {
    let centres: Vec<(i64, i64)> = universe
        .galaxies
        .keys()
        .filter_map(|galaxy| drift::centre(universe, *galaxy))
        .collect();
    let nearest: Vec<i64> = centres
        .iter()
        .enumerate()
        .filter_map(|(index, here)| {
            centres
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index)
                .map(|(_, there)| drift::length(here.0 - there.0, here.1 - there.1))
                .min()
        })
        .collect();
    let count = i64::try_from(nearest.len()).unwrap_or(i64::MAX).max(1);
    nearest.iter().sum::<i64>() / count
}

#[cfg(test)]
pub(crate) mod tests {
    use polis_config::{GameMs, Param, Settings};

    use super::chronicle::What;
    use super::guild::{MAIN, PILOTS};
    use super::orders::{self, Happening, Order};
    use super::*;
    use crate::ordal::Holder;
    use crate::universe::{Good, Price};
    use crate::world::{Command, Refusal, World};

    pub const DAY: i64 = 86_400_000;
    pub const WEEK: i64 = 7 * DAY;
    pub const LEA: PlayerId = PlayerId(1);
    pub const TOM: PlayerId = PlayerId(2);

    pub fn sys(galaxy: u32, system: u32) -> SystemRef {
        SystemRef { galaxy, system }
    }

    /// Lea and Tom without production on their capitals, two gates of the main
    /// guild (1 inside galaxy 1, 2 a bridge to galaxy 2), no streams.
    pub fn fixture() -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Lea", "Tom"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        for player in [LEA, TOM] {
            let capital = world.players[&player].capital.unwrap();
            world.universe.planets.get_mut(&capital).unwrap().facilities.clear();
        }
        world.gates.gates.clear();
        world.gates.streams.clear();
        world.gates.chronicle.clear();
        world.gates.gates.insert(
            GateId(1),
            Gate::new(sys(1, 1), sys(1, 2), Span::Inner, 100_000, GameMs(0)),
        );
        world.gates.gates.insert(
            GateId(2),
            Gate::new(sys(1, 3), sys(2, 1), Span::Bridge, 100_000, GameMs(0)),
        );
        (world, settings)
    }

    pub fn set_adamant(world: &mut World, player: PlayerId, amount: i64) {
        let capital = world.players[&player].capital.unwrap();
        world
            .universe
            .planets
            .get_mut(&capital)
            .unwrap()
            .stock
            .insert(Good::Adamant, amount);
    }

    fn side(world: &World, gate: u32, from: SystemRef) -> &Side {
        world.gates.gates[&GateId(gate)].side(from).unwrap()
    }

    fn condition(world: &World, gate: u32, from: SystemRef) -> i64 {
        side(world, gate, from).condition
    }

    fn set_condition(world: &mut World, gate: u32, value: i64) {
        for side in &mut world.gates.gates.get_mut(&GateId(gate)).unwrap().sides {
            side.condition = value;
        }
    }

    fn play(world: &mut World, settings: &Settings, moment: i64, order: Order) -> Result<Vec<Happening>, Refusal> {
        world
            .apply(settings, GameMs(moment), &Command::Gates(order))
            .map(|events| {
                events
                    .into_iter()
                    // other systems (the houses) may tell of the time passed
                    .filter_map(|event| match event.kind {
                        crate::world::EventKind::Gates(what) => Some(what),
                        _ => None,
                    })
                    .collect()
            })
    }

    fn told(world: &World) -> Vec<What> {
        world.gates.chronicle.iter().map(|entry| entry.what).collect()
    }

    #[test]
    fn a_new_universe_gets_its_network_once() {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(5), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let gates = &world.gates;
        assert!(gates.founded);
        assert_eq!(gates.pulsed, GameMs(0));
        let inner = gates.gates.values().filter(|gate| gate.span == Span::Inner).count();
        assert!((9..=12).contains(&inner), "four per galaxy, a few drawn twice: {inner}");
        let bridges: Vec<&Gate> = gates.gates.values().filter(|gate| gate.span == Span::Bridge).collect();
        assert_eq!(bridges.len(), 1);
        assert_eq!(bridges[0].galaxies(), (1, 2));
        assert!(
            gates
                .gates
                .values()
                .all(|gate| gate.is_open() && gate.weakest() == 100_000)
        );
        assert!(
            gates
                .gates
                .values()
                .all(|gate| gate.galaxies().0 == gate.sides[0].from.galaxy.min(gate.sides[1].from.galaxy))
        );
        assert!(
            gates
                .gates
                .values()
                .filter(|gate| gate.span == Span::Inner)
                .all(|gate| gate.galaxies().0 == gate.galaxies().1)
        );
        let streams: Vec<(u32, u32, i64)> = gates
            .streams
            .iter()
            .map(|stream| (stream.first, stream.second, stream.matter))
            .collect();
        assert_eq!(streams, vec![(1, 2, 60_000), (2, 3, 60_000)]);
        assert_eq!(gates.guilds.len(), 2);
        assert_eq!(world.ordal.place.unwrap().galaxy, 2);
        assert_eq!(world.ordal.place.unwrap().position, 16);
        let before = world.gates.clone();
        world
            .apply(&settings, GameMs(6), &Command::Join { name: "Tom".to_owned() })
            .unwrap();
        assert_eq!(world.gates, before, "drawn once");
        let mut empty = World::default();
        found(&mut empty, &settings, GameMs(0));
        assert!(!empty.gates.founded);
        pass(&mut empty, &settings, GameMs(WEEK));
        assert_eq!(empty.gates.pulsed, GameMs(0));
    }

    #[test]
    fn the_network_starts_on_the_grid_of_pulses() {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(DAY + 5000), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        assert_eq!(world.gates.pulsed, GameMs(DAY));
        let mut none = Settings::defaults();
        none.change(Param::GatesBridges, 0, GameMs(0), false).unwrap();
        none.change(Param::GatesInnerLinks, 0, GameMs(0), false).unwrap();
        let mut bare = World::default();
        bare.apply(&none, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        assert!(bare.gates.gates.is_empty());
    }

    #[test]
    fn every_side_wears_by_idle_time_each_pulse() {
        let (mut world, settings) = fixture();
        world.advance(&settings, GameMs(DAY - 1000));
        assert_eq!(condition(&world, 1, sys(1, 1)), 100_000, "no pulse yet");
        world.advance(&settings, GameMs(WEEK));
        assert_eq!(world.gates.pulsed, GameMs(WEEK));
        for (gate, from) in [(1, sys(1, 1)), (1, sys(1, 2)), (2, sys(1, 3)), (2, sys(2, 1))] {
            assert_eq!(condition(&world, gate, from), 100_000 - 7 * 714, "{gate} {from}");
        }
        assert_eq!(side(&world, 2, sys(1, 3)).recent, vec![0; 7]);
        world.advance(&settings, GameMs(WEEK + DAY));
        assert_eq!(side(&world, 2, sys(1, 3)).recent.len(), 7, "one week kept");
    }

    #[test]
    fn reading_often_or_seldom_gives_the_same_world() {
        let (mut often, settings) = fixture();
        let mut seldom = often.clone();
        for day in 1..=20 {
            often.advance(&settings, GameMs(day * DAY));
        }
        seldom.advance(&settings, GameMs(20 * DAY));
        assert_eq!(often.gates, seldom.gates);
        assert_eq!(often.ordal, seldom.ordal);
    }

    #[test]
    fn freight_wears_the_side_it_is_sent_from_and_the_guild_restores_it() {
        let (mut world, settings) = fixture();
        set_adamant(&mut world, LEA, 20_000);
        let done = play(
            &mut world,
            &settings,
            1000,
            Order::Jump {
                player: LEA,
                gate: GateId(2),
                from: sys(1, 3),
                cargo: 35_000,
            },
        )
        .unwrap();
        let Happening::Jumped { toll, lost, .. } = done[0] else {
            panic!()
        };
        assert_eq!((toll, lost), (700, false));
        assert_eq!(purse::held(&world, LEA, Good::Adamant), 19_300);
        assert_eq!(world.gates.guilds[&MAIN].purse, 1_000_700, "no orderer: the whole toll");
        assert_eq!(side(&world, 2, sys(1, 3)).freight, 35_000);
        world.advance(&settings, GameMs(DAY));
        // 714 idle + 50.000 for 35.000 t; below 80 the guild puts in 2.535 Richtquarz
        assert_eq!(world.gates.guilds[&MAIN].quartz, 10_000 - 2535);
        assert_eq!(condition(&world, 2, sys(1, 3)), 100_000 - 50_714 + 50_700);
        assert_eq!(condition(&world, 2, sys(2, 1)), 100_000 - 714);
        assert_eq!(side(&world, 2, sys(1, 3)).week_freight(), 35_000);
        assert_eq!(side(&world, 2, sys(1, 3)).freight, 0);
        assert_eq!(world.gates.gates[&GateId(2)].fed_at, GameMs(DAY));
        assert_eq!(world.gates.gates[&GateId(2)].overdue, None);
    }

    #[test]
    fn an_exit_wears_twice_and_a_conjunction_eases_a_bridge() {
        let (mut world, settings) = fixture();
        world.gates.gates.insert(
            GateId(3),
            Gate::new(
                sys(2, 1),
                sys(3, 1),
                Span::Exit { bridge: GateId(2) },
                100_000,
                GameMs(0),
            ),
        );
        world.advance(&settings, GameMs(DAY));
        assert_eq!(condition(&world, 3, sys(2, 1)), 100_000 - 1428);
        let near = drift::conjunction(&world.universe, &settings, 1).unwrap();
        let (mut eased, settings) = fixture();
        eased.gates.gates.get_mut(&GateId(2)).unwrap().sides = vec![
            Side::new(sys(near.first, 1), 100_000),
            Side::new(sys(near.second, 1), 100_000),
        ];
        eased.advance(&settings, GameMs(near.begins.0 + DAY));
        let worn = 100_000 - eased.gates.gates[&GateId(2)].weakest();
        let days = near.begins.0 / DAY + 1;
        assert_eq!(worn, (days - 2) * 714 + 2 * 357, "half the idle wear on its days");
        assert_eq!(
            100_000 - condition(&eased, 1, sys(1, 1)),
            days * 714,
            "not for a gate inside a galaxy"
        );
    }

    #[test]
    fn a_side_at_zero_breaks_the_gate() {
        let (mut world, settings) = fixture();
        world.gates.guilds.get_mut(&MAIN).unwrap().quartz = 0;
        world.gates.gates.get_mut(&GateId(2)).unwrap().locked = true;
        world.gates.gates.get_mut(&GateId(2)).unwrap().sides[0].condition = 500;
        world.advance(&settings, GameMs(DAY));
        let gate = &world.gates.gates[&GateId(2)];
        assert_eq!(gate.stage, Stage::Wreck);
        assert!(!gate.locked);
        assert_eq!(gate.sides[0].condition, 0);
        assert!(told(&world).contains(&What::Collapsed { gate: GateId(2) }));
        world.advance(&settings, GameMs(2 * DAY));
        assert_eq!(
            world.gates.gates[&GateId(2)].sides[1].condition,
            100_000 - 714,
            "a wreck wears no more"
        );
    }

    #[test]
    fn the_herold_tells_when_wear_becomes_visible_and_risky() {
        let (mut world, settings) = fixture();
        world.gates.guilds.get_mut(&MAIN).unwrap().quartz = 0;
        world.gates.guilds.get_mut(&MAIN).unwrap().matter = 0;
        set_condition(&mut world, 2, 45_500);
        set_condition(&mut world, 1, 30_200);
        world.advance(&settings, GameMs(DAY));
        let what = told(&world);
        assert!(what.contains(&What::Visible {
            gate: GateId(2),
            side: sys(1, 3)
        }));
        assert!(what.contains(&What::Risky {
            gate: GateId(1),
            side: sys(1, 2)
        }));
        assert_eq!(what.len(), 4);
        world.advance(&settings, GameMs(2 * DAY));
        assert_eq!(told(&world).len(), 4, "told once");
        assert_eq!(world.gates.gates[&GateId(2)].overdue, Some(GameMs(DAY)));
    }

    #[test]
    fn the_guild_keeps_a_gate_of_its_galaxy_with_half_the_dark_matter() {
        let (mut world, settings) = fixture();
        set_condition(&mut world, 1, 70_000);
        world.advance(&settings, GameMs(DAY));
        assert_eq!(condition(&world, 1, sys(1, 1)), 100_000);
        assert_eq!(condition(&world, 1, sys(1, 2)), 100_000);
        // 61.428 milli-points at 20 points a unit are 3.071 milli-units; half of it
        assert_eq!(world.gates.guilds[&MAIN].matter, 40_000 - 1535);
        world.gates.guilds.get_mut(&MAIN).unwrap().matter = 500;
        set_condition(&mut world, 1, 70_000);
        world.advance(&settings, GameMs(2 * DAY));
        assert_eq!(world.gates.guilds[&MAIN].matter, 0);
        assert_eq!(
            condition(&world, 1, sys(1, 1)),
            69_286 + 61_428 * 500 / 1535,
            "what 500 pay, first side first"
        );
        assert_eq!(condition(&world, 1, sys(1, 2)), 69_286);
    }

    #[test]
    fn a_warden_buys_the_dark_matter_with_adamant() {
        let (mut world, settings) = fixture();
        world.gates.gates.get_mut(&GateId(1)).unwrap().warden = Some(LEA);
        world.gates.guilds.get_mut(&MAIN).unwrap().matter = 0;
        set_adamant(&mut world, LEA, 20_000);
        set_condition(&mut world, 1, 70_000);
        world.advance(&settings, GameMs(DAY));
        assert_eq!(condition(&world, 1, sys(1, 1)), 100_000);
        assert_eq!(
            condition(&world, 1, sys(1, 2)),
            100_000 - 8,
            "3.071 milli-units bring 61.420"
        );
        assert_eq!(purse::held(&world, LEA, Good::Adamant), 20_000 - 3071 * 6);
        set_adamant(&mut world, LEA, 6000);
        set_condition(&mut world, 1, 70_000);
        world.advance(&settings, GameMs(2 * DAY));
        assert_eq!(purse::held(&world, LEA, Good::Adamant), 0);
        assert_eq!(condition(&world, 1, sys(1, 1)), 69_286 + 20_000, "one unit for 6.000");
        set_condition(&mut world, 1, 70_000);
        world.advance(&settings, GameMs(3 * DAY));
        assert_eq!(world.gates.gates[&GateId(1)].overdue, Some(GameMs(3 * DAY)));
    }

    #[test]
    fn a_warden_keeps_a_bridge_from_his_own_richtquarz() {
        let (mut world, settings) = fixture();
        world.gates.gates.get_mut(&GateId(2)).unwrap().warden = Some(LEA);
        world.ordal.stock.insert(LEA, 1000);
        set_condition(&mut world, 2, 70_000);
        world.advance(&settings, GameMs(DAY));
        assert_eq!(world.ordal.stock[&LEA], 0);
        assert_eq!(world.gates.guilds[&MAIN].quartz, 10_000, "not the guild's");
        assert_eq!(
            world.gates.gates[&GateId(2)].weakest(),
            69_286 + 20_000 - 20_000,
            "one unit restored the first side, which then wore"
        );
    }

    #[test]
    fn the_guild_buys_richtquarz_under_contract() {
        let (mut world, settings) = fixture();
        world.gates.guilds.get_mut(&MAIN).unwrap().quartz = 0;
        world.ordal.holder = Holder::Realm(TOM);
        world.ordal.contract = Some(20_000);
        world.ordal.stock.insert(TOM, 5000);
        set_adamant(&mut world, TOM, 0);
        set_condition(&mut world, 2, 70_000);
        world.advance(&settings, GameMs(DAY));
        // 61.428 milli-points want 3.071 milli-units
        assert_eq!(condition(&world, 2, sys(1, 3)), 100_000);
        assert_eq!(condition(&world, 2, sys(2, 1)), 100_000 - 8);
        assert_eq!(
            world.ordal.stock[&TOM],
            5000 - 35 - 3071,
            "no Adamant, no mining; 7 ‰ decay"
        );
        assert_eq!(purse::held(&world, TOM, Good::Adamant), 3071 * 20);
        assert_eq!(world.gates.guilds[&MAIN].purse, 1_000_000 - 3071 * 20);
        assert_eq!(world.gates.guilds[&MAIN].quartz, 0);
    }

    #[test]
    fn the_guild_buys_only_what_its_own_quartz_lacks() {
        let (mut world, settings) = fixture();
        world.gates.guilds.get_mut(&MAIN).unwrap().quartz = 1000;
        world.ordal.holder = Holder::Realm(TOM);
        world.ordal.contract = Some(20_000);
        world.ordal.stock.insert(TOM, 5000);
        set_adamant(&mut world, TOM, 0);
        set_condition(&mut world, 2, 70_000);
        world.advance(&settings, GameMs(DAY));
        assert_eq!(world.gates.guilds[&MAIN].quartz, 0);
        assert_eq!(world.ordal.stock[&TOM], 5000 - 35 - 2071);
    }

    #[test]
    fn the_help_of_a_week_resets_only_when_the_week_turns() {
        let (mut world, settings) = fixture();
        for side in &mut world.gates.gates.get_mut(&GateId(1)).unwrap().sides {
            side.helped = 7;
        }
        world.advance(&settings, GameMs(DAY));
        assert_eq!(side(&world, 1, sys(1, 1)).helped, 7, "day 1");
        world.advance(&settings, GameMs(2 * DAY));
        assert_eq!(side(&world, 1, sys(1, 1)).helped, 7, "day 2");
        world.advance(&settings, GameMs(WEEK));
        assert_eq!(side(&world, 1, sys(1, 1)).helped, 0, "a new week");
    }

    #[test]
    fn wear_tells_a_line_only_when_a_side_falls_below_it_and_stands() {
        let (mut world, settings) = fixture();
        world.gates.gates.get_mut(&GateId(1)).unwrap().sides[0].condition = 45_714;
        world.gates.gates.get_mut(&GateId(1)).unwrap().sides[1].condition = 90_000;
        world.advance(&settings, GameMs(DAY));
        assert_eq!(condition(&world, 1, sys(1, 1)), 100_000, "fed after the wear");
        assert_eq!(told(&world), Vec::new(), "exactly on the line is not below");
        let (mut world, settings) = fixture();
        let gate = world.gates.gates.get_mut(&GateId(1)).unwrap();
        gate.sides[0].condition = 50_000;
        gate.sides[0].freight = 1_000_000;
        world.advance(&settings, GameMs(DAY));
        assert!(
            told(&world)
                .iter()
                .all(|what| !matches!(what, What::Visible { .. } | What::Risky { .. })),
            "{:?}",
            told(&world)
        );
    }

    #[test]
    fn upkeep_buys_nothing_for_a_side_exactly_at_the_line() {
        let (mut world, settings) = fixture();
        let matter = world.gates.guilds[&MAIN].matter;
        let gate = world.gates.gates.get_mut(&GateId(1)).unwrap();
        gate.sides[0].condition = 80_714;
        gate.sides[1].condition = 100_000;
        world.advance(&settings, GameMs(DAY));
        assert_eq!(world.gates.guilds[&MAIN].matter, matter);
    }

    #[test]
    fn upkeep_leaves_a_side_exactly_at_the_line() {
        let (mut world, settings) = fixture();
        let gate = world.gates.gates.get_mut(&GateId(1)).unwrap();
        gate.sides[0].condition = 80_714;
        gate.sides[1].condition = 50_714;
        world.advance(&settings, GameMs(DAY));
        assert_eq!(condition(&world, 1, sys(1, 1)), 80_000);
        assert!(condition(&world, 1, sys(1, 2)) > 50_000);
    }

    #[test]
    fn the_guild_buys_from_the_bund_at_the_fair_price() {
        let (mut world, settings) = fixture();
        world.gates.guilds.get_mut(&MAIN).unwrap().quartz = 0;
        world.ordal.holder = Holder::Bund;
        world.ordal.bund = 1000;
        set_condition(&mut world, 2, 70_000);
        world.advance(&settings, GameMs(DAY));
        let fair = crate::ordal::spot_price(&world, &settings, GameMs(DAY));
        assert!(fair > 25_000);
        assert_eq!(world.ordal.bund, 0, "the Bund mined 571 and sold all it had");
        assert_eq!(world.gates.guilds[&MAIN].purse, 1_000_000 - 1571 * fair / 1000);
        assert_eq!(condition(&world, 2, sys(1, 3)), 100_000);
        assert_eq!(condition(&world, 2, sys(2, 1)), 69_286 + 1571 * 20 - 30_714);
    }

    #[test]
    fn others_help_up_to_ten_a_week_and_pay_double_after_two_dry_weeks() {
        let (mut world, settings) = fixture();
        world.gates.guilds.get_mut(&MAIN).unwrap().quartz = 0;
        set_condition(&mut world, 2, 70_000);
        let gate = world.gates.gates[&GateId(2)].clone();
        let mut fed = gate.clone();
        fed.fed_at = GameMs(2 * WEEK);
        assert_eq!(
            orders::help_price(&settings, GameMs(3 * WEEK), &fed, Good::Adamant),
            Some(Price {
                adamant: 50_000,
                psikristall: 0
            }),
            "counted from the last feed"
        );
        assert_eq!(
            orders::help_price(&settings, GameMs(2 * WEEK - 1), &gate, Good::Adamant),
            Some(Price {
                adamant: 50_000,
                psikristall: 0
            })
        );
        assert_eq!(
            orders::help_price(&settings, GameMs(2 * WEEK), &gate, Good::Psikristall),
            Some(Price {
                adamant: 0,
                psikristall: 40_000
            })
        );
        assert_eq!(
            orders::help_price(&settings, GameMs(4 * WEEK), &gate, Good::Adamant),
            Some(Price {
                adamant: 200_000,
                psikristall: 0
            })
        );
        assert_eq!(orders::help_price(&settings, GameMs(0), &gate, Good::Food), None);
        // let the time pass first: vassal houses may pay tribute meanwhile
        world.advance(&settings, GameMs(2 * WEEK));
        crate::houses::settle(&mut world, &settings, GameMs(2 * WEEK));
        set_adamant(&mut world, LEA, 150_000);
        let help = |good| Order::Help {
            player: LEA,
            gate: GateId(2),
            side: sys(1, 3),
            good,
        };
        let done = play(&mut world, &settings, 2 * WEEK, help(Good::Adamant)).unwrap();
        assert_eq!(
            done,
            vec![Happening::Helped {
                player: LEA,
                gate: GateId(2),
                side: sys(1, 3),
                points: 10,
                price: Price {
                    adamant: 100_000,
                    psikristall: 0
                }
            }]
        );
        assert_eq!(condition(&world, 2, sys(1, 3)), 70_000 - 14 * 714 + 10_000);
        assert_eq!(purse::held(&world, LEA, Good::Adamant), 50_000);
        assert!(
            world.gates.is_navigator(&settings, GameMs(2 * WEEK), LEA),
            "helping counts"
        );
        assert_eq!(
            play(&mut world, &settings, 2 * WEEK, help(Good::Adamant)),
            Err(Refusal::Forbidden(
                "Diese Seite braucht diese Woche keine Hilfe mehr".to_owned()
            ))
        );
        world.advance(&settings, GameMs(3 * WEEK));
        assert_eq!(side(&world, 2, sys(1, 3)).helped, 0, "a new week");
        assert!(matches!(
            play(&mut world, &settings, 3 * WEEK, help(Good::Adamant)),
            Err(Refusal::CannotPay(_))
        ));
        assert!(matches!(
            play(&mut world, &settings, 3 * WEEK, help(Good::Food)),
            Err(Refusal::Forbidden(_))
        ));
        let wrong = Order::Help {
            player: LEA,
            gate: GateId(2),
            side: sys(1, 9),
            good: Good::Adamant,
        };
        assert!(matches!(
            play(&mut world, &settings, 3 * WEEK, wrong),
            Err(Refusal::Forbidden(_))
        ));
    }

    #[test]
    fn a_whole_side_needs_no_help() {
        let (mut world, settings) = fixture();
        set_adamant(&mut world, LEA, 100_000);
        set_condition(&mut world, 2, 95_000);
        let help = Order::Help {
            player: LEA,
            gate: GateId(2),
            side: sys(1, 3),
            good: Good::Adamant,
        };
        let done = play(&mut world, &settings, 1000, help.clone()).unwrap();
        assert!(matches!(done[0], Happening::Helped { points: 5, .. }));
        assert_eq!(condition(&world, 2, sys(1, 3)), 100_000);
        assert!(play(&mut world, &settings, 1000, help).is_err());
    }

    #[test]
    fn the_toll_goes_to_the_guild_and_a_quarter_to_who_ordered() {
        let (mut world, settings) = fixture();
        world.gates.gates.get_mut(&GateId(1)).unwrap().orderer = Some(TOM);
        set_adamant(&mut world, LEA, 1000);
        set_adamant(&mut world, TOM, 0);
        let jump = |cargo| Order::Jump {
            player: LEA,
            gate: GateId(1),
            from: sys(1, 2),
            cargo,
        };
        let done = play(&mut world, &settings, 1000, jump(35_000)).unwrap();
        let passage = travel::passage(
            &world.universe,
            &settings,
            GameMs(1000),
            &world.gates.gates[&GateId(1)],
            sys(1, 2),
            35_000,
            false,
        )
        .unwrap();
        assert_eq!(
            done[0],
            Happening::Jumped {
                player: LEA,
                gate: GateId(1),
                from: sys(1, 2),
                cargo: 35_000,
                toll: 700,
                lost: false,
                arrives: GameMs(1000 + passage.with_gate())
            }
        );
        assert_eq!(purse::held(&world, TOM, Good::Adamant), 175);
        assert_eq!(world.gates.guilds[&MAIN].purse, 1_000_525);
        assert_eq!(purse::held(&world, LEA, Good::Adamant), 300);
        assert!(matches!(
            play(&mut world, &settings, 1000, jump(35_000)),
            Err(Refusal::CannotPay(_))
        ));
        world.gates.gates.get_mut(&GateId(1)).unwrap().warden = Some(TOM);
        play(&mut world, &settings, 1000, jump(10_000)).unwrap();
        assert_eq!(
            purse::held(&world, TOM, Good::Adamant),
            175 + 200,
            "the warden earns the toll"
        );
        assert_eq!(world.gates.guilds[&MAIN].purse, 1_000_525);
        assert!(play(&mut world, &settings, 1000, jump(-1)).is_err());
        let wrong = Order::Jump {
            player: LEA,
            gate: GateId(1),
            from: sys(1, 3),
            cargo: 0,
        };
        assert!(play(&mut world, &settings, 1000, wrong).is_err());
        let nowhere = Order::Jump {
            player: LEA,
            gate: GateId(9),
            from: sys(1, 3),
            cargo: 0,
        };
        assert_eq!(
            play(&mut world, &settings, 1000, nowhere),
            Err(Refusal::Forbidden("Dieses Tor gibt es nicht".to_owned()))
        );
        let stranger = Order::Jump {
            player: PlayerId(7),
            gate: GateId(1),
            from: sys(1, 2),
            cargo: 0,
        };
        assert_eq!(play(&mut world, &settings, 1000, stranger), Err(Refusal::UnknownPlayer));
    }

    #[test]
    fn a_risky_gate_may_lose_ships() {
        let (mut world, mut settings) = fixture();
        set_condition(&mut world, 1, 29_999);
        let jump = Order::Jump {
            player: LEA,
            gate: GateId(1),
            from: sys(1, 1),
            cargo: 0,
        };
        settings.change(Param::GatesLossChance, 1000, GameMs(0), true).unwrap();
        assert!(matches!(
            play(&mut world, &settings, 1000, jump.clone()).unwrap()[0],
            Happening::Jumped { lost: true, .. }
        ));
        settings.change(Param::GatesLossChance, 0, GameMs(1000), true).unwrap();
        assert!(matches!(
            play(&mut world, &settings, 1000, jump.clone()).unwrap()[0],
            Happening::Jumped { lost: false, .. }
        ));
        settings
            .change(Param::GatesLossChance, 1000, GameMs(1000), true)
            .unwrap();
        set_condition(&mut world, 1, 30_000);
        assert!(matches!(
            play(&mut world, &settings, 1000, jump).unwrap()[0],
            Happening::Jumped { lost: false, .. }
        ));
    }

    #[test]
    fn the_loss_at_a_risky_gate_is_a_seeded_draw() {
        let draw_of = |world: &World, settings: &Settings| {
            let seed = u64::try_from(settings.value(Param::UniverseSeed, GameMs(0))).unwrap() ^ world.seq;
            i64::try_from(crate::rng::Rng::new(seed).below(1000)).unwrap()
        };
        let jump = Order::Jump {
            player: LEA,
            gate: GateId(1),
            from: sys(1, 1),
            cargo: 0,
        };
        let lost = |done: Vec<Happening>| matches!(done[0], Happening::Jumped { lost: true, .. });
        let (mut world, mut settings) = fixture();
        set_condition(&mut world, 1, 20_000);
        let draw = draw_of(&world, &settings);
        settings.change(Param::GatesLossChance, draw, GameMs(0), false).unwrap();
        assert!(
            !lost(play(&mut world, &settings, 0, jump.clone()).unwrap()),
            "equal holds"
        );
        let (mut world, mut settings) = fixture();
        set_condition(&mut world, 1, 20_000);
        settings
            .change(Param::GatesLossChance, draw + 1, GameMs(0), false)
            .unwrap();
        assert!(
            lost(play(&mut world, &settings, 0, jump.clone()).unwrap()),
            "below fails"
        );
        for seq in 1..40_u64 {
            let (mut world, settings) = fixture();
            set_condition(&mut world, 1, 20_000);
            world.seq = seq;
            let expected = draw_of(&world, &settings) < settings.value(Param::GatesLossChance, GameMs(0));
            assert_eq!(
                lost(play(&mut world, &settings, 0, jump.clone()).unwrap()),
                expected,
                "seq {seq}"
            );
        }
    }

    #[test]
    fn a_strike_shuts_the_gates_of_the_main_guild_only() {
        let (mut world, settings) = fixture();
        let jump = Order::Jump {
            player: LEA,
            gate: GateId(1),
            from: sys(1, 1),
            cargo: 0,
        };
        world.gates.strike = Some(Strike {
            ends: GameMs(2000),
            voted: 3,
            members: 4,
        });
        assert_eq!(
            play(&mut world, &settings, 1000, jump.clone()),
            Err(Refusal::Forbidden("Die Raumfahrergilde streikt".to_owned()))
        );
        world.gates.gates.get_mut(&GateId(1)).unwrap().keeper = guild::PILOTS;
        assert!(
            play(&mut world, &settings, 1000, jump.clone()).is_ok(),
            "other guilds go on"
        );
        world.gates.gates.get_mut(&GateId(1)).unwrap().keeper = guild::MAIN;
        assert!(
            play(&mut world, &settings, 2000, jump.clone()).is_ok(),
            "the gates open at the end of the strike, before the pulse clears it"
        );
        world.gates.strike = None;
        assert!(play(&mut world, &settings, 1000, jump).is_ok());
    }

    #[test]
    fn a_locked_gate_lets_its_guild_and_hackers_through() {
        let (mut world, settings) = fixture();
        let jump = |player| Order::Jump {
            player,
            gate: GateId(1),
            from: sys(1, 1),
            cargo: 0,
        };
        let lock = |player, locked| Order::Lock {
            player,
            gate: GateId(1),
            locked,
        };
        assert_eq!(
            play(&mut world, &settings, 1000, lock(LEA, true)),
            Err(Refusal::Forbidden("Nur die Gilde des Tors sperrt es".to_owned()))
        );
        let hack = |player| Order::Hack {
            player,
            gate: GateId(1),
        };
        assert!(play(&mut world, &settings, 1000, hack(TOM)).is_err(), "nothing to hack");
        play(
            &mut world,
            &settings,
            1000,
            Order::TakeOver {
                player: LEA,
                gate: GateId(1),
            },
        )
        .unwrap();
        assert_eq!(
            play(&mut world, &settings, 1000, lock(LEA, true)).unwrap(),
            vec![Happening::Locked {
                player: LEA,
                gate: GateId(1),
                locked: true
            }]
        );
        assert!(play(&mut world, &settings, 1000, jump(LEA)).is_ok(), "the guild passes");
        assert_eq!(
            play(&mut world, &settings, 1000, jump(TOM)),
            Err(Refusal::Forbidden("Die Gilde hat dieses Tor gesperrt".to_owned()))
        );
        assert_eq!(
            play(&mut world, &settings, 1000, hack(TOM)).unwrap(),
            vec![Happening::Hacked {
                player: TOM,
                gate: GateId(1),
                standing: 10,
                clash: false
            }]
        );
        assert_eq!(world.gates.standing(&settings, GameMs(1000), MAIN, TOM), 40);
        assert!(told(&world).contains(&What::Hacked {
            gate: GateId(1),
            player: TOM
        }));
        assert!(play(&mut world, &settings, 1000, hack(TOM)).is_err(), "once");
        assert!(
            play(&mut world, &settings, 1000, hack(LEA)).is_err(),
            "the guild needs no hack"
        );
        let slow = play(&mut world, &settings, 1000, jump(TOM)).unwrap();
        let fast = play(&mut world, &settings, 1000, jump(LEA)).unwrap();
        let arrival = |done: &[Happening]| match done[0] {
            Happening::Jumped { arrives, .. } => arrives.0,
            _ => panic!(),
        };
        assert!(arrival(&slow) > arrival(&fast), "a hacked passage is slower");
        play(&mut world, &settings, 1000, lock(LEA, false)).unwrap();
        assert!(world.gates.gates[&GateId(1)].hackers.is_empty());
        assert!(!world.gates.gates[&GateId(1)].locked);
    }

    #[test]
    fn a_guild_fleet_at_the_gate_means_a_fight() {
        let (mut world, settings) = fixture();
        world.gates.guilds.get_mut(&MAIN).unwrap().members.insert(LEA);
        let gate = world.gates.gates.get_mut(&GateId(1)).unwrap();
        gate.locked = true;
        gate.guarded = true;
        let done = play(
            &mut world,
            &settings,
            1000,
            Order::Hack {
                player: TOM,
                gate: GateId(1),
            },
        )
        .unwrap();
        assert_eq!(
            done,
            vec![Happening::Hacked {
                player: TOM,
                gate: GateId(1),
                standing: 10,
                clash: true
            }]
        );
        assert!(world.gates.gates[&GateId(1)].hackers.is_empty());
        assert!(told(&world).contains(&What::Clash {
            gate: GateId(1),
            player: TOM
        }));
    }

    #[test]
    fn taking_over_the_upkeep_makes_a_navigator_for_a_while() {
        let (mut world, settings) = fixture();
        let take = |player| Order::TakeOver {
            player,
            gate: GateId(1),
        };
        assert!(!world.gates.is_navigator(&settings, GameMs(0), LEA));
        world.gates.shift_standing(&settings, GameMs(0), MAIN, TOM, -11);
        assert_eq!(
            play(&mut world, &settings, 1000, take(TOM)),
            Err(Refusal::Forbidden("Dein Ansehen bei der Gilde reicht nicht".to_owned()))
        );
        world.gates.shift_standing(&settings, GameMs(0), MAIN, TOM, 1);
        assert!(play(&mut world, &settings, 1000, take(TOM)).is_ok(), "40 is enough");
        world.gates.gates.get_mut(&GateId(1)).unwrap().warden = None;
        assert_eq!(
            play(&mut world, &settings, 1000, take(LEA)).unwrap(),
            vec![Happening::TookOver {
                player: LEA,
                gate: GateId(1)
            }]
        );
        assert_eq!(world.gates.gates[&GateId(1)].warden, Some(LEA));
        assert!(world.gates.guilds[&MAIN].members.contains(&LEA));
        assert!(play(&mut world, &settings, 1000, take(LEA)).is_err());
        assert_eq!(
            world.gates.careers[&LEA],
            Career {
                deeds: 1,
                last: GameMs(1000)
            }
        );
        assert!(world.gates.is_navigator(&settings, GameMs(1000 + 4 * WEEK), LEA));
        assert!(!world.gates.is_navigator(&settings, GameMs(1001 + 4 * WEEK), LEA));
        world.gates.deed(LEA, GameMs(5000));
        assert_eq!(world.gates.careers[&LEA].deeds, 2);
    }

    #[test]
    fn standing_stays_between_zero_and_full() {
        let (mut world, settings) = fixture();
        world.gates.shift_standing(&settings, GameMs(0), MAIN, LEA, 70);
        assert_eq!(world.gates.standing(&settings, GameMs(0), MAIN, LEA), 100);
        world.gates.shift_standing(&settings, GameMs(0), MAIN, LEA, -170);
        assert_eq!(world.gates.standing(&settings, GameMs(0), MAIN, LEA), 0);
        world.gates.shift_standing(&settings, GameMs(0), GuildId(9), LEA, -10);
        assert_eq!(world.gates.standing(&settings, GameMs(0), GuildId(9), LEA), 50);
        assert_eq!(world.gates.standing(&settings, GameMs(0), PILOTS, TOM), 50);
    }

    #[test]
    fn a_new_gate_in_a_galaxy_costs_adamant_and_anchors() {
        let (mut world, settings) = fixture();
        set_adamant(&mut world, LEA, 200_000);
        let order = |from, target| Order::Commission {
            player: LEA,
            from,
            target,
        };
        let done = play(&mut world, &settings, 1000, order(sys(1, 5), sys(1, 6))).unwrap();
        assert_eq!(
            done,
            vec![Happening::Commissioned {
                player: LEA,
                gate: GateId(3),
                price: 120_000,
                quartz: 0
            }]
        );
        assert_eq!(purse::held(&world, LEA, Good::Adamant), 80_000);
        assert_eq!(world.gates.guilds[&MAIN].matter, 20_000);
        assert_eq!(world.gates.guilds[&MAIN].purse, 1_120_000);
        let gate = &world.gates.gates[&GateId(3)];
        assert_eq!(
            gate.stage,
            Stage::Building {
                ready: GameMs(1000 + 2 * DAY)
            }
        );
        assert_eq!(gate.orderer, Some(LEA));
        world.advance(&settings, GameMs(2 * DAY));
        assert!(
            !world.gates.gates[&GateId(3)].is_open(),
            "ready a second after the pulse"
        );
        world.advance(&settings, GameMs(3 * DAY));
        assert!(world.gates.gates[&GateId(3)].is_open());
        assert_eq!(world.gates.gates[&GateId(3)].fed_at, GameMs(3 * DAY));
        assert!(told(&world).contains(&What::Opened { gate: GateId(3) }));
        assert_eq!(
            play(&mut world, &settings, 3 * DAY, order(sys(1, 6), sys(1, 5))),
            Err(Refusal::Forbidden(
                "Zwischen diesen Systemen steht schon ein Tor".to_owned()
            ))
        );
        let apart = Err(Refusal::Forbidden(
            "Diese Systeme lassen sich nicht verbinden".to_owned(),
        ));
        assert_eq!(play(&mut world, &settings, 3 * DAY, order(sys(1, 5), sys(1, 5))), apart);
        assert_eq!(
            play(&mut world, &settings, 3 * DAY, order(sys(1, 5), sys(1, 999))),
            apart
        );
        assert_eq!(
            play(&mut world, &settings, 3 * DAY, order(sys(1, 999), sys(1, 5))),
            apart
        );
        assert!(matches!(
            play(&mut world, &settings, 3 * DAY, order(sys(1, 7), sys(1, 8))),
            Err(Refusal::CannotPay(_))
        ));
        set_adamant(&mut world, LEA, 200_000);
        world.gates.guilds.get_mut(&MAIN).unwrap().matter = 19_999;
        assert_eq!(
            play(&mut world, &settings, 3 * DAY, order(sys(1, 7), sys(1, 8))),
            Err(Refusal::Forbidden(
                "Der Gilde fehlt Dunkle Materie für die Anker".to_owned()
            ))
        );
        world.gates.shift_standing(&settings, GameMs(0), MAIN, LEA, -11);
        assert_eq!(
            play(&mut world, &settings, 3 * DAY, order(sys(1, 7), sys(1, 8))),
            Err(Refusal::Forbidden("Dein Ansehen bei der Gilde reicht nicht".to_owned()))
        );
        world.gates.shift_standing(&settings, GameMs(0), MAIN, LEA, 1);
        world.gates.guilds.get_mut(&MAIN).unwrap().matter = 20_000;
        assert!(
            play(&mut world, &settings, 3 * DAY, order(sys(1, 7), sys(1, 8))).is_ok(),
            "40 is enough"
        );
    }

    #[test]
    fn a_bridge_needs_a_known_galaxy_and_richtquarz() {
        let (mut world, settings) = fixture();
        set_adamant(&mut world, LEA, 2_000_000);
        let order = Order::Commission {
            player: LEA,
            from: sys(2, 5),
            target: sys(3, 5),
        };
        world.universe.knowledge.insert(LEA, [sys(1, 1)].into_iter().collect());
        assert_eq!(
            play(&mut world, &settings, 1000, order.clone()),
            Err(Refusal::Forbidden("Diese Galaxie kennst du noch nicht".to_owned()))
        );
        world.universe.knowledge.insert(LEA, [sys(3, 9)].into_iter().collect());
        world.gates.guilds.get_mut(&MAIN).unwrap().quartz = 4000;
        let done = play(&mut world, &settings, 1000, order.clone()).unwrap();
        assert_eq!(
            done,
            vec![Happening::Commissioned {
                player: LEA,
                gate: GateId(3),
                price: 400_000 + 10 * 25_000,
                quartz: 10_000
            }]
        );
        assert_eq!(world.gates.gates[&GateId(3)].stage, Stage::Waiting { quartz: 10_000 });
        assert_eq!(world.gates.gates[&GateId(3)].span, Span::Bridge);
        world.advance(&settings, GameMs(DAY));
        assert_eq!(world.gates.gates[&GateId(3)].stage, Stage::Waiting { quartz: 10_000 });
        world.gates.guilds.get_mut(&MAIN).unwrap().quartz = 12_000;
        world.advance(&settings, GameMs(2 * DAY));
        assert_eq!(
            world.gates.gates[&GateId(3)].stage,
            Stage::Building { ready: GameMs(4 * DAY) }
        );
        assert_eq!(world.gates.guilds[&MAIN].quartz, 2000);
        let mut ready = world.clone();
        ready.gates.gates.remove(&GateId(3));
        ready.gates.guilds.get_mut(&MAIN).unwrap().quartz = 12_000;
        play(&mut ready, &settings, 2 * DAY, order.clone()).unwrap();
        assert_eq!(ready.gates.guilds[&MAIN].quartz, 2000, "the guild had it at hand");
        assert!(matches!(
            ready.gates.gates.values().last().unwrap().stage,
            Stage::Building { .. }
        ));
        let second = Order::Commission {
            player: LEA,
            from: sys(2, 6),
            target: sys(3, 6),
        };
        assert_eq!(
            play(&mut world, &settings, 2 * DAY, second),
            Err(Refusal::Forbidden(
                "Die Gilde hält schon eine Brücke zwischen diesen Galaxien".to_owned()
            ))
        );
    }

    #[test]
    fn a_conjunction_halves_the_richtquarz_of_a_bridge() {
        let (world, settings) = fixture();
        let near = drift::conjunction(&world.universe, &settings, 1).unwrap();
        let (from, target) = (sys(near.first, 5), sys(near.second, 5));
        assert_eq!(orders::quote(&world, &settings, GameMs(0), from, target).1, 10_000);
        let during = orders::quote(&world, &settings, near.begins, from, target);
        assert_eq!(during.1, 5000);
        assert_eq!(
            orders::quote(&world, &settings, GameMs(0), sys(1, 1), sys(1, 2)),
            (120_000, 0, 20_000)
        );
    }

    #[test]
    fn an_exit_leaves_a_bridge_for_a_near_third_galaxy_at_half_the_cost() {
        let (mut world, settings) = fixture();
        set_adamant(&mut world, LEA, 2_000_000);
        let exit = |target| Order::Exit {
            player: LEA,
            bridge: GateId(2),
            target,
        };
        let limit = orders::exit_limit(&world, &settings, GameMs(0));
        assert!((3900..=4100).contains(&limit), "a fifth of about 20.000: {limit}");
        assert_eq!(
            play(&mut world, &settings, 1000, exit(sys(3, 5))),
            Err(Refusal::Forbidden(
                "Diese Galaxie liegt zu weit von der Brücke".to_owned()
            ))
        );
        assert_eq!(
            play(&mut world, &settings, 1000, exit(sys(2, 5))),
            Err(Refusal::Forbidden(
                "Die Abfahrt führt in eine dritte Galaxie".to_owned()
            ))
        );
        assert!(matches!(
            play(
                &mut world,
                &settings,
                1000,
                Order::Exit {
                    player: LEA,
                    bridge: GateId(1),
                    target: sys(3, 5)
                }
            ),
            Err(Refusal::Forbidden(_))
        ));
        let start = world.universe.systems[&sys(1, 3)];
        let end = world.universe.systems[&sys(2, 1)];
        let star = world.universe.systems.get_mut(&sys(3, 5)).unwrap();
        star.east = start.east + (end.east - start.east) * 3 / 4;
        star.south = start.south + (end.south - start.south) * 3 / 4 + 1000;
        let done = play(&mut world, &settings, 1000, exit(sys(3, 5))).unwrap();
        assert_eq!(
            done,
            vec![Happening::Commissioned {
                player: LEA,
                gate: GateId(3),
                price: 325_000,
                quartz: 5000
            }]
        );
        let gate = &world.gates.gates[&GateId(3)];
        assert_eq!(gate.span, Span::Exit { bridge: GateId(2) });
        assert!(gate.touches(sys(3, 5)));
        assert!(gate.touches(sys(2, 1)), "from the nearer end of the bridge");
        let (mut edge, settings) = fixture();
        set_adamant(&mut edge, LEA, 2_000_000);
        let start = edge.universe.systems[&sys(1, 3)];
        let end = edge.universe.systems[&sys(2, 1)];
        assert!(end.east > start.east);
        // moving the system moves the centre of its galaxy and so the limit
        let mut limit = 0;
        for _ in 0..8 {
            limit = orders::exit_limit(&edge, &settings, GameMs(0));
            let star = edge.universe.systems.get_mut(&sys(3, 5)).unwrap();
            star.east = start.east - limit;
            star.south = start.south;
        }
        assert_eq!(limit, orders::exit_limit(&edge, &settings, GameMs(0)));
        assert_eq!(
            drift::from_line(&edge.universe, sys(3, 5), sys(1, 3), sys(2, 1)),
            Some(limit)
        );
        let result = play(&mut edge, &settings, 1000, exit(sys(3, 5)));
        assert!(result.is_ok(), "right at the limit: {result:?}");
        assert!(gate.span.needs_quartz());
        assert!(!Span::Inner.needs_quartz());
    }

    #[test]
    fn a_wreck_is_built_again_on_order() {
        let (mut world, settings) = fixture();
        set_adamant(&mut world, LEA, 2_000_000);
        let rebuild = Order::Rebuild {
            player: LEA,
            gate: GateId(2),
        };
        assert_eq!(
            play(&mut world, &settings, 1000, rebuild.clone()),
            Err(Refusal::Forbidden("Nur ein Wrack wird neu gebaut".to_owned()))
        );
        world.gates.gates.get_mut(&GateId(2)).unwrap().stage = Stage::Wreck;
        let done = play(&mut world, &settings, 1000, rebuild).unwrap();
        assert!(matches!(
            done[0],
            Happening::Commissioned {
                gate: GateId(3),
                quartz: 10_000,
                ..
            }
        ));
        assert!(!world.gates.gates.contains_key(&GateId(2)));
        assert!(matches!(world.gates.gates[&GateId(3)].stage, Stage::Building { .. }));
        assert_eq!(world.gates.gates[&GateId(3)].span, Span::Bridge);
        assert!(
            play(
                &mut world,
                &settings,
                1000,
                Order::Rebuild {
                    player: LEA,
                    gate: GateId(3)
                }
            )
            .is_err()
        );
    }

    #[test]
    fn a_gate_in_building_carries_nothing() {
        let (mut world, settings) = fixture();
        world.gates.gates.get_mut(&GateId(1)).unwrap().stage = Stage::Building { ready: GameMs(WEEK) };
        let jump = Order::Jump {
            player: LEA,
            gate: GateId(1),
            from: sys(1, 1),
            cargo: 0,
        };
        assert_eq!(
            play(&mut world, &settings, 1000, jump),
            Err(Refusal::Forbidden("Dieses Tor ist nicht in Betrieb".to_owned()))
        );
    }

    #[test]
    fn the_streams_feed_the_guild_until_they_run_dry() {
        let (mut world, settings) = fixture();
        world.gates.streams.push(Stream {
            first: 1,
            second: 2,
            matter: 1000,
        });
        world.gates.guilds.get_mut(&MAIN).unwrap().matter = 0;
        world.advance(&settings, GameMs(DAY));
        assert_eq!(world.gates.streams[0].matter, 1000 - 428);
        assert_eq!(world.gates.guilds[&MAIN].matter, 428);
        world.advance(&settings, GameMs(3 * DAY));
        assert_eq!(world.gates.streams[0].matter, 0);
        assert!(!world.gates.streams[0].carries());
        assert_eq!(world.gates.guilds[&MAIN].matter, 1000);
        assert_eq!(told(&world), vec![What::StreamDry { first: 1, second: 2 }]);
        world.advance(&settings, GameMs(4 * DAY));
        assert_eq!(world.gates.guilds[&MAIN].matter, 1000 + 142, "the trickle");
    }

    #[test]
    fn the_chronicle_keeps_its_length() {
        let (mut world, mut settings) = fixture();
        settings.change(Param::GatesChronicleRows, 2, GameMs(0), true).unwrap();
        for gate in 1..=3 {
            world.gates.tell(
                &settings,
                Entry {
                    happened: GameMs(0),
                    what: What::Opened { gate: GateId(gate) },
                },
            );
        }
        assert_eq!(
            told(&world),
            vec![What::Opened { gate: GateId(2) }, What::Opened { gate: GateId(3) }]
        );
        settings.change(Param::GatesChronicleRows, 5, GameMs(1), true).unwrap();
        for gate in 4..=6 {
            world.gates.tell(
                &settings,
                Entry {
                    happened: GameMs(1),
                    what: What::Opened { gate: GateId(gate) },
                },
            );
        }
        settings.change(Param::GatesChronicleRows, 1, GameMs(2), true).unwrap();
        world.gates.tell(
            &settings,
            Entry {
                happened: GameMs(2),
                what: What::Opened { gate: GateId(7) },
            },
        );
        assert_eq!(told(&world), vec![What::Opened { gate: GateId(7) }]);
    }

    #[test]
    fn the_founding_draws_no_loop_and_no_twin_gate() {
        let mut settings = Settings::defaults();
        settings
            .change(Param::UniverseSystemsPerGalaxy, 3, GameMs(0), false)
            .unwrap();
        settings.change(Param::GatesInnerLinks, 30, GameMs(0), false).unwrap();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let inner: Vec<&Gate> = world
            .gates
            .gates
            .values()
            .filter(|gate| gate.span == Span::Inner)
            .collect();
        assert!(inner.len() >= 3, "{}", inner.len());
        let mut pairs = Vec::new();
        for gate in inner {
            let (first, second) = (gate.sides[0].from, gate.sides[1].from);
            assert_ne!(first, second, "a loop");
            let pair = (first.min(second), first.max(second));
            assert!(!pairs.contains(&pair), "a twin {pair:?}");
            pairs.push(pair);
        }
    }

    #[test]
    fn a_gate_knows_its_ends() {
        let (world, _) = fixture();
        let gate = &world.gates.gates[&GateId(2)];
        assert_eq!(gate.other_end(sys(1, 3)), Some(sys(2, 1)));
        assert_eq!(gate.other_end(sys(2, 1)), Some(sys(1, 3)));
        assert_eq!(gate.other_end(sys(1, 1)), None);
        assert_eq!(
            world.gates.touching(sys(1, 3)).map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![GateId(2)]
        );
        assert_eq!(world.gates.between(sys(2, 1), sys(1, 3)), Some(GateId(2)));
        assert_eq!(world.gates.between(sys(2, 1), sys(1, 1)), None);
        assert_eq!(world.gates.next_id(), GateId(3));
        assert_eq!(Gates::default().next_id(), GateId(1));
        assert_eq!(world.gates.main_guild().unwrap().name, "Raumfahrergilde");
        assert_eq!(gate.galaxies(), (1, 2));
    }

    #[test]
    fn shares_and_pulses_are_whole_numbers() {
        let settings = Settings::defaults();
        assert_eq!(per_pulse(&settings, GameMs(0), 7000), 1000);
        assert_eq!(milli(3), 3000);
        assert_eq!(share_of(2000, 250), 500);
        assert_eq!(super::material_for(61_428_000, 20_000), 3071);
        assert_eq!(super::material_for(5, 0), 5);
    }

    #[test]
    fn the_galaxies_lie_about_twenty_thousand_apart() {
        let (world, _) = fixture();
        let mean = mean_neighbour_distance(&world.universe);
        assert!((19_500..=20_500).contains(&mean), "{mean}");
        assert_eq!(mean_neighbour_distance(&Universe::default()), 0);
        let mut moved = world.universe.clone();
        for (system, star) in &mut moved.systems {
            if system.galaxy == 2 {
                star.south += 10_000;
            }
        }
        let farther = mean_neighbour_distance(&moved);
        assert!(farther > mean + 2_000, "{mean} → {farther}");
    }

    #[test]
    fn the_galaxies_drift_apart_week_by_week() {
        let (world, settings) = fixture();
        let universe = &world.universe;
        let inner = drift::distance(universe, &settings, GameMs(WEEK), sys(1, 1), sys(1, 2)).unwrap();
        assert_eq!(
            inner,
            drift::distance(universe, &settings, GameMs(0), sys(1, 1), sys(1, 2)).unwrap()
        );
        let start = drift::distance(universe, &settings, GameMs(0), sys(1, 1), sys(2, 1)).unwrap();
        let later = drift::distance(universe, &settings, GameMs(WEEK), sys(1, 1), sys(2, 1)).unwrap();
        assert_eq!(later, start + start * 210 / 1000);
        let (here, there) = (universe.systems[&sys(1, 1)], universe.systems[&sys(2, 1)]);
        assert_eq!(start, drift::length(here.east - there.east, here.south - there.south));
        assert_eq!(
            drift::distance(universe, &settings, GameMs(0), sys(1, 1), sys(9, 1)),
            None
        );
        assert_eq!(drift::length(3, 4), 5);
        assert_eq!(drift::length(-3, -4), 5);
    }

    #[test]
    fn the_distance_to_a_line_takes_the_nearest_point() {
        let mut universe = Universe::default();
        let mut put = |system, east: i64, south: i64| {
            universe.systems.insert(
                system,
                crate::universe::StarSystem {
                    east: east + 700,
                    south: south + 1100,
                },
            );
        };
        put(sys(1, 1), 0, 0);
        put(sys(1, 2), 1000, 0);
        put(sys(1, 3), 500, 300);
        put(sys(1, 4), -400, 300);
        put(sys(1, 5), 1300, -400);
        put(sys(1, 6), 0, 0);
        put(sys(2, 1), 600, 800);
        put(sys(2, 2), 460, 280);
        put(sys(2, 3), 900, 1100);
        put(sys(2, 4), -300, -400);
        let slanted = |system| drift::from_line(&universe, system, sys(1, 1), sys(2, 1));
        assert_eq!(slanted(sys(2, 2)), Some(200), "beside the slanted line");
        assert_eq!(slanted(sys(2, 3)), Some(424), "beyond its end");
        assert_eq!(slanted(sys(2, 4)), Some(500), "before its start");
        assert_eq!(
            drift::distance(&universe, &Settings::defaults(), GameMs(0), sys(1, 1), sys(2, 1)),
            Some(1000)
        );
        let line = |system| drift::from_line(&universe, system, sys(1, 1), sys(1, 2));
        assert_eq!(line(sys(1, 3)), Some(300));
        assert_eq!(line(sys(1, 4)), Some(500));
        assert_eq!(line(sys(1, 5)), Some(500));
        assert_eq!(line(sys(1, 9)), None);
        assert_eq!(drift::from_line(&universe, sys(1, 3), sys(1, 1), sys(1, 6)), Some(583));
        assert_eq!(drift::centre(&universe, 1), Some((1100, 1133)));
        assert_eq!(drift::centre(&universe, 3), None);
    }

    #[test]
    fn conjunctions_come_on_a_schedule_and_are_known_a_week_ahead() {
        let (world, settings) = fixture();
        let universe = &world.universe;
        let first = drift::conjunction(universe, &settings, 1).unwrap();
        assert_eq!(first.begins, GameMs(10 * DAY));
        assert_eq!(first.ends, GameMs(13 * DAY));
        assert!(first.first < first.second);
        assert!(first.second <= 3);
        assert_eq!(
            drift::conjunction(universe, &settings, 1),
            Some(first),
            "the same every time"
        );
        assert!(first.joins((first.first, first.second)));
        assert!(!first.joins((first.second, first.first)));
        assert_eq!(drift::current(universe, &settings, GameMs(10 * DAY - 1)), None);
        assert_eq!(drift::current(universe, &settings, GameMs(10 * DAY)), Some(first));
        assert_eq!(drift::current(universe, &settings, GameMs(13 * DAY - 1)), Some(first));
        assert_eq!(drift::current(universe, &settings, GameMs(13 * DAY)), None);
        assert_eq!(
            drift::current(universe, &settings, GameMs(DAY)),
            None,
            "none in the first period"
        );
        assert_eq!(drift::known(universe, &settings, GameMs(3 * DAY - 1)), None);
        assert_eq!(drift::known(universe, &settings, GameMs(3 * DAY)), Some(first));
        assert_eq!(drift::known(universe, &settings, GameMs(11 * DAY)), Some(first));
        let second = drift::conjunction(universe, &settings, 2).unwrap();
        assert_eq!(
            drift::known(universe, &settings, GameMs(13 * DAY)),
            Some(second),
            "the next is known"
        );
        assert_eq!(drift::known(universe, &settings, GameMs(20 * DAY)), Some(second));
        assert!(!first.is_on(GameMs(9 * DAY)));
        let mut lonely = Universe::default();
        lonely.galaxies.insert(1, universe.galaxies[&1].clone());
        assert_eq!(drift::conjunction(&lonely, &settings, 1), None);
        let pairs: std::collections::BTreeSet<(u32, u32)> = (1..40)
            .filter_map(|index| drift::conjunction(universe, &settings, index))
            .map(|near| (near.first, near.second))
            .collect();
        assert_eq!(pairs.len(), 3, "every pair comes in turn: {pairs:?}");
    }

    #[test]
    fn a_jump_is_fast_but_charging_and_the_system_take_time() {
        let (mut world, settings) = fixture();
        let gate = world.gates.gates[&GateId(1)].clone();
        let distance = drift::distance(&world.universe, &settings, GameMs(0), sys(1, 1), sys(1, 2)).unwrap();
        let passage = travel::passage(&world.universe, &settings, GameMs(0), &gate, sys(1, 1), 600, false).unwrap();
        assert_eq!(
            passage,
            travel::Passage {
                cruise: distance * 2000,
                system: 2 * 3_600_000,
                charge: 600_000,
                jump: distance * 2000 / 9,
                cooldown: 300_000
            }
        );
        assert_eq!(passage.with_gate(), 7_200_000 + 600_000 + distance * 2000 / 9 + 300_000);
        assert_eq!(travel::cruise(&settings, GameMs(0), 1500), 3_000_000);
        let hacked = travel::passage(&world.universe, &settings, GameMs(0), &gate, sys(1, 1), 600, true).unwrap();
        assert_eq!((hacked.charge, hacked.jump), (1_200_000, passage.jump * 2));
        set_condition(&mut world, 1, 59_999);
        let slow_gate = world.gates.gates[&GateId(1)].clone();
        let slow = travel::passage(&world.universe, &settings, GameMs(0), &slow_gate, sys(1, 1), 600, false).unwrap();
        assert_eq!(slow.charge, 1_200_000);
        set_condition(&mut world, 1, 60_000);
        let fine = world.gates.gates[&GateId(1)].clone();
        assert_eq!(
            travel::passage(&world.universe, &settings, GameMs(0), &fine, sys(1, 1), 600, false)
                .unwrap()
                .charge,
            600_000
        );
        assert_eq!(
            travel::passage(&world.universe, &settings, GameMs(0), &gate, sys(1, 7), 600, false),
            None
        );
    }
}
