// The tests of the trading house (§91); compiled for tests only.
#[cfg(test)]
use polis_config::{GameMs, Param, Settings};

use super::firm::{self, Bent, Firm};
use super::hanse::{HanseCommand, HanseEvent};
use super::hanse_tests::hanse;
use super::tests::{KALT, LEA, place, sample, set_stock, stock};
use super::*;

fn choose(bent: Bent) -> HanseCommand {
    HanseCommand::Choose { player: LEA, bent }
}

#[test]
fn a_trading_house_is_founded_once_and_its_bent_is_locked() {
    let (mut world, settings) = sample();
    let cost = settings.value(Param::TradeFirmCostAdamant, GameMs(0));
    let lock = settings.value(Param::TradeFirmLockMs, GameMs(0));
    set_stock(&mut world, 1, Good::Adamant, cost - 1);
    assert!(matches!(
        hanse(&mut world, &settings, 0, choose(Bent::Carrier)),
        Err(Refusal::TooLittle { .. })
    ));
    assert_eq!(firm::firm(&world, LEA), None);
    set_stock(&mut world, 1, Good::Adamant, cost);
    let made = hanse(&mut world, &settings, 0, choose(Bent::Carrier)).unwrap();
    assert_eq!(
        made,
        HanseEvent::Chosen {
            player: LEA,
            bent: Bent::Carrier,
            founded: true
        }
    );
    assert_eq!(stock(&world, 1, Good::Adamant), 0);
    let found = firm::firm(&world, LEA).unwrap();
    assert_eq!(
        found,
        Firm {
            bent: Bent::Carrier,
            chosen: GameMs(0)
        }
    );
    assert_eq!(firm::free_at(&Terms::new(&settings, GameMs(0)), found), GameMs(lock));
    assert!(matches!(
        hanse(&mut world, &settings, 0, choose(Bent::Carrier)),
        Err(Refusal::NotAllowed(_))
    ));
    assert!(matches!(
        hanse(&mut world, &settings, lock - 1, choose(Bent::Lender)),
        Err(Refusal::NotAllowed(_))
    ));
    let changed = hanse(&mut world, &settings, lock, choose(Bent::Lender)).unwrap();
    assert_eq!(
        changed,
        HanseEvent::Chosen {
            player: LEA,
            bent: Bent::Lender,
            founded: false
        }
    );
    assert_eq!(firm::firm(&world, LEA).unwrap().chosen, GameMs(lock));
    // after the lock the same bent is still no change
    assert!(matches!(
        hanse(&mut world, &settings, 2 * lock, choose(Bent::Lender)),
        Err(Refusal::NotAllowed(_))
    ));
    assert!(stock(&world, 1, Good::Adamant) >= 0);
}

#[test]
fn a_carrier_needs_fewer_freighters() {
    let (mut world, settings) = sample();
    let terms = Terms::new(&settings, GameMs(0));
    let capacity = settings.value(Param::TradeFreighterCapacity, GameMs(0));
    let carried = scaled(capacity, settings.value(Param::TradeFirmCarrierPermille, GameMs(0)));
    assert_eq!(firm::freighters_for(&world, &terms, LEA, capacity), 1);
    assert_eq!(firm::freighters_for(&world, &terms, LEA, capacity + 1), 2);
    assert_eq!(firm::freighters_for(&world, &terms, LEA, 0), 0);
    assert_eq!(firm::freighters_for(&world, &terms, LEA, -1), 0);
    world.trade.hanse.firms.insert(
        LEA,
        Firm {
            bent: Bent::Lender,
            chosen: GameMs(0),
        },
    );
    assert_eq!(firm::freighters_for(&world, &terms, LEA, capacity + 1), 2);
    world.trade.hanse.firms.insert(
        LEA,
        Firm {
            bent: Bent::Carrier,
            chosen: GameMs(0),
        },
    );
    assert_eq!(firm::freighters_for(&world, &terms, LEA, carried), 1);
    assert_eq!(firm::freighters_for(&world, &terms, LEA, carried + 1), 2);
}

#[test]
fn every_bent_has_its_code_and_text() {
    for bent in Bent::ALL.iter().copied() {
        assert_eq!(Bent::from_code(bent.code()), Some(bent));
        assert_ne!(bent.text(), "");
    }
    assert_eq!(Bent::from_code("nichts"), None);
    assert_ne!(Bent::Carrier.label(), Bent::Lender.label());
    assert_ne!(Bent::Craft.label(), Bent::Lender.label());
    assert_ne!(Bent::Carrier.text(), Bent::Craft.text());
}

#[test]
fn a_house_of_craft_sells_made_goods_dearer() {
    let (mut world, settings) = sample();
    let terms = Terms::new(&settings, GameMs(0));
    let craft = settings.value(Param::TradeFirmCraftPermille, GameMs(0));
    assert_eq!(firm::sale_factor(&world, &terms, LEA, Good::Steel), 1000);
    let mut route = Route {
        owner: LEA,
        name: "Stahl".to_owned(),
        from: place(1),
        target: Target::World(place(3)),
        good: Good::Steel,
        load: 1000,
        freighters: 1,
        escorted: false,
        detour: false,
        insured: false,
        stage: Leg::Outbound {
            arrives: GameMs(0),
            cargo: 1000,
        },
        last: None,
    };
    let plain = routes::route_sale(&world, &terms, (None, &route), place(3), 1000);
    for bent in [Bent::Carrier, Bent::Craft] {
        world.trade.hanse.firms.insert(
            LEA,
            Firm {
                bent,
                chosen: GameMs(0),
            },
        );
        let expected = if bent == Bent::Craft { craft } else { 1000 };
        assert_eq!(firm::sale_factor(&world, &terms, LEA, Good::Steel), expected);
        assert_eq!(firm::sale_factor(&world, &terms, LEA, Good::Adamant), 1000);
        assert_eq!(firm::sale_factor(&world, &terms, KALT, Good::Steel), 1000);
    }
    let dear = routes::route_sale(&world, &terms, (None, &route), place(3), 1000);
    assert!(plain.0 > 0);
    assert_eq!(dear.0, scaled(plain.0, craft));
    assert_eq!((dear.1, dear.2), (plain.1, plain.2));
    route.good = Good::Adamant;
    let raw = routes::route_sale(&world, &terms, (None, &route), place(3), 1000);
    world.trade.hanse.firms.clear();
    assert_eq!(raw, routes::route_sale(&world, &terms, (None, &route), place(3), 1000));
}

fn lend(world: &mut World, settings: &Settings, lender: PlayerId, amount: i64) -> Result<Vec<crate::Event>, Refusal> {
    world.apply(
        settings,
        GameMs(0),
        &crate::world::Command::Trade(TradeCommand::Borrow {
            player: LEA,
            world: place(1),
            amount,
            lender: Some(lender),
        }),
    )
}

#[test]
fn a_house_of_lenders_gives_the_letter_and_gets_the_instalments() {
    let (mut world, settings) = sample();
    assert!(matches!(
        lend(&mut world, &settings, KALT, 500),
        Err(Refusal::Forbidden(_))
    ));
    world.trade.hanse.firms.insert(
        KALT,
        Firm {
            bent: Bent::Carrier,
            chosen: GameMs(0),
        },
    );
    assert!(matches!(
        lend(&mut world, &settings, KALT, 500),
        Err(Refusal::Forbidden(_))
    ));
    world.trade.hanse.firms.insert(
        LEA,
        Firm {
            bent: Bent::Lender,
            chosen: GameMs(0),
        },
    );
    assert!(matches!(
        lend(&mut world, &settings, LEA, 500),
        Err(Refusal::Forbidden(_))
    ));
    world.trade.hanse.firms.insert(
        KALT,
        Firm {
            bent: Bent::Lender,
            chosen: GameMs(0),
        },
    );
    set_stock(&mut world, 3, Good::Adamant, 499);
    assert!(matches!(
        lend(&mut world, &settings, KALT, 500),
        Err(Refusal::TooLittle { .. })
    ));
    assert!(!world.trade.credits.contains_key(&LEA));
    set_stock(&mut world, 3, Good::Adamant, 20_000);
    let lea = stock(&world, 1, Good::Adamant);
    lend(&mut world, &settings, KALT, 20_000).unwrap();
    assert_eq!(stock(&world, 3, Good::Adamant), 0);
    assert_eq!(stock(&world, 1, Good::Adamant), lea + 20_000);
    let letter = world.trade.credits[&LEA].clone();
    assert_eq!(letter.lender, Some(KALT));
    // the instalment goes to the lender, not to the Hanse
    let payment = money::next_payment(&letter);
    let lea = stock(&world, 1, Good::Adamant);
    money::settle(&mut world, &Terms::new(&settings, letter.payable));
    assert_eq!(stock(&world, 3, Good::Adamant), payment);
    assert_eq!(stock(&world, 1, Good::Adamant), lea - payment);
    // paying back goes to the lender too
    let paid = money::repay(&mut world, &Terms::new(&settings, letter.payable), LEA, 1000).unwrap();
    assert_eq!(paid, 1000);
    assert_eq!(stock(&world, 3, Good::Adamant), payment + 1000);
}

#[test]
fn a_letter_of_the_hanse_pays_nobody() {
    let (mut world, settings) = sample();
    world.trade.hanse.firms.insert(
        KALT,
        Firm {
            bent: Bent::Lender,
            chosen: GameMs(0),
        },
    );
    set_stock(&mut world, 3, Good::Adamant, 0);
    world
        .apply(
            &settings,
            GameMs(0),
            &crate::world::Command::Trade(TradeCommand::Borrow {
                player: LEA,
                world: place(1),
                amount: 1000,
                lender: None,
            }),
        )
        .unwrap();
    let letter = world.trade.credits[&LEA].clone();
    assert_eq!(letter.lender, None);
    money::settle(&mut world, &Terms::new(&settings, letter.payable));
    money::repay(&mut world, &Terms::new(&settings, letter.payable), LEA, 100).unwrap();
    assert_eq!(stock(&world, 3, Good::Adamant), 0);
}
