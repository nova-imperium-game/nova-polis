// The tests of letters of credit and futures on Richtquarz (part of the
// tests of trade, compiled for tests only).

#[cfg(test)]
use super::*;
use crate::ordal::Holder;
use crate::trade::money::{self, Credit};

const WEEK: i64 = 7 * 24 * HOUR;

fn value(settings: &Settings, param: Param) -> i64 {
    settings.value(param, GameMs(0))
}

fn borrow(world: &mut World, settings: &Settings, moment: i64, amount: i64) -> Result<Vec<crate::Event>, Refusal> {
    play(
        world,
        settings,
        moment,
        TradeCommand::Borrow {
            player: LEA,
            world: place(1),
            amount,
            lender: None,
        },
    )
}

fn credit(world: &World) -> Credit {
    world.trade.credits[&LEA].clone()
}

#[test]
fn a_letter_of_credit_pays_out_and_is_paid_back_in_instalments() {
    let (mut world, settings) = sample();
    let before = stock(&world, 1, Good::Adamant);
    let events = borrow(&mut world, &settings, 0, 20_000).unwrap();
    let interest = value(&settings, Param::TradeCreditInterestPermille);
    assert!(matches!(
        &events[0].kind,
        EventKind::Trade(TradeEvent::Borrowed { player: LEA, amount: 20_000, interest: found }) if *found == interest
    ));
    assert_eq!(stock(&world, 1, Good::Adamant), before + 20_000);
    let instalments = value(&settings, Param::TradeCreditInstalments);
    let period = value(&settings, Param::TradeCreditPeriodMs);
    let first = credit(&world);
    assert_eq!(first.debt, 20_000);
    assert_eq!(first.instalment, 20_000 / instalments);
    assert_eq!(first.payable, GameMs(period));
    assert_eq!(
        money::next_payment(&first),
        20_000 / instalments + 20_000 * interest / 1000
    );
    // one more letter is refused while one runs
    assert!(matches!(
        borrow(&mut world, &settings, 0, 10),
        Err(Refusal::Forbidden(_))
    ));
    // just before the due moment nothing is taken
    world.advance(&settings, GameMs(period - 1));
    assert_eq!(credit(&world).debt, 20_000);
    world.advance(&settings, GameMs(period));
    let after_one = credit(&world);
    assert_eq!(after_one.debt, 20_000 - 20_000 / instalments);
    assert_eq!(after_one.payable, GameMs(period + period));
    assert_eq!(after_one.overdue, 0);
    // at the end the letter is gone and the realm paid principal plus interest
    world.advance(&settings, GameMs(period * instalments));
    assert!(!world.trade.credits.contains_key(&LEA));
    let paid_interest: i64 = (0..instalments)
        .map(|done| (20_000 - done * (20_000 / instalments)) * interest / 1000)
        .sum();
    assert_eq!(stock(&world, 1, Good::Adamant), before - paid_interest);
    assert_eq!(world.trade.ledger(LEA).missed, 0);
    assert!(!money::embargoed(&world, LEA));
}

#[test]
fn a_letter_is_capped_by_the_limit_and_the_store() {
    let (mut world, settings) = sample();
    let highest = value(&settings, Param::TradeCreditMax);
    assert!(matches!(
        borrow(&mut world, &settings, 0, highest + 1),
        Err(Refusal::Forbidden(_))
    ));
    assert!(matches!(
        borrow(&mut world, &settings, 0, 0),
        Err(Refusal::NothingToCarry)
    ));
    // a full store takes nothing more
    let room = world.universe.planets[&place(1)].store(Good::Adamant, &Rates::valid_at(&settings, GameMs(0)));
    set_stock(&mut world, 1, Good::Adamant, room - 10);
    assert!(matches!(
        borrow(&mut world, &settings, 0, 11),
        Err(Refusal::Forbidden(_))
    ));
    borrow(&mut world, &settings, 0, 10).unwrap();
    assert_eq!(stock(&world, 1, Good::Adamant), room);
    // a world of someone else is refused
    let foreign = play(
        &mut world,
        &settings,
        0,
        TradeCommand::Borrow {
            player: KALT,
            world: place(1),
            amount: 10,
            lender: None,
        },
    );
    assert!(matches!(foreign, Err(Refusal::NotYours)));
}

#[test]
fn a_missed_instalment_costs_a_penalty_and_brings_the_embargo() {
    let (mut world, settings) = sample();
    borrow(&mut world, &settings, 0, 20_000).unwrap();
    let period = value(&settings, Param::TradeCreditPeriodMs);
    let due = money::next_payment(&credit(&world));
    // only 100 Adamant are left on the world when the instalment is due
    set_stock(&mut world, 1, Good::Adamant, 100);
    world.advance(&settings, GameMs(period));
    let missed = due - 100;
    let penalty = missed * value(&settings, Param::TradeCreditPenaltyPermille) / 1000;
    assert_eq!(stock(&world, 1, Good::Adamant), 0);
    assert_eq!(credit(&world).overdue, missed + penalty);
    assert_eq!(world.trade.ledger(LEA).missed, 1);
    assert!(money::embargoed(&world, LEA));
    // the Börse and routes to foreign markets are closed, own routes are not
    let exchange = play(
        &mut world,
        &settings,
        period,
        TradeCommand::Exchange {
            player: LEA,
            world: place(1),
            give: Good::Promethium,
            take: Good::Adamant,
            amount: 100,
        },
    );
    assert!(matches!(exchange, Err(Refusal::Forbidden(_))));
    let post = play(
        &mut world,
        &settings,
        period,
        TradeCommand::Post {
            player: LEA,
            world: place(1),
            give: Good::Promethium,
            give_amount: 100,
            take: Good::Adamant,
            take_amount: 100,
        },
    );
    assert!(matches!(post, Err(Refusal::Forbidden(_))));
    let foreign = play(
        &mut world,
        &settings,
        period,
        TradeCommand::OpenRoute {
            player: LEA,
            from: place(1),
            target: Target::World(place(3)),
            good: Good::Promethium,
            cargo: 1000,
        },
    );
    assert!(matches!(foreign, Err(Refusal::Forbidden(_))));
    let own = play(
        &mut world,
        &settings,
        period,
        TradeCommand::OpenRoute {
            player: LEA,
            from: place(1),
            target: Target::World(place(2)),
            good: Good::Promethium,
            cargo: 1000,
        },
    );
    assert!(own.is_ok());
    // a repayment pays the overdue part first and ends the embargo
    set_stock(&mut world, 1, Good::Adamant, 50_000);
    let overdue = credit(&world).overdue;
    let debt = credit(&world).debt;
    let events = play(
        &mut world,
        &settings,
        period,
        TradeCommand::Repay {
            player: LEA,
            amount: overdue + 10,
        },
    )
    .unwrap();
    assert!(matches!(
        &events[0].kind,
        EventKind::Trade(TradeEvent::Repaid { player: LEA, amount: found, .. }) if *found == overdue + 10
    ));
    assert_eq!(credit(&world).overdue, 0);
    assert_eq!(credit(&world).debt, debt - 10);
    assert!(!money::embargoed(&world, LEA));
    assert_eq!(stock(&world, 1, Good::Adamant), 50_000 - overdue - 10);
}

#[test]
fn a_repayment_pays_what_lies_there_and_closes_a_paid_letter() {
    let (mut world, settings) = sample();
    let repay = |world: &mut World, amount| play(world, &settings, 0, TradeCommand::Repay { player: LEA, amount });
    // nothing to repay without a letter
    assert!(matches!(repay(&mut world, 10), Err(Refusal::Forbidden(_))));
    borrow(&mut world, &settings, 0, 20_000).unwrap();
    assert!(matches!(repay(&mut world, 0), Err(Refusal::NothingToCarry)));
    // only what lies on the world is paid
    set_stock(&mut world, 1, Good::Adamant, 500);
    repay(&mut world, 800).unwrap();
    assert_eq!(credit(&world).debt, 19_500);
    assert_eq!(stock(&world, 1, Good::Adamant), 0);
    assert!(matches!(repay(&mut world, 10), Err(Refusal::TooLittle { .. })));
    // more than the debt pays the debt only and ends the letter
    set_stock(&mut world, 1, Good::Adamant, 30_000);
    repay(&mut world, 25_000).unwrap();
    assert_eq!(stock(&world, 1, Good::Adamant), 30_000 - 19_500);
    assert!(!world.trade.credits.contains_key(&LEA));
    assert_eq!(money::next_due(&world), None);
}

#[test]
fn a_lost_world_pays_no_letter_with_the_conquerors_adamant() {
    let (mut world, settings) = sample();
    borrow(&mut world, &settings, 0, 20_000).unwrap();
    // Aurelia falls to Kaltmark, who fills its store
    world.universe.planets.get_mut(&place(1)).unwrap().owner = Some(KALT);
    set_stock(&mut world, 1, Good::Adamant, 40_000);
    let repay = play(
        &mut world,
        &settings,
        0,
        TradeCommand::Repay {
            player: LEA,
            amount: 10_000,
        },
    );
    assert!(matches!(repay, Err(Refusal::NotYours)));
    assert_eq!(stock(&world, 1, Good::Adamant), 40_000);
    // the instalment takes nothing from the conqueror and counts as missed
    let period = value(&settings, Param::TradeCreditPeriodMs);
    world.advance(&settings, GameMs(period));
    assert_eq!(stock(&world, 1, Good::Adamant), 40_000);
    assert!(credit(&world).overdue > 0);
    assert_eq!(world.trade.ledger(LEA).missed, 1);
}

#[test]
fn the_interest_follows_the_payments_and_the_mood() {
    let (mut world, settings) = sample();
    let base = value(&settings, Param::TradeCreditInterestPermille);
    let terms = Terms::new(&settings, GameMs(0));
    assert_eq!(money::interest(&world, &terms, LEA), base);
    world.trade.realms.get_mut(&LEA).unwrap().missed = 2;
    let per_missed = value(&settings, Param::TradeCreditMissedPermille);
    assert_eq!(money::interest(&world, &terms, LEA), base + 2 * per_missed);
    // the mean mood of the own worlds (politics, read through the houses)
    let moods: Vec<i64> = [place(1), place(2)]
        .iter()
        .map(|own| crate::houses::mood(&world, &settings, GameMs(0), *own))
        .collect();
    let mood = moods.iter().sum::<i64>() / 2;
    let mut gloomy = Settings::defaults();
    gloomy
        .change(Param::TradeCreditMoodLow, mood + 1, GameMs(0), false)
        .unwrap();
    let terms = Terms::new(&gloomy, GameMs(0));
    let surcharge = value(&gloomy, Param::TradeCreditMoodPermille);
    assert_eq!(money::interest(&world, &terms, LEA), base + 2 * per_missed + surcharge);
    gloomy
        .change(Param::TradeCreditMoodLow, mood, GameMs(0), false)
        .unwrap();
    let terms = Terms::new(&gloomy, GameMs(0));
    assert_eq!(money::interest(&world, &terms, LEA), base + 2 * per_missed);
}

#[test]
fn under_embargo_a_foreign_market_buys_nothing_and_the_cargo_comes_back() {
    let (mut world, settings) = sample();
    world.trade.areas.clear();
    let route = open(&mut world, &settings, 1, 3, Good::Promethium);
    let left = stock(&world, 1, Good::Promethium);
    let adamant = stock(&world, 1, Good::Adamant);
    world.trade.credits.insert(
        LEA,
        Credit {
            world: place(1),
            debt: 0,
            instalment: 0,
            interest: 0,
            overdue: 500,
            payable: GameMs(0),
            lender: None,
        },
    );
    let Leg::Outbound { arrives, cargo } = world.trade.routes[&route].stage else {
        panic!("outbound");
    };
    world.advance(&settings, arrives);
    let trip = world.trade.routes[&route].last.clone().unwrap();
    assert_eq!(trip.earned, 0);
    assert_eq!(trip.toll, 0);
    assert_eq!(trip.unsold, cargo);
    let Leg::Inbound {
        returns,
        proceeds,
        returned: unsold,
    } = world.trade.routes[&route].stage
    else {
        panic!("inbound");
    };
    assert_eq!((proceeds, unsold), (0, cargo));
    // home again it unloads the cargo and loads it again for the next trip
    world.advance(&settings, returns);
    assert_eq!(stock(&world, 1, Good::Promethium), left);
    assert_eq!(stock(&world, 1, Good::Adamant), adamant);
    // a closed route brings the unsold cargo back too
    let Leg::Outbound { arrives: again, .. } = world.trade.routes[&route].stage else {
        panic!("outbound");
    };
    world.advance(&settings, again);
    let Leg::Inbound { returned: unsold, .. } = world.trade.routes[&route].stage else {
        panic!("inbound");
    };
    assert!(unsold > 0);
    let before = stock(&world, 1, Good::Promethium);
    play(
        &mut world,
        &settings,
        again.0,
        TradeCommand::CloseRoute { player: LEA, route },
    )
    .unwrap();
    assert_eq!(stock(&world, 1, Good::Promethium), before + unsold);
}

fn offer(world: &mut World, settings: &Settings, moment: i64, amount: i64) -> u32 {
    let events = play(
        world,
        settings,
        moment,
        TradeCommand::OfferFuture {
            player: LEA,
            world: place(1),
            amount,
        },
    )
    .unwrap();
    events
        .iter()
        .find_map(|event| match &event.kind {
            EventKind::Trade(TradeEvent::FutureOffered { deal, .. }) => Some(*deal),
            _ => None,
        })
        .unwrap()
}

fn take(world: &mut World, settings: &Settings, moment: i64, deal: u32) -> Result<Vec<crate::Event>, Refusal> {
    play(
        world,
        settings,
        moment,
        TradeCommand::TakeFuture {
            player: KALT,
            deal,
            world: place(3),
        },
    )
}

#[test]
fn a_future_delivers_richtquarz_at_the_price_of_the_day() {
    let (mut world, settings) = sample();
    let spot = crate::ordal::spot_price(&world, &settings, GameMs(0));
    let margin = spot * value(&settings, Param::TradeFutureMarginPermille) / 1000;
    let deal = offer(&mut world, &settings, 0, 1);
    assert_eq!(stock(&world, 1, Good::Adamant), 30_000 - margin);
    assert_eq!(world.trade.deals[&deal].margin, margin);
    let events = take(&mut world, &settings, HOUR, deal).unwrap();
    assert!(matches!(
        &events[0].kind,
        EventKind::Trade(TradeEvent::FutureTaken { player: KALT, price, named: false, .. }) if *price == spot
    ));
    assert_eq!(stock(&world, 3, Good::Adamant), 30_000 - spot);
    let term = value(&settings, Param::TradeFutureTermMs);
    assert_eq!(world.trade.deals[&deal].delivery, Some(GameMs(HOUR + term)));
    // Lea mined in the meantime
    world.ordal.stock.insert(LEA, 1500);
    world.advance(&settings, GameMs(HOUR + term - 1));
    assert!(world.trade.deals.contains_key(&deal));
    world.advance(&settings, GameMs(HOUR + term));
    assert!(!world.trade.deals.contains_key(&deal));
    assert_eq!(world.ordal.stock[&LEA], 500);
    assert_eq!(world.ordal.stock[&KALT], 1000);
    assert_eq!(stock(&world, 1, Good::Adamant), 30_000 + spot);
}

#[test]
fn a_future_that_is_not_delivered_pays_the_buyer_back_and_the_margin_is_lost() {
    let (mut world, settings) = sample();
    let spot = crate::ordal::spot_price(&world, &settings, GameMs(0));
    let margin = spot * value(&settings, Param::TradeFutureMarginPermille) / 1000;
    let deal = offer(&mut world, &settings, 0, 1);
    take(&mut world, &settings, 0, deal).unwrap();
    world.ordal.stock.insert(LEA, 999);
    world.advance(&settings, GameMs(value(&settings, Param::TradeFutureTermMs)));
    assert!(!world.trade.deals.contains_key(&deal));
    assert_eq!(world.ordal.stock[&LEA], 999);
    assert_eq!(world.ordal.stock.get(&KALT), None);
    assert_eq!(stock(&world, 3, Good::Adamant), 30_000);
    assert_eq!(stock(&world, 1, Good::Adamant), 30_000 - margin);
}

#[test]
fn a_lost_world_pays_no_future_to_the_conqueror() {
    let (mut world, settings) = sample();
    let spot = crate::ordal::spot_price(&world, &settings, GameMs(0));
    let deal = offer(&mut world, &settings, 0, 1);
    take(&mut world, &settings, 0, deal).unwrap();
    world.ordal.stock.insert(LEA, 1500);
    // Aurelia falls to Kaltmark; Lea's capital is now Kestrel
    world.universe.planets.get_mut(&place(1)).unwrap().owner = Some(KALT);
    world.players.get_mut(&LEA).unwrap().capital = Some(place(2));
    let aurelia = stock(&world, 1, Good::Adamant);
    let kestrel = stock(&world, 2, Good::Adamant);
    world.advance(&settings, GameMs(value(&settings, Param::TradeFutureTermMs)));
    assert!(!world.trade.deals.contains_key(&deal));
    assert_eq!(stock(&world, 1, Good::Adamant), aurelia);
    assert!(stock(&world, 2, Good::Adamant) > kestrel);
    assert!(stock(&world, 2, Good::Adamant) <= kestrel + spot + deal_margin(&settings, spot));
}

#[test]
fn a_realm_without_its_worlds_gets_nothing_of_a_withdrawn_future() {
    let (mut world, settings) = sample();
    let deal = offer(&mut world, &settings, 0, 1);
    // Kaltmark takes Aurelia, Lea's capital and the world of the offer
    world.universe.planets.get_mut(&place(1)).unwrap().owner = Some(KALT);
    let aurelia = stock(&world, 1, Good::Adamant);
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::WithdrawFuture { player: LEA, deal },
    )
    .unwrap();
    assert!(!world.trade.deals.contains_key(&deal));
    assert_eq!(stock(&world, 1, Good::Adamant), aurelia);
}

fn deal_margin(settings: &Settings, spot: i64) -> i64 {
    spot * value(settings, Param::TradeFutureMarginPermille) / 1000
}

#[test]
fn the_herold_names_a_deal_of_the_holder_of_ordal() {
    let (mut world, settings) = sample();
    world.ordal.holder = Holder::Realm(LEA);
    let deal = offer(&mut world, &settings, 0, 1);
    let events = take(&mut world, &settings, 0, deal).unwrap();
    assert!(matches!(
        &events[0].kind,
        EventKind::Trade(TradeEvent::FutureTaken { named: true, .. })
    ));
    assert!(world.trade.deals[&deal].named);
    assert_eq!(money::named(&world).count(), 1);
    // a buyer who holds Ordal is named as well
    let (mut world, settings) = sample();
    world.ordal.holder = Holder::Realm(KALT);
    let deal = offer(&mut world, &settings, 0, 1);
    take(&mut world, &settings, 0, deal).unwrap();
    assert!(world.trade.deals[&deal].named);
    // the Schürferbund is no realm
    let (mut world, settings) = sample();
    world.ordal.holder = Holder::Bund;
    let deal = offer(&mut world, &settings, 0, 1);
    take(&mut world, &settings, 0, deal).unwrap();
    assert!(!world.trade.deals[&deal].named);
    assert_eq!(money::named(&world).count(), 0);
}

#[test]
fn a_future_offer_runs_out_is_withdrawn_or_refused() {
    let (mut world, settings) = sample();
    let deal = offer(&mut world, &settings, 0, 1);
    // nobody takes his own deal; a world of someone else does not pay
    let own = play(
        &mut world,
        &settings,
        0,
        TradeCommand::TakeFuture {
            player: LEA,
            deal,
            world: place(1),
        },
    );
    assert!(matches!(own, Err(Refusal::OwnOffer)));
    let foreign = play(
        &mut world,
        &settings,
        0,
        TradeCommand::TakeFuture {
            player: KALT,
            deal,
            world: place(1),
        },
    );
    assert!(matches!(foreign, Err(Refusal::NotYours)));
    // too little Adamant to pay
    set_stock(&mut world, 3, Good::Adamant, 10);
    assert!(matches!(
        take(&mut world, &settings, 0, deal),
        Err(Refusal::TooLittle { .. })
    ));
    assert!(matches!(take(&mut world, &settings, 0, 99), Err(Refusal::UnknownOffer)));
    // the offer runs out and the margin comes back
    let expires = world.trade.deals[&deal].expires;
    assert_eq!(expires, GameMs(value(&settings, Param::TradeOfferMs)));
    world.advance(&settings, GameMs(expires.0 - 1));
    assert!(world.trade.deals.contains_key(&deal));
    world.advance(&settings, expires);
    assert!(!world.trade.deals.contains_key(&deal));
    assert_eq!(stock(&world, 1, Good::Adamant), 30_000);
    // withdrawn: the margin comes back; nobody else withdraws it, a taken
    // deal cannot be withdrawn
    let second = offer(&mut world, &settings, expires.0, 1);
    let withdraw = |world: &mut World, player, deal| {
        play(
            world,
            &settings,
            expires.0,
            TradeCommand::WithdrawFuture { player, deal },
        )
    };
    assert!(matches!(withdraw(&mut world, KALT, second), Err(Refusal::NotYourOffer)));
    withdraw(&mut world, LEA, second).unwrap();
    assert_eq!(stock(&world, 1, Good::Adamant), 30_000);
    assert!(matches!(withdraw(&mut world, LEA, second), Err(Refusal::UnknownOffer)));
    let third = offer(&mut world, &settings, expires.0, 1);
    set_stock(&mut world, 3, Good::Adamant, 30_000);
    take(&mut world, &settings, expires.0, third).unwrap();
    assert!(matches!(withdraw(&mut world, LEA, third), Err(Refusal::Forbidden(_))));
    // nothing, too little for the margin, and an embargo are refused
    let nothing = play(
        &mut world,
        &settings,
        expires.0,
        TradeCommand::OfferFuture {
            player: LEA,
            world: place(1),
            amount: 0,
        },
    );
    assert!(matches!(nothing, Err(Refusal::NothingToCarry)));
    set_stock(&mut world, 1, Good::Adamant, 10);
    let poor = play(
        &mut world,
        &settings,
        expires.0,
        TradeCommand::OfferFuture {
            player: LEA,
            world: place(1),
            amount: 1,
        },
    );
    assert!(matches!(poor, Err(Refusal::TooLittle { .. })));
}

#[test]
fn an_embargo_closes_the_futures_too() {
    let (mut world, settings) = sample();
    let deal = offer(&mut world, &settings, 0, 1);
    world.trade.credits.insert(
        KALT,
        Credit {
            world: place(3),
            debt: 0,
            instalment: 0,
            interest: 0,
            overdue: 1,
            payable: GameMs(0),
            lender: None,
        },
    );
    assert!(matches!(
        take(&mut world, &settings, 0, deal),
        Err(Refusal::Forbidden(_))
    ));
    world.trade.credits.insert(
        LEA,
        Credit {
            world: place(1),
            debt: 0,
            instalment: 0,
            interest: 0,
            overdue: 1,
            payable: GameMs(0),
            lender: None,
        },
    );
    let embargoed = play(
        &mut world,
        &settings,
        0,
        TradeCommand::OfferFuture {
            player: LEA,
            world: place(1),
            amount: 1,
        },
    );
    assert!(matches!(embargoed, Err(Refusal::Forbidden(_))));
}

#[test]
fn credits_and_deals_settle_the_same_in_small_steps_and_in_one_jump() {
    let (mut world, settings) = sample();
    borrow(&mut world, &settings, 0, 20_000).unwrap();
    let deal = offer(&mut world, &settings, 0, 1);
    take(&mut world, &settings, 0, deal).unwrap();
    world.ordal.stock.insert(LEA, 1000);
    let mut stepped = world.clone();
    let end = 5 * WEEK;
    let mut moment = 0;
    while moment < end {
        moment += HOUR;
        stepped.advance(&settings, GameMs(moment));
    }
    world.advance(&settings, GameMs(end));
    assert_eq!(world, stepped);
    assert!(world.trade.credits.is_empty() && world.trade.deals.is_empty());
}

#[test]
fn next_due_names_the_instalment_the_expiry_and_the_delivery() {
    let (mut world, settings) = sample();
    assert_eq!(money::next_due(&world), None);
    let deal = offer(&mut world, &settings, 0, 1);
    assert_eq!(money::next_due(&world), Some(world.trade.deals[&deal].expires));
    take(&mut world, &settings, 0, deal).unwrap();
    let delivery = world.trade.deals[&deal].delivery.unwrap();
    assert_eq!(money::next_due(&world), Some(delivery));
    borrow(&mut world, &settings, 0, 20_000).unwrap();
    let period = value(&settings, Param::TradeCreditPeriodMs);
    assert_eq!(money::next_due(&world), Some(GameMs(period.min(delivery.0))));
    // a letter that is only overdue keeps its rhythm and takes nothing more
    let mut overdue = credit(&world);
    overdue.debt = 0;
    overdue.overdue = 5;
    world.trade.credits.insert(LEA, overdue);
    world.trade.deals.clear();
    assert_eq!(money::next_due(&world), Some(GameMs(period)));
    let before = stock(&world, 1, Good::Adamant);
    world.advance(&settings, GameMs(period));
    assert_eq!(credit(&world).overdue, 5);
    assert_eq!(credit(&world).payable, GameMs(period + period));
    assert_eq!(stock(&world, 1, Good::Adamant), before);
    // paying part of the overdue part keeps the letter, the rest ends it
    let repay = |world: &mut World, amount| {
        play(world, &settings, period, TradeCommand::Repay { player: LEA, amount }).unwrap()
    };
    let events = repay(&mut world, 2);
    assert!(matches!(
        &events.last().unwrap().kind,
        EventKind::Trade(TradeEvent::Repaid {
            amount: 2,
            settled: false,
            ..
        })
    ));
    assert_eq!(credit(&world).overdue, 3);
    let events = repay(&mut world, 3);
    assert!(matches!(
        &events.last().unwrap().kind,
        EventKind::Trade(TradeEvent::Repaid {
            amount: 3,
            settled: true,
            ..
        })
    ));
    assert_eq!(money::next_due(&world), None);
}

#[test]
fn exactly_enough_adamant_pays_the_margin_and_the_price() {
    let (mut world, settings) = sample();
    let spot = crate::ordal::spot_price(&world, &settings, GameMs(0));
    let margin = spot * value(&settings, Param::TradeFutureMarginPermille) / 1000;
    set_stock(&mut world, 1, Good::Adamant, margin);
    let deal = offer(&mut world, &settings, 0, 1);
    assert_eq!(stock(&world, 1, Good::Adamant), 0);
    set_stock(&mut world, 3, Good::Adamant, spot);
    take(&mut world, &settings, 0, deal).unwrap();
    assert_eq!(stock(&world, 3, Good::Adamant), 0);
}
