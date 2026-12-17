//! Which commands of a player reach the account of another player: the
//! contacts of the detection of multiple accounts (Kat/L-10,
//! okf/features/account-watch.md). The server keeps a contact when such a
//! command is taken; a sweep reports two accounts with a contact and a shared
//! address. Espionage, houses, influence, guilds and missions are no contact,
//! and neither is anything on an own world, an own offer or a free world.

use crate::fleets::{FleetCommand, Mission};
use crate::ground::GroundOrder;
use crate::trade::{Target, TradeCommand};
use crate::{Command, Place, PlayerId, World, friends};

/// How one realm reached another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactKind {
    /// A take of an offer at the Börse.
    Trade,
    /// A take of a future.
    Future,
    /// A loan from another realm.
    Credit,
    /// A route to a world of another realm.
    Route,
    /// An assault on a world of another realm.
    Attack,
    /// A landing on a world of another realm.
    Landing,
    /// A friend named.
    Friendship,
}

impl ContactKind {
    /// The name the admin reads.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            ContactKind::Trade => "Börsenhandel",
            ContactKind::Future => "Termingeschäft",
            ContactKind::Credit => "Kredit",
            ContactKind::Route => "Handelsroute",
            ContactKind::Attack => "Angriff",
            ContactKind::Landing => "Landung",
            ContactKind::Friendship => "Freundschaft",
        }
    }
}

/// A command of one realm that reaches another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contact {
    /// Who acted.
    pub from: PlayerId,
    /// Whom it reached.
    pub to: PlayerId,
    /// How.
    pub kind: ContactKind,
}

/// The realm that holds `place`, if any.
fn holder(world: &World, place: Place) -> Option<PlayerId> {
    world.universe.planets.get(&place)?.owner
}

/// The contact `command` makes when it is taken in `world` (before it
/// applies), `None` for every command that reaches no other realm.
#[must_use]
pub fn contact(world: &World, command: &Command) -> Option<Contact> {
    let (from, to, kind) = match command {
        Command::Trade(trade) => trade_contact(world, trade)?,
        Command::Fleet(FleetCommand::Launch {
            player,
            target,
            mission: Mission::Assault,
            ..
        }) => (*player, holder(world, *target)?, ContactKind::Attack),
        Command::Ground(GroundOrder::Land { player, target, .. }) => {
            (*player, holder(world, *target)?, ContactKind::Landing)
        }
        Command::Friends(friends::Order::Name { player, other }) => (*player, *other, ContactKind::Friendship),
        _ => return None,
    };
    (from != to).then_some(Contact { from, to, kind })
}

fn trade_contact(world: &World, command: &TradeCommand) -> Option<(PlayerId, PlayerId, ContactKind)> {
    Some(match command {
        TradeCommand::Accept { player, offer, .. } => {
            (*player, world.trade.offers.get(offer)?.owner, ContactKind::Trade)
        }
        TradeCommand::TakeFuture { player, deal, .. } => {
            (*player, world.trade.deals.get(deal)?.seller, ContactKind::Future)
        }
        TradeCommand::Borrow {
            player,
            lender: Some(lender),
            ..
        } => (*player, *lender, ContactKind::Credit),
        TradeCommand::OpenRoute {
            player,
            target: Target::World(target),
            ..
        } => (*player, holder(world, *target)?, ContactKind::Route),
        _ => return None,
    })
}
