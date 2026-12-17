//! Which commands of a player reach the account of another player: the
//! contacts of the detection of multiple accounts (Kat/L-10, issue #13,
//! okf/features/account-watch.md). The server keeps a contact when such a
//! command is taken; a sweep reports two accounts with a contact and a
//! shared address.
//!
//! Counted, because the command reaches another realm directly:
//!
//! * `TradeCommand::Accept` of another player's offer at the Börse („Börsenhandel“),
//! * `TradeCommand::TakeFuture` of another player's future („Termingeschäft“),
//! * `TradeCommand::Borrow` from another realm as lender („Kredit“),
//! * `TradeCommand::OpenRoute` to a world of another realm („Handelsroute“),
//! * `FleetCommand::Launch` with `Mission::Assault` at a world of another
//!   realm („Angriff“),
//! * `GroundOrder::Land` on a world of another realm („Landung“),
//! * `friends::Order::Name` of another realm („Freundschaft“).
//!
//! Not counted: espionage (`IntelCommand`, owner's decision of #540), the
//! houses (`HouseCommand::Deal`/`Answer` reach houses led by the game, not
//! players), influence, guilds and missions (no single other realm), and
//! every command on an own world or an own offer.

#![allow(
    clippy::unwrap_used,
    clippy::unnecessary_wraps,
    reason = "test helpers fail loudly and build the expected value"
)]

use polis_core::contacts::{Contact, ContactKind, contact};
use polis_core::fleets::{FleetCommand, Mission};
use polis_core::ground::{ArmyId, GroundOrder};
use polis_core::intel::{self, IntelCommand};
use polis_core::trade::money::Deal;
use polis_core::trade::{Offer, Target, TradeCommand};
use polis_core::{Command, GameMs, Good, Place, PlayerId, Settings, World, friends};

const LEA: PlayerId = PlayerId(1);
const NOX: PlayerId = PlayerId(2);

/// Lea and Nox, each with a capital.
fn two() -> World {
    let settings = Settings::defaults();
    let mut world = World::default();
    for name in ["Lea", "Nox"] {
        world
            .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
            .unwrap();
    }
    world
}

fn capital(world: &World, player: PlayerId) -> Place {
    world.players[&player].capital.unwrap()
}

/// A world nobody holds.
fn free_world(world: &World) -> Place {
    *world
        .universe
        .planets
        .iter()
        .find(|(_, planet)| planet.owner.is_none())
        .unwrap()
        .0
}

fn reaches(from: PlayerId, to: PlayerId, kind: ContactKind) -> Option<Contact> {
    Some(Contact { from, to, kind })
}

fn offer_of(world: &mut World, owner: PlayerId) -> u32 {
    let place = capital(world, owner);
    world.trade.offers.insert(
        7,
        Offer {
            owner,
            world: place,
            give: Good::Adamant,
            give_amount: 100,
            take: Good::Psikristall,
            take_amount: 50,
            expires: GameMs(i64::MAX),
        },
    );
    7
}

fn future_of(world: &mut World, seller: PlayerId) -> u32 {
    let origin = capital(world, seller);
    world.trade.deals.insert(
        9,
        Deal {
            seller,
            origin,
            amount: 10,
            margin: 100,
            buyer: None,
            destination: None,
            price: 0,
            expires: GameMs(i64::MAX),
            delivery: None,
            named: false,
        },
    );
    9
}

#[test]
fn taking_an_offer_of_another_player_is_a_contact_with_them() {
    let mut world = two();
    let offer = offer_of(&mut world, NOX);
    let take = Command::Trade(TradeCommand::Accept {
        player: LEA,
        offer,
        world: capital(&world, LEA),
    });
    assert_eq!(contact(&world, &take), reaches(LEA, NOX, ContactKind::Trade));
}

#[test]
fn an_own_or_unknown_offer_is_no_contact() {
    let mut world = two();
    let offer = offer_of(&mut world, LEA);
    let own = Command::Trade(TradeCommand::Accept {
        player: LEA,
        offer,
        world: capital(&world, LEA),
    });
    assert_eq!(contact(&world, &own), None);
    let unknown = Command::Trade(TradeCommand::Accept {
        player: LEA,
        offer: 999,
        world: capital(&world, LEA),
    });
    assert_eq!(contact(&world, &unknown), None);
}

#[test]
fn taking_a_future_of_another_player_is_a_contact() {
    let mut world = two();
    let deal = future_of(&mut world, NOX);
    let take = Command::Trade(TradeCommand::TakeFuture {
        player: LEA,
        deal,
        world: capital(&world, LEA),
    });
    assert_eq!(contact(&world, &take), reaches(LEA, NOX, ContactKind::Future));
}

#[test]
fn borrowing_from_another_realm_is_a_contact_and_from_the_hanse_is_not() {
    let world = two();
    let borrow = |lender| {
        Command::Trade(TradeCommand::Borrow {
            player: LEA,
            world: capital(&world, LEA),
            amount: 100,
            lender,
        })
    };
    assert_eq!(
        contact(&world, &borrow(Some(NOX))),
        reaches(LEA, NOX, ContactKind::Credit)
    );
    assert_eq!(contact(&world, &borrow(None)), None);
    assert_eq!(contact(&world, &borrow(Some(LEA))), None);
}

#[test]
fn a_route_to_a_world_of_another_realm_is_a_contact() {
    let world = two();
    let route = |target| {
        Command::Trade(TradeCommand::OpenRoute {
            player: LEA,
            from: capital(&world, LEA),
            target: Target::World(target),
            good: Good::Adamant,
            cargo: 100,
        })
    };
    assert_eq!(
        contact(&world, &route(capital(&world, NOX))),
        reaches(LEA, NOX, ContactKind::Route)
    );
    assert_eq!(contact(&world, &route(free_world(&world))), None);
    assert_eq!(contact(&world, &route(capital(&world, LEA))), None);
}

#[test]
fn an_assault_on_a_world_of_another_realm_is_a_contact_and_stationing_is_not() {
    let world = two();
    let launch = |target, mission| {
        Command::Fleet(FleetCommand::Launch {
            player: LEA,
            fleet: 1,
            target,
            mission,
        })
    };
    assert_eq!(
        contact(&world, &launch(capital(&world, NOX), Mission::Assault)),
        reaches(LEA, NOX, ContactKind::Attack)
    );
    assert_eq!(contact(&world, &launch(capital(&world, LEA), Mission::Station)), None);
    assert_eq!(contact(&world, &launch(free_world(&world), Mission::Assault)), None);
}

#[test]
fn a_landing_on_a_world_of_another_realm_is_a_contact() {
    let world = two();
    let land = Command::Ground(GroundOrder::Land {
        player: LEA,
        army: ArmyId(1),
        target: capital(&world, NOX),
    });
    assert_eq!(contact(&world, &land), reaches(LEA, NOX, ContactKind::Landing));
}

#[test]
fn naming_another_realm_as_friend_is_a_contact() {
    let world = two();
    let name = Command::Friends(friends::Order::Name {
        player: NOX,
        other: LEA,
    });
    assert_eq!(contact(&world, &name), reaches(NOX, LEA, ContactKind::Friendship));
}

#[test]
fn espionage_is_no_contact() {
    let world = two();
    let spy = Command::Intel(IntelCommand::Send {
        player: LEA,
        target: intel::Target::World(capital(&world, NOX)),
    });
    assert_eq!(contact(&world, &spy), None);
    let chart = Command::Intel(IntelCommand::Send {
        player: LEA,
        target: intel::Target::Chart(capital(&world, NOX)),
    });
    assert_eq!(contact(&world, &chart), None);
}

#[test]
fn every_kind_has_its_german_name() {
    let names: Vec<&str> = [
        ContactKind::Trade,
        ContactKind::Future,
        ContactKind::Credit,
        ContactKind::Route,
        ContactKind::Attack,
        ContactKind::Landing,
        ContactKind::Friendship,
    ]
    .into_iter()
    .map(ContactKind::label)
    .collect();
    assert_eq!(
        names,
        [
            "Börsenhandel",
            "Termingeschäft",
            "Kredit",
            "Handelsroute",
            "Angriff",
            "Landung",
            "Freundschaft"
        ]
    );
}
