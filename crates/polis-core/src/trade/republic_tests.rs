// The tests of a republic world in trade (§91, O70): a lower toll for its
// routes, a cheaper trading post in its market; compiled for tests only.
#[cfg(test)]
use polis_config::{GameMs, Param};

use super::hanse::{self, Effect, HanseCommand};
use super::hanse_tests::{hanse, route, system, three};
use super::routes::{republic_toll, route_sale};
use super::tests::{KALT, LEA, place, set_stock, stock};
use super::*;
use crate::politics::Form;

fn republic(world: &mut World, at: Place) {
    world.politics.make_mut().worlds.entry(at).or_default().form = Form::Republic;
}

#[test]
fn a_route_of_a_republic_world_pays_less_toll() {
    let (mut world, settings) = three();
    let terms = Terms::new(&settings, GameMs(0));
    let id = route(&mut world, &settings, LEA, place(1), place(3));
    let opened = world.trade.routes[&id].clone();
    let amount = opened.load;
    let (revenue, toll, levy) = route_sale(&world, &terms, (None, &opened), place(3), amount);
    assert!(toll > 0, "a foreign market takes a toll");
    assert_eq!(republic_toll(&world, &terms, place(1)), crate::universe::PER_MILLE);
    republic(&mut world, place(1));
    let share = settings.value(Param::TradeRepublicTollPermille, GameMs(0));
    assert_eq!(republic_toll(&world, &terms, place(1)), share);
    let (after, lower, fee) = route_sale(&world, &terms, (None, &opened), place(3), amount);
    assert_eq!((after, fee), (revenue, levy), "only the toll changes");
    assert_eq!(lower, scaled(toll, share));
    assert!(lower < toll);
    republic(&mut world, place(3));
    assert_eq!(
        route_sale(&world, &terms, (None, &opened), place(3), amount).1,
        lower,
        "the market being a republic does not matter for the toll"
    );
}

#[test]
fn a_trading_post_in_the_market_of_a_republic_costs_less() {
    let (mut world, settings) = three();
    let terms = Terms::new(&settings, GameMs(0));
    let full = settings.value(Param::TradePostCostAdamant, GameMs(0));
    assert_eq!(hanse::post_cost(&world, &terms, PlayerId(1), system(3)), full);
    assert_eq!(hanse::seat(&world, system(3)), Some(place(3)));
    republic(&mut world, place(3));
    let share = settings.value(Param::TradeRepublicPostCostPermille, GameMs(0));
    let cheaper = scaled(full, share);
    assert!(cheaper < full);
    assert_eq!(hanse::post_cost(&world, &terms, PlayerId(1), system(3)), cheaper);
    assert_eq!(
        hanse::post_cost(&world, &terms, PlayerId(1), system(4)),
        full,
        "another market"
    );
    set_stock(&mut world, 1, Good::Adamant, cheaper);
    hanse(
        &mut world,
        &settings,
        0,
        HanseCommand::BuildPost {
            player: LEA,
            market: system(3),
            effect: Effect::Price,
        },
    )
    .unwrap();
    assert_eq!(stock(&world, 1, Good::Adamant), 0);
    assert!(hanse::post(&world, LEA, system(3)).is_some());
    assert_eq!(hanse::owner(&world, system(3)), Some(KALT));
}
