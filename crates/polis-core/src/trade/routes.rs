//! Routes, one-off flights, pirates and the automatic supply.

use polis_config::{GameMs, Param};

use super::{Errand, Flight, Leg, PERCENT, Route, Target, Terms, Trip, hanse, load, scaled, share, travel_ms, unload};
use crate::universe::{Good, PER_MILLE, Place, SystemRef};
use crate::world::{PlayerId, Refusal, World};

/// The system a target lies in.
#[must_use]
pub fn target_system(world: &World, target: &Target) -> Option<SystemRef> {
    match target {
        Target::World(place) => world.universe.planets.contains_key(place).then(|| place.system_ref()),
        Target::Consumer(key) => world.trade.consumers.get(key).map(|consumer| consumer.system),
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

/// Whether the straight way from `start` to `finish` passes the circle around
/// `centre` with `radius` (whole numbers, no floating point).
#[must_use]
pub fn crosses(start: (i64, i64), finish: (i64, i64), centre: (i64, i64), radius: i64) -> bool {
    let across = i128::from(finish.0 - start.0);
    let down = i128::from(finish.1 - start.1);
    let to_east = i128::from(centre.0 - start.0);
    let to_south = i128::from(centre.1 - start.1);
    let reach = i128::from(radius) * i128::from(radius);
    let length = across * across + down * down;
    let along = to_east * across + to_south * down;
    let near = to_east * to_east + to_south * to_south;
    if length == 0 || along <= 0 {
        return near <= reach;
    }
    if along >= length {
        let (rest_east, rest_south) = (i128::from(centre.0 - finish.0), i128::from(centre.1 - finish.1));
        return rest_east * rest_east + rest_south * rest_south <= reach;
    }
    near * length - along * along <= reach * length
}

/// The share of the cargo the pirates take on the way from `start` to `finish`
/// (‰) and the area that takes it; nothing on a detour, less with an escort.
#[must_use]
pub fn risk(
    world: &World,
    terms: &Terms<'_>,
    start: SystemRef,
    finish: SystemRef,
    detour: bool,
    escorted: bool,
) -> (i64, Option<u32>) {
    if detour {
        return (0, None);
    }
    let (Some(from), Some(to)) = (super::star(world, start), super::star(world, finish)) else {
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
    let reduction = if escorted {
        scaled(pressure, terms.value(Param::TradeEscortCutPermille))
    } else {
        0
    };
    (pressure - reduction, Some(id))
}

/// The risk of a route as it flies now.
#[must_use]
pub fn route_risk(world: &World, terms: &Terms<'_>, route: &Route) -> (i64, Option<u32>) {
    let Some(finish) = target_system(world, &route.target) else {
        return (0, None);
    };
    risk(
        world,
        terms,
        route.from.system_ref(),
        finish,
        route.detour,
        route.escorted,
    )
}

/// One way of a route in ms, with the detour.
#[must_use]
pub fn leg_ms(world: &World, terms: &Terms<'_>, from: Place, target: &Target, detour: bool) -> Option<i64> {
    let finish = target_system(world, target)?;
    let straight = travel_ms(world, terms, from.system_ref(), finish)?;
    Some(if detour {
        scaled(straight, terms.value(Param::TradeDetourPermille))
    } else {
        straight
    })
}

/// The price a market pays for one unit of `good` (‰ Adamant), after its
/// memory and at the Kurs of the Börse (G14, #443).
#[must_use]
pub fn market_price(world: &World, terms: &Terms<'_>, place: Place, good: Good) -> i64 {
    let sated = world.trade.saturation(terms, place, good);
    scaled(worth_at_kurs(world, terms, good), PER_MILLE - sated)
}

/// The worth of one unit of `good` at the Kurs of the Börse: worth × Kurs of
/// the good / Kurs of Adamant, so a raw good bought cheap at the Börse does
/// not sell at its full worth on a route. Never above the worth: the Kurs a
/// player's own purchase pushes up (and Adamant's down) must not pay on a
/// route, or a big enough loop earns. Goods the Börse does not trade keep
/// their worth.
fn worth_at_kurs(world: &World, terms: &Terms<'_>, good: Good) -> i64 {
    let worth = terms.worth(good);
    if !good.is_raw() {
        return worth;
    }
    let adamant = super::exchange::kurs(world, terms, Good::Adamant);
    let traded = super::exchange::kurs(world, terms, good).max(0);
    if adamant <= 0 || traded >= adamant {
        return worth;
    }
    // traded < adamant: the result lies between 0 and the worth
    i64::try_from(i128::from(worth) * i128::from(traded) / i128::from(adamant)).unwrap_or(worth)
}

/// What a sale of `amount` brings in a foreign market: revenue, toll, fee.
#[must_use]
pub fn sale(world: &World, terms: &Terms<'_>, place: Place, good: Good, amount: i64) -> (i64, i64, i64) {
    let revenue = amount.saturating_mul(market_price(world, terms, place, good)) / PER_MILLE;
    let toll = revenue.saturating_mul(world.trade.toll(terms, place)) / PERCENT;
    let levy = scaled(revenue, terms.value(Param::TradeRouteFeePermille));
    (revenue, toll, levy)
}

/// The share of the toll a route loading at `from` pays, in ‰: a route of
/// a republic world pays `trade.republic_toll_permille` (§91).
#[must_use]
pub fn republic_toll(world: &World, terms: &Terms<'_>, from: Place) -> i64 {
    if crate::republic::is_republic(world, from) {
        terms.value(Param::TradeRepublicTollPermille)
    } else {
        PER_MILLE
    }
}

/// What a sale of a route brings: the price after its share in the market
/// (§91 K4), no toll on a commission it serves.
#[must_use]
pub fn route_sale(
    world: &World,
    terms: &Terms<'_>,
    (serving, route): (Option<u32>, &Route),
    place: Place,
    amount: i64,
) -> (i64, i64, i64) {
    let (revenue, toll, levy) = sale(world, terms, place, route.good, amount);
    let factor = hanse::price_factor(world, terms, route.owner, place.system_ref(), route.good);
    let revenue = scaled(
        scaled(revenue, factor),
        super::firm::sale_factor(world, terms, route.owner, route.good),
    );
    let toll = if serving.is_some_and(|id| hanse::commission_of(world, terms, id).is_some()) {
        0
    } else {
        scaled(scaled(toll, factor), republic_toll(world, terms, route.from))
    };
    (revenue, toll, scaled(levy, factor))
}

/// What a route loads at home: the automatic supply comes first (§91 K3),
/// so a route to a foreign market leaves the minimum stock of its good.
#[must_use]
pub fn loadable(world: &World, route: &Route) -> i64 {
    let profit = match &route.target {
        Target::World(place) => target_owner(world, &Target::World(*place)) != Some(route.owner),
        Target::Consumer(_) => false,
    };
    if !profit {
        return route.load;
    }
    let minimum = world
        .trade
        .ledger(route.owner)
        .minimum
        .get(&route.good)
        .copied()
        .unwrap_or(0);
    let stock = world
        .universe
        .planets
        .get(&route.from)
        .map_or(0, |planet| planet.stock_of(route.good));
    route.load.min((stock - minimum).max(0))
}

/// Whether a route waits because the supply keeps its good (§91 K3).
#[must_use]
pub fn waits_for_supply(world: &World, route: &Route) -> bool {
    loadable(world, route) < route.load
        && world
            .trade
            .ledger(route.owner)
            .minimum
            .get(&route.good)
            .is_some_and(|minimum| *minimum > 0)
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
    owned_by(world, player, from)?;
    let finish = target_system(world, &target).ok_or(Refusal::UnknownWorld)?;
    if target == Target::World(from) {
        return Err(Refusal::SameWorld);
    }
    if finish.galaxy != from.galaxy {
        return Err(Refusal::OtherGalaxy);
    }
    if cargo <= 0 {
        return Err(Refusal::NothingToCarry);
    }
    if target_owner(world, &target) != Some(player) {
        super::money::open_to(world, player)?;
    }
    let freighters = super::firm::freighters_for(world, terms, player, cargo);
    let free = world.trade.free_freighters(player);
    if free < freighters {
        return Err(Refusal::FewFreighters {
            needed: freighters,
            free,
        });
    }
    let travel = leg_ms(world, terms, from, &target, false).ok_or(Refusal::UnknownWorld)?;
    let probe = Route {
        owner: player,
        name: String::new(),
        from,
        target: target.clone(),
        good,
        load: cargo,
        freighters,
        escorted: false,
        detour: false,
        insured: false,
        stage: Leg::Outbound {
            arrives: terms.moment(),
            cargo,
        },
        last: None,
    };
    let loaded = load(world, from, good, loadable(world, &probe));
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
            stage: Leg::Outbound {
                arrives: GameMs(terms.moment().0 + travel),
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
pub fn owned_by(world: &World, player: PlayerId, place: Place) -> Result<(), Refusal> {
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
    let travel = leg_ms(world, terms, route.from, &route.target, route.detour)
        .unwrap_or_else(|| terms.value(Param::TradeTravelMinMs))
        .max(1);
    let stage = match route.stage {
        Leg::Outbound { arrives, cargo } => {
            let trip = arrive(world, terms, (id, &route), arrives, cargo);
            let proceeds = trip.earned + trip.payout;
            let returned = if trip.barred { trip.delivered } else { trip.unsold };
            if let Some(stored) = world.trade.routes.get_mut(&id) {
                stored.last = Some(trip);
            }
            Leg::Inbound {
                returns: GameMs(arrives.0 + travel),
                proceeds,
                returned,
            }
        }
        Leg::Inbound {
            returns,
            proceeds,
            returned,
        } => {
            unload(world, terms, route.from, Good::Adamant, proceeds);
            unload(world, terms, route.from, route.good, returned);
            let cargo = load(world, route.from, route.good, loadable(world, &route));
            if route.insured {
                let premium = premium(world, terms, &route, cargo);
                load(world, route.from, Good::Adamant, premium);
            }
            Leg::Outbound {
                arrives: GameMs(returns.0 + travel),
                cargo,
            }
        }
    };
    if let Some(stored) = world.trade.routes.get_mut(&id) {
        stored.stage = stage;
    }
}

/// The premium of the insurance for a trip with `cargo`.
#[must_use]
pub fn premium(world: &World, terms: &Terms<'_>, route: &Route, cargo: i64) -> i64 {
    let (danger, _) = route_risk(world, terms, route);
    let expected = scaled(terms.worth_of(route.good, cargo), danger);
    scaled(expected, terms.value(Param::TradeInsurancePremiumPermille))
}

/// The raid of a letter of marque (B2) against the owner of `route` in
/// `area`: its captains take `fleets.marque_raid_permille` of what the
/// pirates `left`, an escort cuts that like the pirates' share, and the loot
/// goes to the issuer, who is named on the trip.
fn raid(
    world: &mut World,
    terms: &Terms<'_>,
    route: &Route,
    area: Option<u32>,
    (arrived, left): (GameMs, i64),
) -> (i64, Option<PlayerId>) {
    let Some((marque, issuer)) = area
        .and_then(|id| world.navy.letter_against(id, route.owner, arrived))
        .and_then(|marque| world.navy.marques.get(&marque).map(|letter| (marque, letter.issuer)))
    else {
        return (0, None);
    };
    let mut seized = scaled(left, terms.value(Param::FleetsMarqueRaidPermille));
    if route.escorted {
        seized -= scaled(seized, terms.value(Param::TradeEscortCutPermille));
    }
    world.navy.book_raid(marque, seized);
    if let Some(capital) = world.players.get(&issuer).and_then(|seat| seat.capital) {
        unload(world, terms, capital, route.good, seized);
    }
    (seized, Some(issuer))
}

fn arrive(world: &mut World, terms: &Terms<'_>, (id, route): (u32, &Route), arrived: GameMs, cargo: i64) -> Trip {
    let (danger, area) = route_risk(world, terms, route);
    let lost = scaled(cargo, danger);
    let (seized, privateer) = raid(world, terms, route, area, (arrived, cargo - lost));
    let delivered = cargo - lost - seized;
    // the patron's share of the loot (nothing when nothing was lost)
    if let Some(patron) = area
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
        area: (lost > 0 || seized > 0).then_some(area).flatten(),
        seized,
        privateer,
        ..Trip::default()
    };
    match &route.target {
        Target::World(place) if target_owner(world, &route.target) == Some(route.owner) => {
            unload(world, terms, *place, route.good, delivered);
        }
        Target::World(_) if super::money::embargoed(world, route.owner) => {
            trip.unsold = delivered;
        }
        Target::World(place) if !hanse::may_sell(world, terms, route.owner, place.system_ref(), route.good) => {
            trip.barred = true;
        }
        Target::World(place) => {
            let (revenue, toll, levy) = route_sale(world, terms, (Some(id), route), *place, delivered);
            if let Some(seat) = hanse::seat(world, place.system_ref()) {
                unload(world, terms, seat, Good::Adamant, toll);
            }
            world.trade.sate(terms, *place, route.good, delivered);
            hanse::practise(world, terms, route.owner, route.good, delivered);
            trip.toll = toll;
            trip.earned = revenue - toll - levy;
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
    (from, destination): (Place, Place),
    good: Good,
    amount: i64,
) -> Result<u32, Refusal> {
    super::seated(world, player)?;
    owned_by(world, player, from)?;
    owned_by(world, player, destination)?;
    if from == destination {
        return Err(Refusal::SameWorld);
    }
    if from.galaxy != destination.galaxy {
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
    let travel = travel_ms(world, terms, from.system_ref(), destination.system_ref()).ok_or(Refusal::UnknownWorld)?;
    load(world, from, good, carried);
    let id = world.trade.next_id();
    world.trade.flights.insert(
        id,
        Flight {
            owner: player,
            errand,
            from,
            destination,
            good,
            amount: carried,
            freighters,
            departed: terms.moment(),
            arrives: GameMs(terms.moment().0 + travel),
            recalled: false,
            abandoned: None,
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
    flight.abandoned = Some(flight.destination);
    flight.destination = flight.from;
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
            let wanted = ledger.minimum.iter().map(|(good, amount)| (*good, *amount)).collect();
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
                let underway = world.trade.flights.values().any(|flight| {
                    flight.destination == *place && flight.good == good && flight.errand == Errand::Supply
                });
                if *stock >= minimum || underway {
                    continue;
                }
                let source = worlds
                    .iter()
                    .filter(|(other, _)| other != place && other.galaxy == place.galaxy)
                    .map(|(other, _)| {
                        let current = world
                            .universe
                            .planets
                            .get(other)
                            .map_or(0, |planet| planet.stock_of(good));
                        (*other, current - minimum)
                    })
                    .max_by_key(|(other, surplus)| (*surplus, std::cmp::Reverse(*other)));
                let Some((from, surplus)) = source else {
                    continue;
                };
                let room = world.trade.free_freighters(player).saturating_mul(capacity);
                // nothing to send (no surplus, no room) is refused by ship
                let amount = (minimum - stock).min(surplus).min(room);
                let _sent = ship(world, terms, player, Errand::Supply, (from, *place), good, amount);
            }
        }
    }
}

/// The expected Adamant per day of a route with `cargo` per trip.
#[must_use]
pub fn expected_per_day(world: &World, terms: &Terms<'_>, route: &Route, cargo: i64) -> i64 {
    let Some(travel) = leg_ms(world, terms, route.from, &route.target, route.detour) else {
        return 0;
    };
    let (danger, _) = route_risk(world, terms, route);
    let arriving = cargo - scaled(cargo, danger);
    let per_trip = match &route.target {
        Target::World(place) if target_owner(world, &route.target) != Some(route.owner) => {
            let (revenue, toll, levy) = route_sale(world, terms, (None, route), *place, arriving);
            revenue - toll - levy
        }
        _ => terms.worth_of(route.good, arriving),
    };
    let day_ms = super::hour_ms().saturating_mul(HOURS_PER_DAY);
    let cycle = (travel + travel).max(1);
    per_trip.saturating_mul(day_ms) / cycle
}

/// Hours of a day.
const HOURS_PER_DAY: i64 = 24;

/// The share of the last trip that the pirates took (‰).
#[must_use]
pub fn last_loss(route: &Route) -> Option<i64> {
    route.last.as_ref().map(|trip| share(trip.lost, trip.cargo))
}
