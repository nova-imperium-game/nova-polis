// The loops of trade must not pay (G14, issue #443, „Geklärt“;
// okf/features/v3-economy-hansa.md §4 and „Abuse potential“). Written first:
// the tests name the rule, the fee numbers of the admin are raised until
// they hold (point 4 of the clarification).
//
// A round trip is: buy a raw good at the Börse with Adamant on Aurelia (1:1),
// carry it on an own route to the foreign market of Eisenfall (1:3), sell it
// there for Adamant, which comes home, and buy again. Everything is counted
// at the base worth of the goods (`Terms::worth`) over all of Lea's worlds,
// so a toll that flows back to Lea's own seat counts as kept. No pirates.
//
// The API these tests use exists already: `TradeCommand::{Exchange,
// OpenRoute, CloseRoute, SetToll}`, `HanseCommand::BuildPost`,
// `exchange::quote`, `routes::leg_ms` and `World.trade.kurs`. What is
// missing is a rule, not a name:
// * the fee numbers `trade.exchange_fee_permille` and
//   `trade.route_fee_permille` must cover the price bonus of a post
//   (`trade.post_price_permille`) on a market whose owner asks no toll;
// * the price a market pays (`routes::market_price`) must follow the Kurs
//   of the Börse (`exchange::kurs` of the good over that of Adamant), or a
//   good bought cheap at the Börse after others sold it sells at its full
//   worth on a route;
// * the memory of a market (`trade.saturation_decay_per_hour`) and the Kurs
//   (`trade.kurs_recovery_per_hour`) must not forget a round trip before the
//   next one starts (a trip takes five hours here), or a repetition pays the
//   same as the first.
#[cfg(test)]
use polis_config::{GameMs, Param, Settings};

use super::super::hanse::{Effect, HanseCommand};
use super::{HOUR, KALT, LEA, place, play, sample, set_stock};
use crate::trade::{Kurs, Target, Terms, TradeCommand, TradeEvent, exchange, routes};
use crate::universe::{Good, Planet, PlanetKind, SystemRef};
use crate::world::{EventKind, World};

/// What one round trip puts in: one freighter load and a half of Adamant.
const STAKE: i64 = 3000;
/// Promethium carried in the comparison of the Börse and a route.
const CARGO: i64 = 2000;

/// The sample without pirates and without Promethium on Aurelia, so a route
/// carries only what the Börse brought.
fn quiet() -> (World, Settings) {
    let (mut world, settings) = sample();
    world.trade.areas.clear();
    set_stock(&mut world, 1, Good::Promethium, 0);
    (world, settings)
}

/// All goods on Lea's worlds, at their base worth in Adamant.
fn holdings(world: &World, settings: &Settings, moment: i64) -> i64 {
    let terms = Terms::new(settings, GameMs(moment));
    world
        .universe
        .worlds_of(LEA)
        .flat_map(|(_, planet)| planet.stock.iter())
        .map(|(good, amount)| terms.worth_of(*good, *amount))
        .sum()
}

/// One leg of a route from Aurelia to Eisenfall.
fn one_leg(world: &World, settings: &Settings, moment: i64) -> i64 {
    let terms = Terms::new(settings, GameMs(moment));
    routes::leg_ms(world, &terms, place(1), &Target::World(place(3)), false).unwrap()
}

/// Carries all Promethium on Aurelia to Eisenfall, sells it and waits until
/// the proceeds are home; returns the moment after.
fn sell_on_route(world: &mut World, settings: &Settings, moment: i64) -> i64 {
    let cargo = world.universe.planets[&place(1)].stock_of(Good::Promethium);
    let events = play(
        world,
        settings,
        moment,
        TradeCommand::OpenRoute {
            player: LEA,
            from: place(1),
            target: Target::World(place(3)),
            good: Good::Promethium,
            cargo,
        },
    )
    .unwrap();
    let EventKind::Trade(TradeEvent::RouteOpened { route, .. }) = events[0].kind else {
        panic!("{events:?}")
    };
    let home = moment + 2 * one_leg(world, settings, moment);
    world.advance(settings, GameMs(home));
    play(world, settings, home, TradeCommand::CloseRoute { player: LEA, route }).unwrap();
    assert!(world.trade.flights.is_empty(), "nothing left on the way");
    home
}

/// One round trip with `STAKE` Adamant; returns the moment after and what
/// it earned (negative: what it cost).
fn round_trip(world: &mut World, settings: &Settings, moment: i64) -> (i64, i64) {
    let before = holdings(world, settings, moment);
    play(
        world,
        settings,
        moment,
        TradeCommand::Exchange {
            player: LEA,
            world: place(1),
            give: Good::Adamant,
            take: Good::Promethium,
            amount: STAKE,
        },
    )
    .unwrap();
    let back = moment + settings.value(Param::TradeExchangeTripMs, GameMs(moment));
    world.advance(settings, GameMs(back));
    let after = sell_on_route(world, settings, back);
    (after, holdings(world, settings, after) - before)
}

/// Kaltmark asks no toll on Eisenfall and Lea has a post for a better price
/// in its market: the friendliest market a loop can find.
fn friendly_market(world: &mut World, settings: &Settings) {
    play(
        world,
        settings,
        0,
        TradeCommand::SetToll {
            player: KALT,
            world: place(3),
            percent: 0,
        },
    )
    .unwrap();
    play(
        world,
        settings,
        0,
        TradeCommand::Hanse(HanseCommand::BuildPost {
            player: LEA,
            market: place(3).system_ref(),
            effect: Effect::Price,
        }),
    )
    .unwrap();
}

/// Two more worlds of Lea in the system of Eisenfall: Lea owns its market
/// and its toll goes to Lea's seat there.
fn own_market(world: &mut World) {
    for position in [2, 3] {
        let mut planet = Planet::unclaimed(format!("Vorposten {position}"), PlanetKind::Normal, 0, 4);
        planet.owner = Some(LEA);
        let spot = crate::universe::Place {
            galaxy: 1,
            system: 3,
            position,
        };
        world.universe.planets.insert(spot, planet);
    }
    assert_eq!(
        crate::trade::hanse::owner(world, SystemRef { galaxy: 1, system: 3 }),
        Some(LEA)
    );
}

#[test]
fn a_round_trip_through_a_foreign_market_loses_value() {
    let (mut world, settings) = quiet();
    let (_, earned) = round_trip(&mut world, &settings, 0);
    assert!(earned < 0, "a round trip earned {earned} Adamant");
}

#[test]
fn a_round_trip_through_a_market_without_toll_and_with_a_price_post_loses_value() {
    let (mut world, settings) = quiet();
    friendly_market(&mut world, &settings);
    let (_, earned) = round_trip(&mut world, &settings, 0);
    assert!(
        earned < 0,
        "with no toll and a post for price a round trip earned {earned} Adamant"
    );
}

#[test]
fn a_round_trip_after_others_sold_the_good_at_the_boerse_loses_value() {
    let (mut world, settings) = quiet();
    let lowest = settings.value(Param::TradeKursMinPermille, GameMs(0));
    world.trade.kurs.insert(
        Good::Promethium,
        Kurs {
            permille: lowest,
            moved: GameMs(0),
        },
    );
    let (_, earned) = round_trip(&mut world, &settings, 0);
    assert!(
        earned < 0,
        "Promethium bought at a Kurs of {lowest} ‰ and sold on a route earned {earned} Adamant"
    );
}

#[test]
fn each_repetition_of_a_round_trip_pays_strictly_less() {
    for friendly in [false, true] {
        let (mut world, settings) = quiet();
        if friendly {
            friendly_market(&mut world, &settings);
        }
        let mut moment = 0;
        let mut results = Vec::new();
        for _ in 0..3 {
            let (after, earned) = round_trip(&mut world, &settings, moment);
            results.push(earned);
            moment = after;
        }
        assert!(
            results.windows(2).all(|pair| pair[1] < pair[0]),
            "friendly market {friendly}: {results:?}"
        );
        assert!(
            results.iter().all(|earned| *earned < 0),
            "friendly market {friendly}: {results:?}"
        );
    }
}

#[test]
fn a_round_trip_an_hour_later_pays_no_more_than_the_first() {
    // the memory of the market and the Kurs drift back: waiting must not
    // turn a losing loop into a winning one
    let (mut world, settings) = quiet();
    let (after, first) = round_trip(&mut world, &settings, 0);
    let (_, later) = round_trip(&mut world, &settings, after + HOUR);
    assert!(later <= first, "first {first}, an hour later {later}");
    assert!(later < 0, "{later}");
}

/// What `CARGO` Promethium on Aurelia cost when sold on a route to
/// Eisenfall, and the fee of the Börse for the same Promethium.
fn route_cost_and_fee(world: &mut World, settings: &Settings) -> (i64, i64) {
    set_stock(world, 1, Good::Promethium, CARGO);
    let terms = Terms::new(settings, GameMs(0));
    let worth = terms.worth_of(Good::Promethium, CARGO);
    let through_boerse = exchange::quote(world, &terms, Good::Promethium, Good::Adamant, CARGO);
    let charge = worth - through_boerse;
    assert_eq!(
        charge,
        worth * settings.value(Param::TradeExchangeFeePermille, GameMs(0)) / 1000,
        "at a Kurs of 1000 ‰ the Börse keeps exactly its fee"
    );
    let before = holdings(world, settings, 0);
    let after = sell_on_route(world, settings, 0);
    (before - holdings(world, settings, after), charge)
}

#[test]
fn a_good_sold_on_a_route_to_a_foreign_market_costs_at_least_the_exchange_fee() {
    let (mut world, settings) = quiet();
    let (cost, charge) = route_cost_and_fee(&mut world, &settings);
    assert!(cost >= charge, "the route cost {cost}, the Börse takes {charge}");
}

#[test]
fn a_good_sold_through_the_own_market_costs_at_least_the_exchange_fee() {
    let (mut world, settings) = quiet();
    own_market(&mut world);
    let (cost, charge) = route_cost_and_fee(&mut world, &settings);
    assert!(
        cost >= charge,
        "through the own market (the toll comes back) the route cost {cost}, the Börse takes {charge}"
    );
}

#[test]
fn a_good_sold_where_no_toll_is_asked_costs_at_least_the_exchange_fee() {
    // the price bonus of a post (§91) is a paid investment and left out
    // (#443, decision 8): the rule holds on a market that asks no toll
    let (mut world, settings) = quiet();
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::SetToll {
            player: KALT,
            world: place(3),
            percent: 0,
        },
    )
    .unwrap();
    let (cost, charge) = route_cost_and_fee(&mut world, &settings);
    assert!(
        cost >= charge,
        "with no toll the route cost {cost}, the Börse takes {charge}"
    );
}

#[test]
fn a_round_trip_with_a_big_stake_loses_value() {
    // the own purchase lowers the Kurs of Adamant and raises that of
    // Promethium; the route must not pay that move back (fifteen loads,
    // with the old 1:1 the toll-free loop earned)
    let (mut world, settings) = quiet();
    world.trade.realms.get_mut(&LEA).unwrap().freighters = 200;
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::SetToll {
            player: KALT,
            world: place(3),
            percent: 0,
        },
    )
    .unwrap();
    let before = holdings(&world, &settings, 0);
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::Exchange {
            player: LEA,
            world: place(1),
            give: Good::Adamant,
            take: Good::Promethium,
            amount: 30_000,
        },
    )
    .unwrap();
    let back = settings.value(Param::TradeExchangeTripMs, GameMs(0));
    world.advance(&settings, GameMs(back));
    let terms = Terms::new(&settings, GameMs(back));
    assert!(
        exchange::kurs(&world, &terms, Good::Adamant) < exchange::kurs(&world, &terms, Good::Promethium),
        "the purchase moved the Kurs"
    );
    assert_eq!(
        routes::market_price(&world, &terms, place(3), Good::Promethium),
        terms.worth(Good::Promethium),
        "a market pays no more than the worth"
    );
    let after = sell_on_route(&mut world, &settings, back);
    let earned = holdings(&world, &settings, after) - before;
    assert!(earned < 0, "a loop of fifteen loads earned {earned} Adamant");
}

#[test]
fn a_good_the_boerse_does_not_trade_keeps_its_worth_whatever_the_kurs_of_adamant() {
    let (mut world, settings) = quiet();
    let lowest = settings.value(Param::TradeKursMinPermille, GameMs(0));
    world.trade.kurs.insert(
        Good::Adamant,
        Kurs {
            permille: lowest,
            moved: GameMs(0),
        },
    );
    let terms = Terms::new(&settings, GameMs(0));
    assert_eq!(
        routes::market_price(&world, &terms, place(3), Good::Tools),
        terms.worth(Good::Tools)
    );
    assert_eq!(
        routes::market_price(&world, &terms, place(3), Good::Promethium),
        terms.worth(Good::Promethium),
        "nor does a raw good earn more than its worth when Adamant is cheap"
    );
}

#[test]
fn a_raw_good_cheap_at_the_boerse_sells_on_a_route_at_its_kurs_share_of_the_worth() {
    let (mut world, settings) = quiet();
    world.trade.kurs.insert(
        Good::Promethium,
        Kurs {
            permille: 500,
            moved: GameMs(0),
        },
    );
    let terms = Terms::new(&settings, GameMs(0));
    let worth = terms.worth(Good::Promethium);
    assert!(worth >= 4, "a worth that halves visibly: {worth}");
    assert_eq!(
        routes::market_price(&world, &terms, place(3), Good::Promethium),
        worth / 2,
        "worth x Kurs of the good / Kurs of Adamant"
    );
}
