// The tests of the trade after „Silk & Silver“ (§91); compiled for tests only.
#[cfg(test)]
use polis_config::{GameMs, Param, Settings};

use super::hanse::{self, Effect, HanseCommand, HanseEvent};
use super::tests::{HOUR, KALT, LEA, freighters, place, play, sample, set_stock, stock};
use super::*;
use crate::economy::HomeWorld;
use crate::politics::Cause;
use crate::universe::{Planet, PlanetKind};
use crate::world::{EventKind, Player};

pub(super) const VOSS: PlayerId = PlayerId(3);

pub(super) fn second(system: u32) -> Place {
    Place {
        galaxy: 1,
        system,
        position: 2,
    }
}

/// The sample with a third realm, Voss, on a second world of 1:4.
pub(super) fn three() -> (World, Settings) {
    let (mut world, settings) = sample();
    let mut planet = Planet::unclaimed("Vossheim".to_owned(), PlanetKind::Normal, 0, 4);
    planet.owner = Some(VOSS);
    planet.stock = std::collections::BTreeMap::from([(Good::Adamant, 30_000), (Good::Promethium, 30_000)]);
    world.universe.planets.insert(second(4), planet);
    world.players.insert(
        VOSS,
        Player {
            name: "Voss".to_owned(),
            joined: GameMs(0),
            home: HomeWorld::founded(&settings, GameMs(0)),
            capital: Some(second(4)),
        },
    );
    world.trade.found(&Terms::new(&settings, GameMs(0)), VOSS);
    (world, settings)
}

pub(super) fn hanse(
    world: &mut World,
    settings: &Settings,
    moment: i64,
    command: HanseCommand,
) -> Result<HanseEvent, Refusal> {
    let events = play(world, settings, moment, TradeCommand::Hanse(command))?;
    match events.last().map(|event| &event.kind) {
        Some(EventKind::Trade(TradeEvent::Hanse(event))) => Ok(event.clone()),
        other => panic!("{other:?}"),
    }
}

pub(super) fn route(world: &mut World, settings: &Settings, player: PlayerId, from: Place, to: Place) -> u32 {
    let events = play(
        world,
        settings,
        0,
        TradeCommand::OpenRoute {
            player,
            from,
            target: Target::World(to),
            good: Good::Adamant,
            cargo: 4000,
        },
    )
    .unwrap();
    match &events[0].kind {
        EventKind::Trade(TradeEvent::RouteOpened { route, .. }) => *route,
        other => panic!("{other:?}"),
    }
}

pub(super) fn system(number: u32) -> SystemRef {
    SystemRef {
        galaxy: 1,
        system: number,
    }
}

#[test]
fn a_market_belongs_to_the_realm_with_most_worlds_and_has_one_toll() {
    let (mut world, settings) = three();
    let terms = Terms::new(&settings, GameMs(0));
    // 1:4 has Ferne of Kaltmark (first) and Vossheim: equal, the first wins
    assert_eq!(hanse::owner(&world, system(4)), Some(KALT));
    assert_eq!(hanse::seat(&world, system(4)), Some(place(4)));
    let mut more = Planet::unclaimed("Vossmark".to_owned(), PlanetKind::Normal, 0, 4);
    more.owner = Some(VOSS);
    world.universe.planets.insert(
        Place {
            galaxy: 1,
            system: 4,
            position: 3,
        },
        more,
    );
    assert_eq!(hanse::owner(&world, system(4)), Some(VOSS));
    assert_eq!(hanse::seat(&world, system(4)), Some(second(4)));
    assert_eq!(hanse::owner(&world, SystemRef { galaxy: 1, system: 9 }), None);
    assert_eq!(hanse::seat(&world, SystemRef { galaxy: 1, system: 9 }), None);
    // only the owner of the market sets its toll, and it holds for every world there
    let refused = play(
        &mut world,
        &settings,
        0,
        TradeCommand::SetToll {
            player: KALT,
            world: place(4),
            percent: 20,
        },
    );
    assert!(matches!(refused, Err(Refusal::NotAllowed(_))));
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::SetToll {
            player: VOSS,
            world: second(4),
            percent: 20,
        },
    )
    .unwrap();
    assert_eq!(world.trade.toll(&terms, place(4)), 20);
    assert_eq!(world.trade.toll(&terms, second(4)), 20);
}

#[test]
fn two_sellers_split_a_market_by_their_competitiveness() {
    let (mut world, settings) = three();
    let terms = Terms::new(&settings, GameMs(0));
    let base = settings.value(Param::TradeStandingBase, GameMs(0));
    // alone a seller has the whole market and the full price
    assert_eq!(hanse::market_share(&world, &terms, LEA, system(3), Good::Adamant), 1000);
    assert_eq!(hanse::price_factor(&world, &terms, LEA, system(3), Good::Adamant), 1000);
    route(&mut world, &settings, LEA, place(1), place(3));
    route(&mut world, &settings, VOSS, second(4), place(3));
    assert_eq!(hanse::sellers(&world, system(3), Good::Adamant), vec![LEA, VOSS]);
    assert_eq!(
        hanse::sellers(&world, system(3), Good::Promethium),
        Vec::<PlayerId>::new()
    );
    // equal strength: half each, full price each
    assert_eq!(hanse::market_share(&world, &terms, LEA, system(3), Good::Adamant), 500);
    assert_eq!(
        hanse::price_factor(&world, &terms, VOSS, system(3), Good::Adamant),
        1000
    );
    world
        .trade
        .hanse
        .expertise
        .entry(LEA)
        .or_default()
        .insert(Good::Adamant, base * 2);
    let strong = hanse::strength(&world, &terms, LEA, system(3), Good::Adamant);
    assert_eq!(
        strong,
        hanse::Strength {
            expertise: base * 2,
            post: 0,
            standing: base,
        }
    );
    assert_eq!(strong.total(), base * 3);
    assert_eq!(hanse::market_share(&world, &terms, LEA, system(3), Good::Adamant), 750);
    assert_eq!(hanse::market_share(&world, &terms, VOSS, system(3), Good::Adamant), 250);
    assert_eq!(hanse::price_factor(&world, &terms, LEA, system(3), Good::Adamant), 1000);
    assert_eq!(hanse::price_factor(&world, &terms, VOSS, system(3), Good::Adamant), 500);
    // an own world in the market is supply, not a seller
    route(&mut world, &settings, KALT, place(4), place(3));
    assert_eq!(hanse::sellers(&world, system(3), Good::Adamant), vec![LEA, VOSS]);
}

#[test]
fn nobody_strong_shares_equally() {
    let (mut world, mut settings) = three();
    settings.change(Param::TradeStandingBase, 0, GameMs(0), true).unwrap();
    let terms = Terms::new(&settings, GameMs(0));
    route(&mut world, &settings, LEA, place(1), place(3));
    route(&mut world, &settings, VOSS, second(4), place(3));
    assert_eq!(hanse::market_share(&world, &terms, LEA, system(3), Good::Adamant), 500);
    assert_eq!(hanse::market_share(&world, &terms, KALT, system(3), Good::Adamant), 333);
}

#[test]
fn a_weaker_seller_earns_less_and_gains_expertise() {
    let (mut world, mut settings) = three();
    settings
        .change(Param::TradeExpertisePerUnits, 1000, GameMs(0), true)
        .unwrap();
    let weak = route(&mut world, &settings, VOSS, second(4), place(3));
    let terms = Terms::new(&settings, GameMs(0));
    let alone = routes::expected_per_day(&world, &terms, &world.trade.routes[&weak], 4000);
    route(&mut world, &settings, LEA, place(1), place(3));
    world
        .trade
        .hanse
        .expertise
        .entry(LEA)
        .or_default()
        .insert(Good::Adamant, 9);
    let shared = routes::expected_per_day(&world, &terms, &world.trade.routes[&weak], 4000);
    assert!(shared < alone, "{shared} < {alone}");
    let length = distance(&world, system(4), system(3)).unwrap();
    let way = length * settings.value(Param::TradeTravelMsPerUnit, GameMs(0));
    world.advance(&settings, GameMs(way));
    let trip = world.trade.routes[&weak].last.clone().unwrap();
    assert!(!trip.barred);
    assert!(trip.earned > 0);
    assert_eq!(hanse::expertise(&world, VOSS, Good::Adamant), 4);
    assert_eq!(world.trade.hanse.practice[&VOSS][&Good::Adamant], 0);
}

#[test]
fn expertise_grows_in_steps_up_to_its_cap_and_stays_with_the_realm() {
    let (mut world, mut settings) = sample();
    settings
        .change(Param::TradeExpertisePerUnits, 100, GameMs(0), true)
        .unwrap();
    settings.change(Param::TradeExpertiseMax, 3, GameMs(0), true).unwrap();
    let terms = Terms::new(&settings, GameMs(0));
    hanse::practise(&mut world, &terms, LEA, Good::Adamant, 150);
    assert_eq!(hanse::expertise(&world, LEA, Good::Adamant), 1);
    assert_eq!(world.trade.hanse.practice[&LEA][&Good::Adamant], 50);
    hanse::practise(&mut world, &terms, LEA, Good::Adamant, -10);
    assert_eq!(world.trade.hanse.practice[&LEA][&Good::Adamant], 50);
    hanse::practise(&mut world, &terms, LEA, Good::Adamant, 1000);
    assert_eq!(hanse::expertise(&world, LEA, Good::Adamant), 3);
    assert_eq!(hanse::expertise(&world, KALT, Good::Adamant), 0);
    assert_eq!(hanse::expertise(&world, LEA, Good::Promethium), 0);
}

#[test]
fn an_exclusive_right_bars_the_others_and_their_cargo_comes_home() {
    let (mut world, settings) = three();
    let lea = route(&mut world, &settings, LEA, place(1), place(3));
    let voss = route(&mut world, &settings, VOSS, second(4), place(3));
    let grant = |holder| HanseCommand::Grant {
        player: KALT,
        market: system(3),
        good: Good::Adamant,
        holder,
    };
    let refused = hanse(
        &mut world,
        &settings,
        0,
        HanseCommand::Grant {
            player: LEA,
            market: system(3),
            good: Good::Adamant,
            holder: LEA,
        },
    );
    assert!(matches!(refused, Err(Refusal::NotAllowed(_))));
    assert!(matches!(
        hanse(
            &mut world,
            &settings,
            0,
            HanseCommand::Grant {
                player: KALT,
                market: system(3),
                good: Good::Adamant,
                holder: PlayerId(9),
            }
        ),
        Err(Refusal::UnknownPlayer)
    ));
    let granted = hanse(&mut world, &settings, 0, grant(LEA)).unwrap();
    assert_eq!(
        granted,
        HanseEvent::Granted {
            player: KALT,
            market: system(3),
            good: Good::Adamant,
            holder: LEA,
            monopoly: false,
        }
    );
    assert!(matches!(
        hanse(&mut world, &settings, 0, grant(VOSS)),
        Err(Refusal::NotAllowed(_))
    ));
    let terms = Terms::new(&settings, GameMs(0));
    assert!(hanse::may_sell(&world, &terms, LEA, system(3), Good::Adamant));
    assert!(!hanse::may_sell(&world, &terms, VOSS, system(3), Good::Adamant));
    assert!(hanse::may_sell(&world, &terms, VOSS, system(3), Good::Promethium));
    let before = stock(&world, 4, Good::Adamant);
    let vossheim = world.universe.planets[&second(4)].stock_of(Good::Adamant);
    let lea_way = 1200 * settings.value(Param::TradeTravelMsPerUnit, GameMs(0));
    world.advance(&settings, GameMs(lea_way));
    assert!(world.trade.routes[&lea].last.clone().unwrap().earned > 0);
    let distance = distance(&world, system(4), system(3)).unwrap();
    let way = distance * settings.value(Param::TradeTravelMsPerUnit, GameMs(0));
    world.advance(&settings, GameMs(way));
    let trip = world.trade.routes[&voss].last.clone().unwrap();
    assert!(trip.barred);
    assert_eq!((trip.earned, trip.toll), (0, 0));
    assert!(matches!(
        world.trade.routes[&voss].stage,
        Leg::Inbound {
            returned: 4000,
            proceeds: 0,
            ..
        }
    ));
    world.advance(&settings, GameMs(2 * way));
    // home again: the cargo is back and loaded anew
    assert_eq!(world.universe.planets[&second(4)].stock_of(Good::Adamant), vossheim);
    assert_eq!(stock(&world, 4, Good::Adamant), before);
    // the right runs out
    let term = settings.value(Param::TradeRightMs, GameMs(0));
    let late = Terms::new(&settings, GameMs(term));
    assert!(hanse::right(&world, &late, system(3), Good::Adamant).is_none());
    assert!(
        hanse::right(
            &world,
            &Terms::new(&settings, GameMs(term - 1)),
            system(3),
            Good::Adamant
        )
        .is_some()
    );
    hanse::tidy(&mut world, &late);
    assert_eq!(world.trade.hanse.rights, Vec::new());
}

#[test]
fn a_monopoly_stirs_the_foreign_worlds_once() {
    let (mut world, mut settings) = three();
    settings
        .change(Param::TradeMonopolyMarkets, 2, GameMs(0), true)
        .unwrap();
    let terms = Terms::new(&settings, GameMs(0));
    let grant = |market| HanseCommand::Grant {
        player: KALT,
        market,
        good: Good::Adamant,
        holder: KALT,
    };
    hanse(&mut world, &settings, 0, grant(system(3))).unwrap();
    assert!(!hanse::monopoly(&world, &terms, KALT, Good::Adamant));
    let made = hanse(&mut world, &settings, 0, grant(system(4))).unwrap();
    assert!(matches!(made, HanseEvent::Granted { monopoly: true, .. }));
    assert!(hanse::monopoly(&world, &terms, KALT, Good::Adamant));
    assert!(!hanse::monopoly(&world, &terms, KALT, Good::Promethium));
    assert_eq!(
        hanse::held(&world, &terms, KALT, Good::Adamant),
        vec![system(3), system(4)]
    );
    assert_eq!(hanse::touched(&world, &terms, KALT, Good::Adamant), vec![second(4)]);
    let weight = settings.value(Param::TradeMonopolyUnrest, GameMs(0));
    let memories = &world.politics.worlds[&second(4)].memories;
    assert_eq!(memories.len(), 1);
    assert_eq!((memories[0].cause, memories[0].weight), (Cause::Monopoly, -weight));
    assert!(!world.politics.worlds.contains_key(&place(4)));
    assert_eq!(world.trade.hanse.stirred, vec![(KALT, Good::Adamant)]);
    // a third right does not stir again
    let mut more = Planet::unclaimed("Rand".to_owned(), PlanetKind::Normal, 0, 4);
    more.owner = Some(KALT);
    world.universe.planets.insert(second(3), more);
    hanse(
        &mut world,
        &settings,
        0,
        HanseCommand::Grant {
            player: LEA,
            market: system(1),
            good: Good::Adamant,
            holder: KALT,
        },
    )
    .unwrap();
    assert_eq!(world.politics.worlds[&second(4)].memories.len(), 1);
    // when the rights end, the stir is forgotten
    let term = settings.value(Param::TradeRightMs, GameMs(0));
    let last = Terms::new(&settings, GameMs(term - 1));
    assert_eq!(hanse::held(&world, &last, KALT, Good::Adamant).len(), 3);
    hanse::tidy(&mut world, &last);
    assert_eq!(world.trade.hanse.stirred, vec![(KALT, Good::Adamant)]);
    let over = Terms::new(&settings, GameMs(term));
    assert_eq!(hanse::held(&world, &over, KALT, Good::Adamant), Vec::new());
    hanse::tidy(&mut world, &over);
    assert_eq!(world.trade.hanse.stirred, Vec::new());
    assert_eq!(world.trade.hanse.rights, Vec::new());
}

#[test]
fn a_trading_post_costs_once_and_does_one_of_three() {
    let (mut world, settings) = three();
    let terms = Terms::new(&settings, GameMs(0));
    let cost = settings.value(Param::TradePostCostAdamant, GameMs(0));
    let build = |market, effect| HanseCommand::BuildPost {
        player: LEA,
        market,
        effect,
    };
    assert!(matches!(
        hanse(&mut world, &settings, 0, build(system(1), Effect::Price)),
        Err(Refusal::NotAllowed(_))
    ));
    assert!(matches!(
        hanse(
            &mut world,
            &settings,
            0,
            build(SystemRef { galaxy: 1, system: 9 }, Effect::Price)
        ),
        Err(Refusal::NotAllowed(_))
    ));
    set_stock(&mut world, 1, Good::Adamant, cost - 1);
    assert!(matches!(
        hanse(&mut world, &settings, 0, build(system(3), Effect::Price)),
        Err(Refusal::TooLittle { .. })
    ));
    set_stock(&mut world, 1, Good::Adamant, cost + 5);
    hanse(&mut world, &settings, 0, build(system(3), Effect::Price)).unwrap();
    assert_eq!(stock(&world, 1, Good::Adamant), 5);
    assert!(matches!(
        hanse(&mut world, &settings, 0, build(system(3), Effect::Standing)),
        Err(Refusal::NotAllowed(_))
    ));
    let posted = hanse::post(&world, LEA, system(3)).unwrap();
    assert_eq!(posted.effect, Effect::Price);
    assert!(hanse::post(&world, KALT, system(3)).is_none());
    let price = settings.value(Param::TradePostPricePermille, GameMs(0));
    assert_eq!(
        hanse::price_factor(&world, &terms, LEA, system(3), Good::Adamant),
        price
    );
    assert_eq!(
        hanse::strength(&world, &terms, LEA, system(3), Good::Adamant).post,
        settings.value(Param::TradePostCompetitiveness, GameMs(0))
    );
    // a post for standing adds standing, one for supply feeds a fleet
    set_stock(&mut world, 1, Good::Adamant, cost);
    let base = settings.value(Param::TradeStandingBase, GameMs(0));
    hanse(&mut world, &settings, 0, build(system(4), Effect::Standing)).unwrap();
    assert_eq!(stock(&world, 1, Good::Adamant), 0);
    let raised = base + settings.value(Param::TradePostStanding, GameMs(0));
    assert_eq!(hanse::standing(&world, &terms, LEA, system(4)), raised);
    assert_eq!(
        hanse::strength(&world, &terms, LEA, system(4), Good::Adamant).total(),
        settings.value(Param::TradePostCompetitiveness, GameMs(0)) + raised
    );
    assert_eq!(hanse::price_factor(&world, &terms, LEA, system(4), Good::Adamant), 1000);
    assert_eq!(hanse::standing(&world, &terms, LEA, system(3)), base);
    register(
        &mut world,
        "geschwader",
        Consumer {
            owner: LEA,
            name: "Geschwader".to_owned(),
            system: system(4),
            need: 1,
            store: 0,
            counted: GameMs(0),
        },
    );
    assert!(!supplied(&world, "geschwader"));
    let mut posts = world.trade.hanse.posts.clone();
    posts[1].effect = Effect::Supply;
    world.trade.hanse.posts = posts;
    assert!(supplied(&world, "geschwader"));
    assert!(!supplied(&world, "nichts"));
    for effect in Effect::ALL.iter().copied() {
        assert_eq!(Effect::from_code(effect.code()), Some(effect));
    }
    assert_eq!(Effect::from_code("nichts"), None);
    assert_ne!(Effect::Price.label(), Effect::Standing.label());
    assert_ne!(Effect::Supply.label(), Effect::Standing.label());
}

#[test]
fn a_commission_pays_in_advance_pays_no_toll_and_its_breach_costs() {
    let (mut world, settings) = three();
    let terms = Terms::new(&settings, GameMs(0));
    assert!(matches!(
        hanse(
            &mut world,
            &settings,
            0,
            HanseCommand::Offer {
                player: KALT,
                destination: place(3),
                good: Good::Adamant,
                cargo: 0,
            }
        ),
        Err(Refusal::NothingToCarry)
    ));
    let offered = hanse(
        &mut world,
        &settings,
        0,
        HanseCommand::Offer {
            player: KALT,
            destination: place(3),
            good: Good::Adamant,
            cargo: 4000,
        },
    )
    .unwrap();
    let HanseEvent::Offered { commission, .. } = offered else {
        panic!("{offered:?}");
    };
    let advance = scaled(
        terms.worth_of(Good::Adamant, 4000),
        settings.value(Param::TradeCommissionAdvancePermille, GameMs(0)),
    );
    assert!(advance > 0);
    assert_eq!(world.trade.hanse.commissions[&commission].advance, advance);
    let take = |player, from| HanseCommand::Take {
        player,
        commission,
        from,
    };
    assert!(matches!(
        hanse(&mut world, &settings, 0, take(KALT, place(3))),
        Err(Refusal::NotAllowed(_))
    ));
    assert!(matches!(
        hanse(
            &mut world,
            &settings,
            0,
            HanseCommand::Take {
                player: LEA,
                commission: 99,
                from: place(1),
            }
        ),
        Err(Refusal::NotAllowed(_))
    ));
    let lea_before = stock(&world, 1, Good::Adamant);
    set_stock(&mut world, 3, Good::Adamant, advance);
    let taken = hanse(&mut world, &settings, 0, take(LEA, place(1))).unwrap();
    let HanseEvent::Taken { route, .. } = taken else {
        panic!("{taken:?}");
    };
    assert_eq!(stock(&world, 1, Good::Adamant), lea_before - 4000 + advance);
    assert_eq!(stock(&world, 3, Good::Adamant), 0);
    assert!(world.trade.routes[&route].name.starts_with("Auftrag nach"));
    assert!(matches!(
        hanse(&mut world, &settings, 0, take(VOSS, second(4))),
        Err(Refusal::NotAllowed(_))
    ));
    let (found, _) = hanse::commission_of(&world, &terms, route).unwrap();
    assert_eq!(found, commission);
    // no toll on the commission
    let way = 1200 * settings.value(Param::TradeTravelMsPerUnit, GameMs(0));
    world.advance(&settings, GameMs(way));
    let trip = world.trade.routes[&route].last.clone().unwrap();
    assert_eq!(trip.toll, 0);
    assert!(trip.earned > 0);
    breaking(&mut world, &settings, (commission, route), (advance, way));
}

#[test]
fn a_commission_runs_out_and_needs_an_issuer_who_can_pay() {
    let (mut world, settings) = three();
    let offered = hanse(
        &mut world,
        &settings,
        0,
        HanseCommand::Offer {
            player: KALT,
            destination: place(3),
            good: Good::Adamant,
            cargo: 4000,
        },
    )
    .unwrap();
    let HanseEvent::Offered { commission, .. } = offered else {
        panic!("{offered:?}");
    };
    set_stock(&mut world, 3, Good::Adamant, 1);
    let lea_before = stock(&world, 1, Good::Adamant);
    assert!(matches!(
        hanse(
            &mut world,
            &settings,
            0,
            HanseCommand::Take {
                player: LEA,
                commission,
                from: place(1),
            }
        ),
        Err(Refusal::TooLittle { .. })
    ));
    // the route opened for it is closed again and the cargo is back
    assert_eq!(world.trade.routes.len(), 0);
    assert_eq!(stock(&world, 1, Good::Adamant), lea_before);
    set_stock(&mut world, 3, Good::Adamant, 1_000_000);
    let taken = hanse(
        &mut world,
        &settings,
        0,
        HanseCommand::Take {
            player: LEA,
            commission,
            from: place(1),
        },
    )
    .unwrap();
    let HanseEvent::Taken { route, .. } = taken else {
        panic!("{taken:?}");
    };
    let term = settings.value(Param::TradeCommissionMs, GameMs(0));
    let open = Terms::new(&settings, GameMs(term - 1));
    let over = Terms::new(&settings, GameMs(term));
    assert!(hanse::commission_of(&world, &open, route).is_some());
    assert!(hanse::commission_of(&world, &over, route).is_none());
    hanse::tidy(&mut world, &open);
    assert_eq!(world.trade.hanse.commissions.len(), 1);
    hanse::tidy(&mut world, &over);
    assert_eq!(world.trade.hanse.commissions.len(), 0);
    // after the term the route stays as a route of its own
    assert!(world.trade.routes.contains_key(&route));
}

#[test]
fn the_supply_comes_before_a_profit_route() {
    let (mut world, settings) = sample();
    set_stock(&mut world, 1, Good::Adamant, 10_000);
    let profit = route(&mut world, &settings, LEA, place(1), place(3));
    let own = route(&mut world, &settings, LEA, place(1), place(2));
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::SetMinimum {
            player: LEA,
            good: Good::Adamant,
            amount: 3000,
        },
    )
    .unwrap();
    set_stock(&mut world, 1, Good::Adamant, 5000);
    let found = world.trade.routes[&profit].clone();
    assert_eq!(routes::loadable(&world, &found), 2000);
    assert!(routes::waits_for_supply(&world, &found));
    let home = world.trade.routes[&own].clone();
    assert_eq!(routes::loadable(&world, &home), 4000);
    assert!(!routes::waits_for_supply(&world, &home));
    set_stock(&mut world, 1, Good::Adamant, 1000);
    assert_eq!(routes::loadable(&world, &world.trade.routes[&profit].clone()), 0);
    set_stock(&mut world, 1, Good::Adamant, 9000);
    assert_eq!(routes::loadable(&world, &world.trade.routes[&profit].clone()), 4000);
    assert!(!routes::waits_for_supply(&world, &world.trade.routes[&profit].clone()));
    // without a minimum a short stock is no wait for supply
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::SetMinimum {
            player: LEA,
            good: Good::Adamant,
            amount: 0,
        },
    )
    .unwrap();
    set_stock(&mut world, 1, Good::Adamant, 1000);
    assert_eq!(routes::loadable(&world, &world.trade.routes[&profit].clone()), 1000);
    assert!(!routes::waits_for_supply(&world, &world.trade.routes[&profit].clone()));
    let _ = (HOUR, freighters as fn(&mut World, PlayerId, i64));
}

#[test]
fn closing_a_plain_route_puts_back_what_it_carries() {
    let (mut world, settings) = three();
    let lea = route(&mut world, &settings, LEA, place(1), place(3));
    let voss = route(&mut world, &settings, VOSS, second(4), place(3));
    hanse(
        &mut world,
        &settings,
        0,
        HanseCommand::Grant {
            player: KALT,
            market: system(3),
            good: Good::Adamant,
            holder: LEA,
        },
    )
    .unwrap();
    let distance = distance(&world, system(4), system(3)).unwrap();
    let way = distance * settings.value(Param::TradeTravelMsPerUnit, GameMs(0));
    world.advance(&settings, GameMs(way));
    let vossheim = world.universe.planets[&second(4)].stock_of(Good::Adamant);
    play(
        &mut world,
        &settings,
        way,
        TradeCommand::CloseRoute {
            player: VOSS,
            route: voss,
        },
    )
    .unwrap();
    assert_eq!(
        world.universe.planets[&second(4)].stock_of(Good::Adamant),
        vossheim + 4000
    );
    let aurelia = stock(&world, 1, Good::Adamant);
    play(
        &mut world,
        &settings,
        way,
        TradeCommand::CloseRoute {
            player: LEA,
            route: lea,
        },
    )
    .unwrap();
    assert!(stock(&world, 1, Good::Adamant) > aurelia);
}

/// Breaking a commission: the advance goes back, a breach costs standing
/// everywhere.
fn breaking(world: &mut World, settings: &Settings, (commission, route): (u32, u32), (advance, way): (i64, i64)) {
    let world = &mut *world;
    // breaking: the advance goes back, a breach costs standing everywhere
    assert!(matches!(
        hanse(
            world,
            settings,
            way,
            HanseCommand::Break {
                player: VOSS,
                commission,
            }
        ),
        Err(Refusal::NotAllowed(_))
    ));
    let base = settings.value(Param::TradeStandingBase, GameMs(0));
    let kalt_now = stock(world, 3, Good::Adamant);
    let events = play(world, settings, way, TradeCommand::CloseRoute { player: LEA, route }).unwrap();
    assert!(matches!(
        events[0].kind,
        EventKind::Trade(TradeEvent::Hanse(HanseEvent::Broken { .. }))
    ));
    assert!(!world.trade.routes.contains_key(&route));
    assert_eq!(world.trade.hanse.commissions.len(), 0);
    assert_eq!(stock(world, 3, Good::Adamant), kalt_now + advance);
    assert_eq!(world.trade.hanse.breaches[&LEA], 1);
    let later = Terms::new(settings, GameMs(way));
    assert_eq!(
        hanse::standing(world, &later, LEA, system(4)),
        (base - settings.value(Param::TradeStandingBreach, GameMs(0))).max(0)
    );
    assert!(matches!(
        hanse(
            world,
            settings,
            way,
            HanseCommand::Break {
                player: LEA,
                commission,
            }
        ),
        Err(Refusal::NotAllowed(_))
    ));
}
