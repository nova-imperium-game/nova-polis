//! Routes, one-off flights, pirates and the automatic supply.

use polis_config::{GameMs, Param};

use super::{Errand, Flight, Leg, PERCENT, Route, Target, Terms, Trip, load, scaled, share, travel_ms, unload};
use crate::universe::{Good, PER_MILLE, Place, SystemRef};
use crate::world::{PlayerId, Refusal, World};

/// The system a target lies in.
#[must_use]
pub fn target_system(world: &World, target: &Target) -> Option<SystemRef> {
    match target {
        Target::World(place) => world.universe.planets.contains_key(place).then(|| place.system_ref()),
        Target::Consumer(key) => world.trade.consumers.get(key).map(|consumer| consumer.at),
    }
}

/// The owner of a target.
#[must_use]
pub fn target_owner(world: &World, target: &Target) -> Option<PlayerId> {
    match target {
        Target::World(place) => world.universe.planets.get(place).and_then(|planet| planet.owner),
        Target::Consumer(key) => world.trade.consumers.get(key).map(|consumer| consumer.owner),
    }
}

/// The name of a target.
#[must_use]
pub fn target_name(world: &World, target: &Target) -> String {
    match target {
        Target::World(place) => world
            .universe
            .planets
            .get(place)
            .map_or_else(|| place.to_string(), |planet| planet.name.clone()),
        Target::Consumer(key) => world
            .trade
            .consumers
            .get(key)
            .map_or_else(|| key.clone(), |consumer| consumer.name.clone()),
    }
}

/// Whether the straight way from `start` to `end` passes the circle around
/// `centre` with `radius` (whole numbers, no floating point).
#[must_use]
pub fn crosses(start: (i64, i64), end: (i64, i64), centre: (i64, i64), radius: i64) -> bool {
    let across = i128::from(end.0 - start.0);
    let down = i128::from(end.1 - start.1);
    let to_east = i128::from(centre.0 - start.0);
    let to_south = i128::from(centre.1 - start.1);
    let reach = i128::from(radius) * i128::from(radius);
    let length = across * across + down * down;
    let dot = to_east * across + to_south * down;
    let near = to_east * to_east + to_south * to_south;
    if length == 0 || dot <= 0 {
        return near <= reach;
    }
    if dot >= length {
        let (rest_east, rest_south) = (i128::from(centre.0 - end.0), i128::from(centre.1 - end.1));
        return rest_east * rest_east + rest_south * rest_south <= reach;
    }
    near * length - dot * dot <= reach * length
}

/// The share of the cargo the pirates take on the way from `start` to `end`
/// (‰) and the area that takes it; nothing on a detour, less with an escort.
#[must_use]
pub fn risk(
    world: &World,
    terms: &Terms<'_>,
    start: SystemRef,
    end: SystemRef,
    detour: bool,
    escorted: bool,
) -> (i64, Option<u32>) {
    if detour {
        return (0, None);
    }
    let (Some(from), Some(to)) = (super::star(world, start), super::star(world, end)) else {
        return (0, None);
    };
    let worst = world
        .trade
        .areas
        .iter()
        .filter(|(_, area)| area.centre.galaxy == start.galaxy)
        .filter_map(|(id, area)| {
            let centre = super::star(world, area.centre)?;
            crosses(from, to, centre, area.radius).then_some((area.pressure, *id))
        })
        .max_by_key(|(pressure, id)| (*pressure, std::cmp::Reverse(*id)));
    let Some((pressure, id)) = worst else {
        return (0, None);
    };
    let cut = if escorted {
        scaled(pressure, terms.value(Param::TradeEscortCutPermille))
    } else {
        0
    };
    (pressure - cut, Some(id))
}

/// The risk of a route as it flies now.
#[must_use]
pub fn route_risk(world: &World, terms: &Terms<'_>, route: &Route) -> (i64, Option<u32>) {
    let Some(end) = target_system(world, &route.target) else {
        return (0, None);
    };
    risk(world, terms, route.from.system_ref(), end, route.detour, route.escorted)
}

/// One way of a route in ms, with the detour.
#[must_use]
pub fn leg_ms(world: &World, terms: &Terms<'_>, from: Place, target: &Target, detour: bool) -> Option<i64> {
    let end = target_system(world, target)?;
    let straight = travel_ms(world, terms, from.system_ref(), end)?;
    Some(if detour {
        scaled(straight, terms.value(Param::TradeDetourPermille))
    } else {
        straight
    })
}

/// The price a market pays for one unit of `good` (‰ Adamant), after its
/// memory.
#[must_use]
pub fn market_price(world: &World, terms: &Terms<'_>, place: Place, good: Good) -> i64 {
    let sated = world.trade.saturation(terms, place, good);
    scaled(terms.worth(good), PER_MILLE - sated)
}

/// What a sale of `amount` brings in a foreign market: revenue, toll, fee.
#[must_use]
pub fn sale(world: &World, terms: &Terms<'_>, place: Place, good: Good, amount: i64) -> (i64, i64, i64) {
    let revenue = amount.saturating_mul(market_price(world, terms, place, good)) / PER_MILLE;
    let toll = revenue.saturating_mul(world.trade.toll(terms, place)) / PERCENT;
    let fee = scaled(revenue, terms.value(Param::TradeRouteFeePermille));
    (revenue, toll, fee)
}

/// Opens a route of `player`.
///
/// # Errors
///
/// Refuses a world that is not the player's, an unknown target, a target in
/// another galaxy, too few free freighters and an empty load.
pub fn open(
    world: &mut World,
    terms: &Terms<'_>,
    player: PlayerId,
    from: Place,
    target: Target,
    good: Good,
    cargo: i64,
) -> Result<u32, Refusal> {
    super::seated(world, player)?;
    own(world, player, from)?;
    let end = target_system(world, &target).ok_or(Refusal::UnknownWorld)?;
    if target == Target::World(from) {
        return Err(Refusal::SameWorld);
    }
    if end.galaxy != from.galaxy {
        return Err(Refusal::OtherGalaxy);
    }
    if cargo <= 0 {
        return Err(Refusal::NothingToCarry);
    }
    let freighters = terms.freighters_for(cargo);
    let free = world.trade.free_freighters(player);
    if free < freighters {
        return Err(Refusal::FewFreighters {
            needed: freighters,
            free,
        });
    }
    let way = leg_ms(world, terms, from, &target, false).ok_or(Refusal::UnknownWorld)?;
    let loaded = load(world, from, good, cargo);
    let name = format!("Route nach {}", target_name(world, &target));
    let id = world.trade.next_id();
    world.trade.routes.insert(
        id,
        Route {
            owner: player,
            name,
            from,
            target,
            good,
            load: cargo,
            freighters,
            escorted: false,
            detour: false,
            insured: false,
            leg: Leg::Outbound {
                arrives: GameMs(terms.moment().0 + way),
                cargo: loaded,
            },
            last: None,
        },
    );
    Ok(id)
}

/// Checks that the world on `place` belongs to `player`.
///
/// # Errors
///
/// Refuses an unknown world and one of someone else.
pub fn own(world: &World, player: PlayerId, place: Place) -> Result<(), Refusal> {
    let planet = world.universe.planets.get(&place).ok_or(Refusal::UnknownWorld)?;
    if planet.owner == Some(player) {
        Ok(())
    } else {
        Err(Refusal::NotYours)
    }
}

/// The next step of the route `id`: arrive at the target or come home.
pub fn step(world: &mut World, terms: &Terms<'_>, id: u32) {
    let Some(route) = world.trade.routes.get(&id).cloned() else {
        return;
    };
    let way = leg_ms(world, terms, route.from, &route.target, route.detour)
        .unwrap_or_else(|| terms.value(Param::TradeTravelMinMs))
        .max(1);
    let leg = match route.leg {
        Leg::Outbound { arrives, cargo } => {
            let trip = arrive(world, terms, &route, arrives, cargo);
            let proceeds = trip.earned + trip.payout;
            if let Some(stored) = world.trade.routes.get_mut(&id) {
                stored.last = Some(trip);
            }
            Leg::Inbound {
                returns: GameMs(arrives.0 + way),
                proceeds,
            }
        }
        Leg::Inbound { returns, proceeds } => {
            unload(world, terms, route.from, Good::Adamant, proceeds);
            let cargo = load(world, route.from, route.good, route.load);
            if route.insured {
                let premium = premium(world, terms, &route, cargo);
                load(world, route.from, Good::Adamant, premium);
            }
            Leg::Outbound {
                arrives: GameMs(returns.0 + way),
                cargo,
            }
        }
    };
    if let Some(stored) = world.trade.routes.get_mut(&id) {
        stored.leg = leg;
    }
}

/// The premium of the insurance for a trip with `cargo`.
#[must_use]
pub fn premium(world: &World, terms: &Terms<'_>, route: &Route, cargo: i64) -> i64 {
    let (danger, _) = route_risk(world, terms, route);
    let expected = scaled(terms.worth_of(route.good, cargo), danger);
    scaled(expected, terms.value(Param::TradeInsurancePremiumPermille))
}

fn arrive(world: &mut World, terms: &Terms<'_>, route: &Route, arrived: GameMs, cargo: i64) -> Trip {
    let (danger, area) = route_risk(world, terms, route);
    let lost = scaled(cargo, danger);
    let delivered = cargo - lost;
    if lost > 0
        && let Some(patron) = area
            .and_then(|id| world.trade.areas.get(&id))
            .and_then(|found| found.patron)
        && let Some(capital) = world.players.get(&patron).and_then(|seat| seat.capital)
    {
        let booty = scaled(lost, terms.value(Param::TradePatronSharePermille));
        unload(world, terms, capital, route.good, booty);
    }
    let payout = if route.insured {
        scaled(
            terms.worth_of(route.good, lost),
            terms.value(Param::TradeInsurancePayoutPermille),
        )
    } else {
        0
    };
    let mut trip = Trip {
        arrived,
        cargo,
        delivered,
        lost,
        payout,
        area: (lost > 0).then_some(area).flatten(),
        ..Trip::default()
    };
    match &route.target {
        Target::World(place) if target_owner(world, &route.target) == Some(route.owner) => {
            unload(world, terms, *place, route.good, delivered);
        }
        Target::World(place) => {
            let (revenue, toll, fee) = sale(world, terms, *place, route.good, delivered);
            unload(world, terms, *place, Good::Adamant, toll);
            world.trade.sate(terms, *place, route.good, delivered);
            trip.toll = toll;
            trip.earned = revenue - toll - fee;
        }
        Target::Consumer(key) => {
            let moment = terms.moment();
            let settings = terms.settings();
            if let Some(consumer) = world.trade.consumers.get_mut(key) {
                let (left, _) = super::consumer_store(consumer, settings, moment);
                consumer.store = left + delivered;
                consumer.counted = moment;
            }
        }
    }
    trip
}

/// Sends `amount` of `good` from one own world to another.
///
/// # Errors
///
/// Refuses worlds that are not the player's, the same world, nothing to
/// carry and too few freighters.
pub fn ship(
    world: &mut World,
    terms: &Terms<'_>,
    player: PlayerId,
    errand: Errand,
    (from, to): (Place, Place),
    good: Good,
    amount: i64,
) -> Result<u32, Refusal> {
    super::seated(world, player)?;
    own(world, player, from)?;
    own(world, player, to)?;
    if from == to {
        return Err(Refusal::SameWorld);
    }
    if from.galaxy != to.galaxy {
        return Err(Refusal::OtherGalaxy);
    }
    let carried = amount.min(
        world
            .universe
            .planets
            .get(&from)
            .map_or(0, |planet| planet.stock_of(good)),
    );
    if carried <= 0 {
        return Err(Refusal::NothingToCarry);
    }
    let freighters = terms.freighters_for(carried);
    let free = world.trade.free_freighters(player);
    if free < freighters {
        return Err(Refusal::FewFreighters {
            needed: freighters,
            free,
        });
    }
    let way = travel_ms(world, terms, from.system_ref(), to.system_ref()).ok_or(Refusal::UnknownWorld)?;
    load(world, from, good, carried);
    let id = world.trade.next_id();
    world.trade.flights.insert(
        id,
        Flight {
            owner: player,
            errand,
            from,
            to,
            good,
            amount: carried,
            freighters,
            departed: terms.moment(),
            arrives: GameMs(terms.moment().0 + way),
            recalled: false,
        },
    );
    Ok(id)
}

/// Calls a flight back: it turns and flies home as long as it has flown.
///
/// # Errors
///
/// Refuses an unknown flight, one of someone else, one of the Börse and one
/// already called back.
pub fn recall(world: &mut World, terms: &Terms<'_>, player: PlayerId, id: u32) -> Result<GameMs, Refusal> {
    let flight = world.trade.flights.get_mut(&id).ok_or(Refusal::UnknownConvoy)?;
    if flight.owner != player {
        return Err(Refusal::NotYourConvoy);
    }
    if flight.recalled || flight.errand == Errand::Exchange {
        return Err(Refusal::CannotRecall);
    }
    let flown = (terms.moment().0 - flight.departed.0).max(0);
    flight.recalled = true;
    flight.to = flight.from;
    flight.arrives = GameMs(terms.moment().0 + flown);
    Ok(flight.arrives)
}

/// The automatic supply: every own world under the minimum stock of a good
/// gets a flight from the own world with the largest surplus.
pub fn supply(world: &mut World, terms: &Terms<'_>) {
    let realms: Vec<(PlayerId, Vec<(Good, i64)>)> = world
        .trade
        .realms
        .iter()
        .map(|(player, ledger)| {
            let wanted = ledger
                .minimum
                .iter()
                .filter(|(_, amount)| **amount > 0)
                .map(|(good, amount)| (*good, *amount))
                .collect();
            (*player, wanted)
        })
        .collect();
    let capacity = terms.value(Param::TradeFreighterCapacity);
    for (player, wanted) in realms {
        for (good, minimum) in wanted {
            let worlds: Vec<(Place, i64)> = world
                .universe
                .worlds_of(player)
                .map(|(place, planet)| (*place, planet.stock_of(good)))
                .collect();
            for (place, stock) in &worlds {
                let underway = world
                    .trade
                    .flights
                    .values()
                    .any(|flight| flight.to == *place && flight.good == good && flight.errand == Errand::Supply);
                if *stock >= minimum || underway {
                    continue;
                }
                let source = worlds
                    .iter()
                    .filter(|(other, _)| other != place && other.galaxy == place.galaxy)
                    .map(|(other, _)| {
                        let now = world
                            .universe
                            .planets
                            .get(other)
                            .map_or(0, |planet| planet.stock_of(good));
                        (*other, now - minimum)
                    })
                    .filter(|(_, surplus)| *surplus > 0)
                    .max_by_key(|(other, surplus)| (*surplus, std::cmp::Reverse(*other)));
                let Some((from, surplus)) = source else {
                    continue;
                };
                let room = world.trade.free_freighters(player).saturating_mul(capacity);
                let amount = (minimum - stock).min(surplus).min(room);
                if amount > 0 {
                    let _sent = ship(world, terms, player, Errand::Supply, (from, *place), good, amount);
                }
            }
        }
    }
}

/// The expected Adamant per day of a route with `cargo` per trip.
#[must_use]
pub fn expected_per_day(world: &World, terms: &Terms<'_>, route: &Route, cargo: i64) -> i64 {
    let Some(way) = leg_ms(world, terms, route.from, &route.target, route.detour) else {
        return 0;
    };
    let (danger, _) = route_risk(world, terms, route);
    let arriving = cargo - scaled(cargo, danger);
    let per_trip = match &route.target {
        Target::World(place) if target_owner(world, &route.target) != Some(route.owner) => {
            let (revenue, toll, fee) = sale(world, terms, *place, route.good, arriving);
            revenue - toll - fee
        }
        _ => terms.worth_of(route.good, arriving),
    };
    let day = super::hour_ms().saturating_mul(HOURS_PER_DAY);
    let cycle = (way + way).max(1);
    per_trip.saturating_mul(day) / cycle
}

/// Hours of a day.
const HOURS_PER_DAY: i64 = 24;

/// The share of the last trip that the pirates took (‰).
#[must_use]
pub fn last_loss(route: &Route) -> Option<i64> {
    route.last.as_ref().map(|trip| share(trip.lost, trip.cargo))
}
