//! What players do with gates: jump, help with the upkeep, take it over,
//! order a new gate or a corridor's exit, rebuild a wreck, lock and hack.

use polis_config::{GameMs, Param, Settings};

use super::chronicle::{Entry, What};
use super::guild::{self, GuildId};
use super::{Gate, GateId, Span, Stage, drift, milli, purse, share_of, travel};
use crate::rng::Rng;
use crate::universe::{Good, PER_MILLE, Price, SystemRef};
use crate::world::{PlayerId, Refusal, World};

/// A command of the gates.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case", tag = "order")]
pub enum Order {
    /// Send `cargo` tonnes from `from` through `gate`.
    Jump {
        /// Who.
        player: PlayerId,
        /// Through which gate.
        gate: GateId,
        /// From which end.
        from: SystemRef,
        /// Tonnes.
        cargo: i64,
    },
    /// Help to keep one side with Adamant or Psikristall.
    Help {
        /// Who.
        player: PlayerId,
        /// The gate.
        gate: GateId,
        /// The side.
        side: SystemRef,
        /// Adamant or Psikristall.
        good: Good,
    },
    /// Take over the upkeep of a gate; the player becomes a navigator.
    TakeOver {
        /// Who.
        player: PlayerId,
        /// The gate.
        gate: GateId,
    },
    /// Order a new gate from the guild.
    Commission {
        /// Who orders.
        player: PlayerId,
        /// One end.
        from: SystemRef,
        /// The other end.
        target: SystemRef,
    },
    /// Order the exit of a corridor from a bridge to a third galaxy.
    Exit {
        /// Who orders.
        player: PlayerId,
        /// The bridge.
        bridge: GateId,
        /// The system in the third galaxy.
        target: SystemRef,
    },
    /// Have a wreck built again.
    Rebuild {
        /// Who orders.
        player: PlayerId,
        /// The wreck.
        gate: GateId,
    },
    /// Lock or open a gate of the own guild.
    Lock {
        /// Who.
        player: PlayerId,
        /// The gate.
        gate: GateId,
        /// Locked afterwards.
        locked: bool,
    },
    /// Hack the lock of a foreign guild's gate.
    Hack {
        /// Who.
        player: PlayerId,
        /// The gate.
        gate: GateId,
    },
}

/// What a command of the gates did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case", tag = "happening")]
pub enum Happening {
    /// A jump.
    Jumped {
        /// Who.
        player: PlayerId,
        /// The gate.
        gate: GateId,
        /// From where.
        from: SystemRef,
        /// Tonnes.
        cargo: i64,
        /// The toll in Adamant.
        toll: i64,
        /// Whether ships were lost on a risky gate.
        lost: bool,
        /// When the flight arrives.
        arrives: GameMs,
    },
    /// Help with the upkeep.
    Helped {
        /// Who.
        player: PlayerId,
        /// The gate.
        gate: GateId,
        /// The side.
        side: SystemRef,
        /// The points restored.
        points: i64,
        /// What it cost.
        price: Price,
    },
    /// The upkeep was taken over.
    TookOver {
        /// Who.
        player: PlayerId,
        /// The gate.
        gate: GateId,
    },
    /// A gate (or exit, or rebuilding) was ordered.
    Commissioned {
        /// Who.
        player: PlayerId,
        /// The gate.
        gate: GateId,
        /// The Adamant paid.
        price: i64,
        /// The Richtquarz it needs (milli-units).
        quartz: i64,
    },
    /// A gate was locked or opened.
    Locked {
        /// Who.
        player: PlayerId,
        /// The gate.
        gate: GateId,
        /// Locked afterwards.
        locked: bool,
    },
    /// A lock was hacked, or the hack met a guild fleet.
    Hacked {
        /// Who.
        player: PlayerId,
        /// The gate.
        gate: GateId,
        /// The standing lost with the guild.
        standing: i64,
        /// Whether a fleet of the guild guarded it: a fight, no passage.
        clash: bool,
    },
}

/// Why a command of the gates is refused.
fn refused(text: &'static str) -> Refusal {
    Refusal::Forbidden(text.to_owned())
}

fn gate(world: &World, id: GateId) -> Result<&Gate, Refusal> {
    world
        .gates
        .gates
        .get(&id)
        .ok_or_else(|| refused("Dieses Tor gibt es nicht"))
}

fn open_gate(world: &World, id: GateId) -> Result<&Gate, Refusal> {
    let found = gate(world, id)?;
    if found.is_open() {
        Ok(found)
    } else {
        Err(refused("Dieses Tor ist nicht in Betrieb"))
    }
}

fn member(world: &World, keeper: GuildId, player: PlayerId) -> bool {
    world
        .gates
        .guilds
        .get(&keeper)
        .is_some_and(|kept| kept.members.contains(&player))
}

/// Applies `order` at `moment`.
///
/// # Errors
///
/// Refuses what the rules of the gates do not allow.
pub fn apply(world: &mut World, settings: &Settings, moment: GameMs, order: &Order) -> Result<Vec<Happening>, Refusal> {
    let player = match order {
        Order::Jump { player, .. }
        | Order::Help { player, .. }
        | Order::TakeOver { player, .. }
        | Order::Commission { player, .. }
        | Order::Exit { player, .. }
        | Order::Rebuild { player, .. }
        | Order::Lock { player, .. }
        | Order::Hack { player, .. } => *player,
    };
    if !world.players.contains_key(&player) {
        return Err(Refusal::UnknownPlayer);
    }
    match order {
        Order::Jump { gate, from, cargo, .. } => jump(world, settings, moment, player, *gate, *from, *cargo),
        Order::Help { gate, side, good, .. } => help(world, settings, moment, player, *gate, *side, *good),
        Order::TakeOver { gate, .. } => take_over(world, settings, moment, player, *gate),
        Order::Commission { from, target, .. } => commission(world, settings, moment, player, *from, *target),
        Order::Exit { bridge, target, .. } => exit(world, settings, moment, player, *bridge, *target),
        Order::Rebuild { gate, .. } => rebuild(world, settings, moment, player, *gate),
        Order::Lock { gate, locked, .. } => lock(world, player, *gate, *locked),
        Order::Hack { gate, .. } => hack(world, settings, moment, player, *gate),
    }
}

fn jump(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    id: GateId,
    from: SystemRef,
    cargo: i64,
) -> Result<Vec<Happening>, Refusal> {
    let found = open_gate(world, id)?;
    if cargo < 0 {
        return Err(refused("Fracht kann nicht negativ sein"));
    }
    let hacked = found.hackers.contains(&player);
    if found.locked && !member(world, found.keeper, player) && !hacked {
        return Err(refused("Die Gilde hat dieses Tor gesperrt"));
    }
    if world.gates.strike.is_some() && found.keeper == super::guild::MAIN {
        return Err(refused("Die Raumfahrergilde streikt"));
    }
    let side = found
        .side(from)
        .ok_or_else(|| refused("Dieses Tor beginnt nicht dort"))?;
    let risky = side.condition < milli(settings.value(Param::GatesRiskyBelow, moment));
    let passage = travel::passage(&world.universe, settings, moment, found, from, cargo, hacked)
        .ok_or_else(|| refused("Dieses Tor beginnt nicht dort"))?;
    let (keeper, orderer, warden) = (found.keeper, found.orderer, found.warden);
    let toll = share_of(cargo, settings.value(Param::GatesToll, moment));
    if !purse::spend(world, player, Good::Adamant, toll) {
        return Err(Refusal::CannotPay(Price {
            adamant: toll,
            psikristall: 0,
        }));
    }
    let share = orderer.map_or(0, |_| share_of(toll, settings.value(Param::GatesOrdererShare, moment)));
    if let Some(ordered) = orderer {
        purse::credit(world, ordered, Good::Adamant, share);
    }
    if let Some(kept) = warden {
        purse::credit(world, kept, Good::Adamant, toll - share);
    } else if let Some(kept) = world.gates.guilds.get_mut(&keeper) {
        kept.purse += toll - share;
    }
    let lost = risky && {
        let seed = u64::try_from(settings.value(Param::UniverseSeed, moment)).unwrap_or(0) ^ world.seq;
        let draw = Rng::new(seed).below(u64::try_from(PER_MILLE).unwrap_or(0));
        i64::try_from(draw).unwrap_or(i64::MAX) < settings.value(Param::GatesLossChance, moment)
    };
    if let Some(side) = world
        .gates
        .gates
        .get_mut(&id)
        .and_then(|kept| kept.sides.iter_mut().find(|side| side.from == from))
    {
        side.freight += cargo;
    }
    Ok(vec![Happening::Jumped {
        player,
        gate: id,
        from,
        cargo,
        toll,
        lost,
        arrives: GameMs(moment.0 + passage.with_gate()),
    }])
}

/// The price of one help for `player`: doubled for every
/// `gates.help_doubling_weeks` weeks the gate went without Richtquarz or dark
/// matter; the Adamant scales with the economy (#167).
#[must_use]
pub fn help_price(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    gate: &Gate,
    good: Good,
) -> Option<Price> {
    let base = match good {
        Good::Adamant => crate::pricing::price(world, settings, moment, player, Param::GatesHelpAdamant),
        Good::Psikristall => settings.value(Param::GatesHelpPsikristall, moment),
        _ => return None,
    };
    let period = settings
        .value(Param::GatesWeekMs, moment)
        .saturating_mul(settings.value(Param::GatesHelpDoublingWeeks, moment))
        .max(1);
    let doublings = u32::try_from(((moment.0 - gate.fed_at.0) / period).max(0)).unwrap_or(u32::MAX);
    let factor = 1_i64
        .checked_shl(doublings)
        .filter(|factor| factor.is_positive())
        .unwrap_or(i64::MAX);
    let amount = base.saturating_mul(factor);
    Some(if good == Good::Adamant {
        Price {
            adamant: amount,
            psikristall: 0,
        }
    } else {
        Price {
            adamant: 0,
            psikristall: amount,
        }
    })
}

fn help(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    id: GateId,
    side: SystemRef,
    good: Good,
) -> Result<Vec<Happening>, Refusal> {
    let found = open_gate(world, id)?;
    let price = help_price(world, settings, moment, player, found, good)
        .ok_or_else(|| refused("Helfen geht mit Adamant oder Psikristall"))?;
    let kept = found.side(side).ok_or_else(|| refused("Diese Seite gibt es nicht"))?;
    let limit = settings.value(Param::GatesHelpPoints, moment);
    let full = milli(settings.value(Param::GatesFull, moment));
    let points = (limit - kept.helped).min((full - kept.condition) / PER_MILLE);
    if points <= 0 {
        return Err(refused("Diese Seite braucht diese Woche keine Hilfe mehr"));
    }
    let paid = purse::held(world, player, Good::Adamant) >= price.adamant
        && purse::held(world, player, Good::Psikristall) >= price.psikristall;
    if !paid {
        return Err(Refusal::CannotPay(price));
    }
    purse::spend(world, player, Good::Adamant, price.adamant);
    purse::spend(world, player, Good::Psikristall, price.psikristall);
    if let Some(helped) = world
        .gates
        .gates
        .get_mut(&id)
        .and_then(|kept| kept.sides.iter_mut().find(|each| each.from == side))
    {
        helped.condition += milli(points);
        helped.helped += points;
    }
    world.gates.deed(player, moment);
    Ok(vec![Happening::Helped {
        player,
        gate: id,
        side,
        points,
        price,
    }])
}

fn take_over(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    id: GateId,
) -> Result<Vec<Happening>, Refusal> {
    let found = open_gate(world, id)?;
    if found.warden == Some(player) {
        return Err(refused("Du wartest dieses Tor schon"));
    }
    let keeper = found.keeper;
    if world.gates.standing(settings, moment, keeper, player) < settings.value(Param::GatesStandingNeeded, moment) {
        return Err(refused("Dein Ansehen bei der Gilde reicht nicht"));
    }
    if let Some(kept) = world.gates.gates.get_mut(&id) {
        kept.warden = Some(player);
    }
    if let Some(kept) = world.gates.guilds.get_mut(&keeper) {
        kept.members.insert(player);
    }
    world.gates.deed(player, moment);
    Ok(vec![Happening::TookOver { player, gate: id }])
}

/// What a new gate between `from` and `target` costs `player` at `moment`:
/// Adamant, the Richtquarz it needs (milli-units) and the dark matter of its
/// anchors (milli-units). The base Adamant scales with the economy (#167);
/// the Richtquarz has its own price.
#[must_use]
pub fn quote(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    (from, target): (SystemRef, SystemRef),
) -> (i64, i64, i64) {
    let value = |param| settings.value(param, moment);
    let base = |param| crate::pricing::price(world, settings, moment, player, param);
    if from.galaxy == target.galaxy {
        return (base(Param::GatesInnerPrice), 0, milli(value(Param::GatesAnchorMatter)));
    }
    let mut quartz = milli(value(Param::GatesBridgeQuartz));
    let pair = (from.galaxy.min(target.galaxy), from.galaxy.max(target.galaxy));
    if drift::current(&world.universe, settings, moment).is_some_and(|near| near.joins(pair)) {
        quartz = share_of(quartz, PER_MILLE - value(Param::GatesConjunctionSaving));
    }
    let spot = crate::ordal::spot_price(world, settings, moment);
    let price = base(Param::GatesBridgePrice).saturating_add(quartz.saturating_mul(spot) / PER_MILLE);
    (price, quartz, 0)
}

fn order_gate(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    gate: Gate,
    (price, quartz, matter): (i64, i64, i64),
) -> Result<Vec<Happening>, Refusal> {
    if world.gates.standing(settings, moment, guild::MAIN, player) < settings.value(Param::GatesStandingNeeded, moment)
    {
        return Err(refused("Dein Ansehen bei der Gilde reicht nicht"));
    }
    if world.gates.main_guild().map_or(0, |main| main.matter) < matter {
        return Err(refused("Der Gilde fehlt Dunkle Materie für die Anker"));
    }
    if !purse::spend(world, player, Good::Adamant, price) {
        return Err(Refusal::CannotPay(Price {
            adamant: price,
            psikristall: 0,
        }));
    }
    if let Some(main) = world.gates.guilds.get_mut(&guild::MAIN) {
        main.matter -= matter;
        main.purse += price;
    }
    let id = world.gates.next_id();
    let mut built = gate;
    built.orderer = Some(player);
    built.stage = Stage::Waiting { quartz };
    if let Some(main) = world.gates.guilds.get_mut(&guild::MAIN)
        && main.quartz >= quartz
    {
        main.quartz -= quartz;
        built.stage = Stage::Building {
            ready: GameMs(moment.0 + settings.value(Param::GatesBuildMs, moment)),
        };
    }
    world.gates.gates.insert(id, built);
    Ok(vec![Happening::Commissioned {
        player,
        gate: id,
        price,
        quartz,
    }])
}

fn commission(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    from: SystemRef,
    target: SystemRef,
) -> Result<Vec<Happening>, Refusal> {
    if from == target || !world.universe.systems.contains_key(&from) || !world.universe.systems.contains_key(&target) {
        return Err(refused("Diese Systeme lassen sich nicht verbinden"));
    }
    if world.gates.between(from, target).is_some() {
        return Err(refused("Zwischen diesen Systemen steht schon ein Tor"));
    }
    let span = if from.galaxy == target.galaxy {
        Span::Inner
    } else {
        let knows = world
            .universe
            .knowledge
            .get(&player)
            .is_some_and(|known| known.iter().any(|system| system.galaxy == target.galaxy));
        if !knows {
            return Err(refused("Diese Galaxie kennst du noch nicht"));
        }
        let pair = (from.galaxy.min(target.galaxy), from.galaxy.max(target.galaxy));
        let taken = world.gates.gates.values().any(|kept| {
            kept.span == Span::Bridge
                && kept.stage != Stage::Wreck
                && kept.keeper == guild::MAIN
                && kept.galaxies() == pair
        });
        if taken {
            return Err(refused("Die Gilde hält schon eine Brücke zwischen diesen Galaxien"));
        }
        Span::Bridge
    };
    let full = milli(settings.value(Param::GatesFull, moment));
    let quote = quote(world, settings, moment, player, (from, target));
    order_gate(
        world,
        settings,
        moment,
        player,
        Gate::new(from, target, span, full, moment),
        quote,
    )
}

/// The limit of a corridor's exit: the mean distance between neighbouring
/// galaxies divided by `gates.exit_divisor`.
#[must_use]
pub fn exit_limit(world: &World, settings: &Settings, moment: GameMs) -> i64 {
    super::mean_neighbour_distance(&world.universe) / settings.value(Param::GatesExitDivisor, moment).max(1)
}

fn exit(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    bridge: GateId,
    target: SystemRef,
) -> Result<Vec<Happening>, Refusal> {
    let found = open_gate(world, bridge)?;
    if found.span != Span::Bridge {
        return Err(refused("Eine Abfahrt geht nur von einer Brücke ab"));
    }
    let ends: Vec<SystemRef> = found.sides.iter().map(|side| side.from).collect();
    let (Some(start), Some(end)) = (ends.first().copied(), ends.last().copied()) else {
        return Err(refused("Dieses Tor gibt es nicht"));
    };
    if ends.iter().any(|system| system.galaxy == target.galaxy) {
        return Err(refused("Die Abfahrt führt in eine dritte Galaxie"));
    }
    let distance =
        drift::from_line(&world.universe, target, start, end).ok_or_else(|| refused("Dieses System gibt es nicht"))?;
    if distance > exit_limit(world, settings, moment) {
        return Err(refused("Diese Galaxie liegt zu weit von der Brücke"));
    }
    let near =
        |system: SystemRef| drift::distance(&world.universe, settings, moment, system, target).unwrap_or(i64::MAX);
    let from = if near(start) <= near(end) { start } else { end };
    let (price, quartz, matter) = quote(world, settings, moment, player, (from, target));
    let cost = settings.value(Param::GatesExitCost, moment);
    let full = milli(settings.value(Param::GatesFull, moment));
    let gate = Gate::new(from, target, Span::Exit { bridge }, full, moment);
    order_gate(
        world,
        settings,
        moment,
        player,
        gate,
        (share_of(price, cost), share_of(quartz, cost), matter),
    )
}

fn rebuild(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    id: GateId,
) -> Result<Vec<Happening>, Refusal> {
    let found = gate(world, id)?;
    if found.stage != Stage::Wreck {
        return Err(refused("Nur ein Wrack wird neu gebaut"));
    }
    let ends: Vec<SystemRef> = found.sides.iter().map(|side| side.from).collect();
    let (Some(start), Some(end)) = (ends.first().copied(), ends.last().copied()) else {
        return Err(refused("Dieses Tor gibt es nicht"));
    };
    let span = found.span;
    let (price, quartz, matter) = quote(world, settings, moment, player, (start, end));
    let full = milli(settings.value(Param::GatesFull, moment));
    let happened = order_gate(
        world,
        settings,
        moment,
        player,
        Gate::new(start, end, span, full, moment),
        (price, quartz, matter),
    )?;
    world.gates.gates.remove(&id);
    Ok(happened)
}

fn lock(world: &mut World, player: PlayerId, id: GateId, locked: bool) -> Result<Vec<Happening>, Refusal> {
    let found = open_gate(world, id)?;
    if !member(world, found.keeper, player) {
        return Err(refused("Nur die Gilde des Tors sperrt es"));
    }
    if let Some(kept) = world.gates.gates.get_mut(&id) {
        kept.locked = locked;
        if !locked {
            kept.hackers.clear();
        }
    }
    Ok(vec![Happening::Locked {
        player,
        gate: id,
        locked,
    }])
}

fn hack(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    id: GateId,
) -> Result<Vec<Happening>, Refusal> {
    let found = open_gate(world, id)?;
    if !found.locked {
        return Err(refused("Dieses Tor ist nicht gesperrt"));
    }
    let keeper = found.keeper;
    if member(world, keeper, player) || found.hackers.contains(&player) {
        return Err(refused("Du kommst schon hindurch"));
    }
    let clash = found.guarded;
    let standing = settings.value(Param::GatesHackStanding, moment);
    world.gates.shift_standing(settings, moment, keeper, player, -standing);
    if !clash && let Some(kept) = world.gates.gates.get_mut(&id) {
        kept.hackers.insert(player);
    }
    let what = if clash {
        What::Clash { gate: id, player }
    } else {
        What::Hacked { gate: id, player }
    };
    world.gates.tell(settings, Entry { happened: moment, what });
    Ok(vec![Happening::Hacked {
        player,
        gate: id,
        standing,
        clash,
    }])
}
