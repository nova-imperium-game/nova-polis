// The tests of trade; the module is compiled for tests only (mod.rs).
#[cfg(test)]
use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};

use super::routes::{crosses, expected_per_day, last_loss, market_price, risk};
use super::*;
use crate::economy::HomeWorld;
use crate::universe::{Planet, PlanetKind, StarSystem};
use crate::world::{Command, EventKind, Player};

const HOUR: i64 = 3_600_000;
const LEA: PlayerId = PlayerId(1);
const KALT: PlayerId = PlayerId(2);

fn place(system: u32) -> Place {
    Place {
        galaxy: 1,
        system,
        position: 1,
    }
}

/// Aurelia (1:1) and Kestrel (1:2) of Lea, Eisenfall (1:3) and Ferne (1:4)
/// of Kaltmark; systems 600 apart in a row, 1:4 far off. A pirate area sits
/// on 1:2 with 70 %.
fn sample() -> (World, Settings) {
    let settings = Settings::defaults();
    let mut world = World::default();
    for (system, east, south) in [(1, 0, 0), (2, 600, 0), (3, 1200, 0), (4, 3000, 3000)] {
        world
            .universe
            .systems
            .insert(SystemRef { galaxy: 1, system }, StarSystem { east, south });
    }
    world.universe.systems.insert(
        SystemRef { galaxy: 2, system: 1 },
        StarSystem { east: 20_000, south: 0 },
    );
    for (system, name, owner) in [
        (1, "Aurelia", LEA),
        (2, "Kestrel", LEA),
        (3, "Eisenfall", KALT),
        (4, "Ferne", KALT),
    ] {
        let mut planet = Planet::unclaimed(name.to_owned(), PlanetKind::Normal, 0, 4);
        planet.owner = Some(owner);
        planet.stock = BTreeMap::from([
            (Good::Adamant, 30_000),
            (Good::Promethium, 30_000),
            (Good::Tools, 5_000),
        ]);
        world.universe.planets.insert(place(system), planet);
    }
    let foreign = Place {
        galaxy: 2,
        system: 1,
        position: 1,
    };
    let mut planet = Planet::unclaimed("Fremd".to_owned(), PlanetKind::Normal, 0, 4);
    planet.owner = Some(KALT);
    world.universe.planets.insert(foreign, planet);
    for (seat, name, capital) in [(LEA, "Lea", 1), (KALT, "Kaltmark", 3)] {
        world.players.insert(
            seat,
            Player {
                name: name.to_owned(),
                joined: GameMs(0),
                home: HomeWorld::founded(&settings, GameMs(0)),
                capital: Some(place(capital)),
            },
        );
        world.trade.found(&Terms::new(&settings, GameMs(0)), seat);
    }
    world.trade.areas.insert(
        1,
        PirateArea {
            name: "Aschennest".to_owned(),
            centre: SystemRef { galaxy: 1, system: 2 },
            radius: 100,
            pressure: 700,
            patron: Some(KALT),
        },
    );
    world.trade.last_id = 1;
    (world, settings)
}

fn play(
    world: &mut World,
    settings: &Settings,
    moment: i64,
    command: TradeCommand,
) -> Result<Vec<crate::Event>, Refusal> {
    world.apply(settings, GameMs(moment), &Command::Trade(command))
}

fn stock(world: &World, system: u32, good: Good) -> i64 {
    world.universe.planets[&place(system)].stock_of(good)
}

fn open(world: &mut World, settings: &Settings, from: u32, to: u32, good: Good) -> u32 {
    let events = play(
        world,
        settings,
        0,
        TradeCommand::OpenRoute {
            player: LEA,
            from: place(from),
            target: Target::World(place(to)),
            good,
            cargo: 4000,
        },
    )
    .unwrap();
    match &events[0].kind {
        EventKind::Trade(TradeEvent::RouteOpened { route, .. }) => *route,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_way_crosses_a_circle_only_near_its_line() {
    assert!(crosses((0, 0), (1200, 0), (600, 50), 100));
    assert!(!crosses((0, 0), (1200, 0), (600, 150), 100));
    assert!(!crosses((0, 0), (1200, 0), (1400, 0), 100));
    assert!(crosses((0, 0), (1200, 0), (1250, 0), 100), "near the end");
    assert!(crosses((0, 0), (0, 0), (50, 0), 100), "a point");
    assert!(!crosses((0, 0), (1200, 0), (-150, 0), 100));
}

#[test]
fn a_route_through_a_pirate_area_loses_its_share_and_the_patron_gets_loot() {
    let (mut world, settings) = sample();
    let route = open(&mut world, &settings, 1, 3, Good::Promethium);
    assert_eq!(stock(&world, 1, Good::Promethium), 26_000, "loaded at the start");
    assert_eq!(world.trade.free_freighters(LEA), 4);
    let way = 1200 * settings.value(Param::TradeTravelMsPerUnit, GameMs(0));
    let kalt_before = stock(&world, 3, Good::Promethium);
    world.advance(&settings, GameMs(way));
    let found = &world.trade.routes[&route];
    let trip = found.last.clone().unwrap();
    assert_eq!((trip.cargo, trip.lost, trip.delivered), (4000, 2800, 1200));
    assert_eq!(last_loss(found), Some(700));
    assert_eq!(trip.area, Some(1));
    // Kaltmark gets half the loot on his capital (which is also the market)
    assert_eq!(stock(&world, 3, Good::Promethium), kalt_before + 1400);
    // the sale: 1200 Promethium at 1,2 Adamant = 1440, 10 % toll, 5 % fee
    assert_eq!(trip.toll, 144);
    assert_eq!(trip.earned, 1440 - 144 - 72);
    assert!(matches!(found.stage, Leg::Inbound { proceeds: 1224, .. }));
    let aurelia = stock(&world, 1, Good::Adamant);
    world.advance(&settings, GameMs(way * 2));
    assert_eq!(
        stock(&world, 1, Good::Adamant),
        aurelia + 1224,
        "the proceeds come home"
    );
    assert_eq!(stock(&world, 1, Good::Promethium), 22_000, "and it loads again");
}

#[test]
fn escort_detour_and_insurance_change_the_trip() {
    let (mut world, settings) = sample();
    let terms = Terms::new(&settings, GameMs(0));
    let (start, end) = (place(1).system_ref(), place(3).system_ref());
    assert_eq!(risk(&world, &terms, start, end, false, true), (210, Some(1)));
    assert_eq!(risk(&world, &terms, start, end, true, false), (0, None));
    let route = open(&mut world, &settings, 1, 3, Good::Promethium);
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::Escort {
            player: LEA,
            route,
            active: true,
        },
    )
    .unwrap();
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::Insure {
            player: LEA,
            route,
            active: true,
        },
    )
    .unwrap();
    assert_eq!(world.trade.free_escorts(LEA), 1);
    let way = 1200 * settings.value(Param::TradeTravelMsPerUnit, GameMs(0));
    world.advance(&settings, GameMs(way));
    let trip = world.trade.routes[&route].last.clone().unwrap();
    assert_eq!(trip.lost, 840);
    // 840 Promethium are worth 1008 Adamant, 60 % paid out
    assert_eq!(trip.payout, 604);
    play(
        &mut world,
        &settings,
        way,
        TradeCommand::Detour {
            player: LEA,
            route,
            active: true,
        },
    )
    .unwrap();
    let found = world.trade.routes[&route].clone();
    let terms = Terms::new(&settings, GameMs(way));
    assert_eq!(super::routes::route_risk(&world, &terms, &found), (0, None));
    assert!(expected_per_day(&world, &terms, &found, 4000) > 0);
    // a second escort, then none is free
    let other = open(&mut world, &settings, 2, 3, Good::Adamant);
    play(
        &mut world,
        &settings,
        way,
        TradeCommand::Escort {
            player: LEA,
            route: other,
            active: true,
        },
    )
    .unwrap();
    let third = open(&mut world, &settings, 1, 4, Good::Adamant);
    assert_eq!(
        play(
            &mut world,
            &settings,
            way,
            TradeCommand::Escort {
                player: LEA,
                route: third,
                active: true
            }
        ),
        Err(Refusal::NoEscort)
    );
}

#[test]
fn a_market_remembers_what_it_gets_and_pays_less() {
    let (mut world, settings) = sample();
    let terms = Terms::new(&settings, GameMs(0));
    let fresh = market_price(&world, &terms, place(4), Good::Adamant);
    assert_eq!(fresh, 1000);
    world.trade.sate(&terms, place(4), Good::Adamant, 4000);
    assert_eq!(market_price(&world, &terms, place(4), Good::Adamant), 960);
    let later = Terms::new(&settings, GameMs(2 * HOUR));
    assert_eq!(world.trade.saturation(&later, place(4), Good::Adamant), 20);
    let much_later = Terms::new(&settings, GameMs(10 * HOUR));
    assert_eq!(world.trade.saturation(&much_later, place(4), Good::Adamant), 0);
}

#[test]
fn a_supply_route_to_an_own_world_moves_the_goods() {
    let (mut world, settings) = sample();
    world.trade.areas.clear();
    let route = open(&mut world, &settings, 1, 2, Good::Tools);
    let way = settings
        .value(Param::TradeTravelMinMs, GameMs(0))
        .max(600 * settings.value(Param::TradeTravelMsPerUnit, GameMs(0)));
    world.advance(&settings, GameMs(way));
    assert_eq!(
        stock(&world, 2, Good::Tools),
        5_000 + 4000.min(settings.value(Param::WorldsGoodsStore, GameMs(0)) - 5_000)
    );
    assert_eq!(world.trade.routes[&route].last.as_ref().unwrap().earned, 0);
}

#[test]
fn a_flight_arrives_or_turns_when_called_back() {
    let (mut world, settings) = sample();
    let events = play(
        &mut world,
        &settings,
        0,
        TradeCommand::Ship {
            player: LEA,
            from: place(1),
            destination: place(2),
            good: Good::Promethium,
            amount: 5000,
        },
    )
    .unwrap();
    let EventKind::Trade(TradeEvent::Shipped { flight, arrives, .. }) = events[0].kind else {
        panic!()
    };
    assert_eq!(world.trade.free_freighters(LEA), 3);
    let half = arrives.0 / 2;
    assert_eq!(
        play(
            &mut world,
            &settings,
            half,
            TradeCommand::Recall { player: KALT, flight }
        ),
        Err(Refusal::NotYourConvoy)
    );
    play(
        &mut world,
        &settings,
        half,
        TradeCommand::Recall { player: LEA, flight },
    )
    .unwrap();
    assert_eq!(
        play(
            &mut world,
            &settings,
            half,
            TradeCommand::Recall { player: LEA, flight }
        ),
        Err(Refusal::CannotRecall)
    );
    world.advance(&settings, GameMs(half * 2));
    assert_eq!(stock(&world, 1, Good::Promethium), 30_000, "back home");
    assert_eq!(stock(&world, 2, Good::Promethium), 30_000);
    assert!(world.trade.flights.is_empty());
}

#[test]
fn the_boerse_pays_at_its_kurs_and_the_kurs_comes_back() {
    let (mut world, settings) = sample();
    let terms = Terms::new(&settings, GameMs(0));
    assert_eq!(
        super::exchange::quote(&world, &terms, Good::Adamant, Good::Psikristall, 3000),
        1940
    );
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::Exchange {
            player: LEA,
            world: place(1),
            give: Good::Adamant,
            take: Good::Psikristall,
            amount: 3000,
        },
    )
    .unwrap();
    assert_eq!(stock(&world, 1, Good::Adamant), 27_000);
    assert_eq!(super::exchange::kurs(&world, &terms, Good::Adamant), 985);
    world.advance(&settings, GameMs(HOUR));
    assert_eq!(stock(&world, 1, Good::Psikristall), 1940);
    let later = Terms::new(&settings, GameMs(HOUR));
    assert_eq!(super::exchange::kurs(&world, &later, Good::Adamant), 1000);
    assert_eq!(
        play(
            &mut world,
            &settings,
            HOUR,
            TradeCommand::Exchange {
                player: LEA,
                world: place(1),
                give: Good::Adamant,
                take: Good::Adamant,
                amount: 10,
            }
        ),
        Err(Refusal::NotTraded)
    );
}

#[test]
fn an_offer_is_taken_withdrawn_or_runs_out() {
    let (mut world, settings) = sample();
    let post = |world: &mut World, moment| {
        let events = play(
            world,
            &settings,
            moment,
            TradeCommand::Post {
                player: KALT,
                world: place(3),
                give: Good::Tools,
                give_amount: 1000,
                take: Good::Adamant,
                take_amount: 2000,
            },
        )
        .unwrap();
        match events[0].kind {
            EventKind::Trade(TradeEvent::OfferPosted { offer, .. }) => offer,
            _ => panic!(),
        }
    };
    let offer = post(&mut world, 0);
    assert_eq!(stock(&world, 3, Good::Tools), 4000);
    assert_eq!(
        play(
            &mut world,
            &settings,
            0,
            TradeCommand::Accept {
                player: KALT,
                offer,
                world: place(3)
            }
        ),
        Err(Refusal::OwnOffer)
    );
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::Accept {
            player: LEA,
            offer,
            world: place(1),
        },
    )
    .unwrap();
    assert_eq!(stock(&world, 3, Good::Adamant), 32_000, "paid at once");
    world.advance(
        &settings,
        GameMs(2 * 1200 * settings.value(Param::TradeTravelMsPerUnit, GameMs(0))),
    );
    assert_eq!(stock(&world, 1, Good::Tools), 6_000);
    let second = post(&mut world, 0);
    assert_eq!(
        play(
            &mut world,
            &settings,
            0,
            TradeCommand::Withdraw {
                player: LEA,
                offer: second
            }
        ),
        Err(Refusal::NotYourOffer)
    );
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::Withdraw {
            player: KALT,
            offer: second,
        },
    )
    .unwrap();
    assert_eq!(stock(&world, 3, Good::Tools), 4000);
    let third = post(&mut world, 0);
    world.advance(&settings, GameMs(settings.value(Param::TradeOfferMs, GameMs(0))));
    assert!(!world.trade.offers.contains_key(&third));
    assert_eq!(stock(&world, 3, Good::Tools), 4000);
}

#[test]
fn the_automatic_supply_keeps_the_minimum_and_loses_its_shrinkage() {
    let (mut world, settings) = sample();
    world
        .universe
        .planets
        .get_mut(&place(2))
        .unwrap()
        .stock
        .insert(Good::Promethium, 2000);
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::SetMinimum {
            player: LEA,
            good: Good::Promethium,
            amount: 10_000,
        },
    )
    .unwrap();
    world.advance(&settings, GameMs(HOUR));
    assert_eq!(world.trade.flights.len(), 1, "one flight from Aurelia");
    assert_eq!(stock(&world, 1, Good::Promethium), 22_000);
    world.advance(&settings, GameMs(2 * HOUR + HOUR));
    // 8,000 sent, 3 % lost on the way; the next check sends the 240 missing
    assert_eq!(stock(&world, 2, Good::Promethium), 2000 + 7760 + 233);
    // and at the same moment the last 7 that went missing leave again
    assert_eq!(stock(&world, 1, Good::Promethium), 30_000 - 8000 - 240 - 7);
}

#[test]
fn a_route_supplies_a_consumer() {
    let (mut world, settings) = sample();
    world.trade.areas.clear();
    register(
        &mut world,
        "flotte:raub",
        Consumer {
            owner: LEA,
            name: "Raubgeschwader".to_owned(),
            system: SystemRef { galaxy: 1, system: 3 },
            need: 1,
            store: 100,
            counted: GameMs(0),
        },
    );
    assert!(!supplied(&world, "flotte:raub"));
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::OpenRoute {
            player: LEA,
            from: place(1),
            target: Target::Consumer("flotte:raub".to_owned()),
            good: Good::Promethium,
            cargo: 4000,
        },
    )
    .unwrap();
    assert!(supplied(&world, "flotte:raub"));
    let way = 1200 * settings.value(Param::TradeTravelMsPerUnit, GameMs(0));
    world.advance(&settings, GameMs(way));
    let consumer = &world.trade.consumers["flotte:raub"];
    assert_eq!(consumer_store(consumer, &settings, GameMs(way)), (4000, Some(4000)));
}

#[test]
fn many_small_steps_give_the_same_world_as_one_jump() {
    let (mut world, settings) = sample();
    open(&mut world, &settings, 1, 3, Good::Promethium);
    open(&mut world, &settings, 2, 4, Good::Adamant);
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::SetMinimum {
            player: LEA,
            good: Good::Tools,
            amount: 6_000,
        },
    )
    .unwrap();
    let mut stepped = world.clone();
    let end = 30 * HOUR;
    for moment in (0..=end).step_by(usize::try_from(HOUR / 7).unwrap()) {
        stepped.advance(&settings, GameMs(moment));
    }
    stepped.advance(&settings, GameMs(end));
    world.advance(&settings, GameMs(end));
    assert_eq!(world.trade, stepped.trade);
    assert_eq!(world.universe, stepped.universe);
}

#[test]
fn the_rules_refuse_what_trade_does_not_allow() {
    let (mut world, settings) = sample();
    let route = |from, target, cargo| TradeCommand::OpenRoute {
        player: LEA,
        from,
        target,
        good: Good::Adamant,
        cargo,
    };
    let far = Place {
        galaxy: 2,
        system: 1,
        position: 1,
    };
    assert_eq!(
        play(&mut world, &settings, 0, route(place(3), Target::World(place(1)), 10)),
        Err(Refusal::NotYours)
    );
    assert_eq!(
        play(&mut world, &settings, 0, route(place(1), Target::World(place(1)), 10)),
        Err(Refusal::SameWorld)
    );
    assert_eq!(
        play(&mut world, &settings, 0, route(place(1), Target::World(far), 10)),
        Err(Refusal::OtherGalaxy)
    );
    assert_eq!(
        play(&mut world, &settings, 0, route(place(1), Target::World(place(3)), 0)),
        Err(Refusal::NothingToCarry)
    );
    assert_eq!(
        play(
            &mut world,
            &settings,
            0,
            route(place(1), Target::World(place(3)), 100_000)
        ),
        Err(Refusal::FewFreighters { needed: 50, free: 6 })
    );
    assert_eq!(
        play(
            &mut world,
            &settings,
            0,
            route(place(1), Target::Consumer("x".to_owned()), 10)
        ),
        Err(Refusal::UnknownWorld)
    );
    assert_eq!(
        play(
            &mut world,
            &settings,
            0,
            TradeCommand::CloseRoute { player: LEA, route: 99 }
        ),
        Err(Refusal::UnknownRoute)
    );
    assert_eq!(
        play(
            &mut world,
            &settings,
            0,
            TradeCommand::SetToll {
                player: LEA,
                world: place(1),
                percent: 99
            }
        ),
        Err(Refusal::TollTooHigh(50))
    );
}

#[test]
fn tolls_closing_and_freighters() {
    let (mut world, settings) = sample();
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::SetToll {
            player: LEA,
            world: place(1),
            percent: 20,
        },
    )
    .unwrap();
    assert_eq!(world.trade.toll(&Terms::new(&settings, GameMs(0)), place(1)), 20);
    let mine = open(&mut world, &settings, 1, 3, Good::Adamant);
    assert_eq!(
        play(
            &mut world,
            &settings,
            0,
            TradeCommand::CloseRoute {
                player: KALT,
                route: mine
            }
        ),
        Err(Refusal::NotYourRoute)
    );
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::CloseRoute {
            player: LEA,
            route: mine,
        },
    )
    .unwrap();
    assert_eq!(stock(&world, 1, Good::Adamant), 30_000, "the cargo comes back");
    assert_eq!(world.trade.free_freighters(LEA), 6);
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::BuildFreighter {
            player: LEA,
            world: place(1),
        },
    )
    .unwrap();
    assert_eq!(world.trade.free_freighters(LEA), 7);
    assert_eq!(stock(&world, 1, Good::Adamant), 27_000);
    for refusal in [
        Refusal::NoEscort,
        Refusal::FewFreighters { needed: 2, free: 1 },
        Refusal::TollTooHigh(50),
    ] {
        assert_ne!(refusal.to_string(), String::new());
    }
}

#[test]
fn a_new_universe_gets_its_pirate_areas_and_a_new_realm_its_freighters() {
    let settings = Settings::defaults();
    let mut world = World::default();
    world
        .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
        .unwrap();
    let per_galaxy = settings.value(Param::TradePirateAreasPerGalaxy, GameMs(0));
    let galaxies = settings.value(Param::UniverseGalaxies, GameMs(0));
    assert_eq!(i64::try_from(world.trade.areas.len()).unwrap(), per_galaxy * galaxies);
    assert!(
        world
            .trade
            .areas
            .values()
            .all(|area| (200..=700).contains(&area.pressure))
    );
    assert_eq!(world.trade.free_freighters(PlayerId(1)), 6);
    let mut again = World::default();
    again
        .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
        .unwrap();
    assert_eq!(again.trade.areas, world.trade.areas, "drawn from the seed");
    assert_eq!(share(1, 0), 0);
    assert_eq!(hours_between(GameMs(HOUR), GameMs(0)), 0);
}

#[test]
fn the_map_shows_the_areas_to_all_and_the_convoys_to_their_owner() {
    use super::marks::{CONVOY, FLOW, PIRATES, id_of, marks};
    use crate::chart::Kind;
    let (mut world, settings) = sample();
    let route = open(&mut world, &settings, 1, 3, Good::Promethium);
    let way = 1200 * settings.value(Param::TradeTravelMsPerUnit, GameMs(0));
    let half = way / 2;
    let seen = marks(&world, &settings, GameMs(half), Some(LEA));
    let of = |art: &str| -> Vec<_> {
        seen.iter()
            .filter(|object| object.kind == Kind::Mark(art.to_owned()))
            .collect()
    };
    let area = of(PIRATES)[0];
    assert_eq!((area.pos_x, area.pos_y, area.extent), (600, 0, 100));
    assert_eq!(area.radius, settings.value(Param::TradeMarkRadius, GameMs(0)));
    assert_eq!(id_of(&area.path, "piraten-"), Some(1));
    assert!(!area.owned, "Lea is not the patron");
    assert_eq!(area.parent.as_deref(), Some("1"));
    assert_eq!(area.orbit, 50, "the nest sits half the radius east");
    let convoy = of(CONVOY)[0];
    assert_eq!((convoy.pos_x, convoy.pos_y), (600, 0), "half way out");
    assert_eq!(convoy.path, format!("route-{route}"));
    let flow = of(FLOW)[0];
    assert_eq!(
        (flow.pos_x, flow.name.as_str()),
        (600, "Promethium: Aurelia nach Eisenfall")
    );
    let back = marks(&world, &settings, GameMs(way + way / 4), Some(LEA));
    world.advance(&settings, GameMs(way + way / 4));
    let back_now = marks(&world, &settings, GameMs(way + way / 4), Some(LEA));
    let convoy_back = back_now
        .iter()
        .find(|object| object.kind == Kind::Mark(CONVOY.to_owned()))
        .unwrap();
    assert_eq!(convoy_back.pos_x, 900, "a quarter of the way home");
    assert_eq!(back.len(), back_now.len());
    let kalt = marks(&world, &settings, GameMs(0), Some(KALT));
    assert_eq!(kalt.len(), 1, "only the area for Kaltmark");
    assert!(kalt[0].owned, "Kaltmark is the patron");
    assert_eq!(marks(&world, &settings, GameMs(0), None).len(), 1);
}

#[test]
fn a_flight_on_the_map_moves_and_turns_back_when_recalled() {
    use super::marks::marks;
    let (mut world, settings) = sample();
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::Ship {
            player: LEA,
            from: place(1),
            destination: place(2),
            good: Good::Tools,
            amount: 1000,
        },
    )
    .unwrap();
    let way = 600 * settings.value(Param::TradeTravelMsPerUnit, GameMs(0));
    let flight = |world: &World, moment: i64| {
        marks(world, &settings, GameMs(moment), Some(LEA))
            .into_iter()
            .find(|object| object.path.starts_with("flight-"))
            .unwrap()
    };
    assert_eq!(flight(&world, way / 2).pos_x, 300);
    let id = *world.trade.flights.keys().next().unwrap();
    play(
        &mut world,
        &settings,
        way / 2,
        TradeCommand::Recall {
            player: LEA,
            flight: id,
        },
    )
    .unwrap();
    assert_eq!(flight(&world, way / 2).pos_x, 300, "it turns where it stood");
    assert_eq!(flight(&world, way / 2 + way / 4).pos_x, 150, "on the way home");
    assert_eq!(flight(&world, way).pos_x, 0, "home");
}
