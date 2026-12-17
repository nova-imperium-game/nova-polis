//! The commands of trade and the events they cause.

use polis_config::{GameMs, Param};

use super::hanse::{self, HanseCommand, HanseEvent};
use super::{Errand, Target, Terms, exchange, load, money, raid, routes};
use crate::universe::{Good, Place};
use crate::world::{PlayerId, Refusal, World};

/// What a player asks of trade.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TradeCommand {
    /// Opens a route from an own world.
    OpenRoute {
        /// Who.
        player: PlayerId,
        /// The own world it loads at.
        from: Place,
        /// Where it goes.
        target: Target,
        /// The good.
        good: Good,
        /// The cargo of one trip.
        cargo: i64,
    },
    /// Closes a route; its freighters are free at once.
    CloseRoute {
        /// Who.
        player: PlayerId,
        /// Which.
        route: u32,
    },
    /// Puts an escort ship on a route or takes it off.
    Escort {
        /// Who.
        player: PlayerId,
        /// Which.
        route: u32,
        /// On or off.
        active: bool,
    },
    /// Lets a route fly around the pirate areas, or straight again.
    Detour {
        /// Who.
        player: PlayerId,
        /// Which.
        route: u32,
        /// On or off.
        active: bool,
    },
    /// Insures a route with the Hanse, or ends the insurance.
    Insure {
        /// Who.
        player: PlayerId,
        /// Which.
        route: u32,
        /// On or off.
        active: bool,
    },
    /// Sets the toll of the market on an own world.
    SetToll {
        /// Who.
        player: PlayerId,
        /// Where.
        world: Place,
        /// The toll in %.
        percent: i64,
    },
    /// Sends goods once from one own world to another.
    Ship {
        /// Who.
        player: PlayerId,
        /// From.
        from: Place,
        /// To.
        destination: Place,
        /// The good.
        good: Good,
        /// How much.
        amount: i64,
    },
    /// Calls a flight back.
    Recall {
        /// Who.
        player: PlayerId,
        /// Which.
        flight: u32,
    },
    /// Exchanges at the Kurs of the Hanse.
    Exchange {
        /// Who.
        player: PlayerId,
        /// The world that pays and receives.
        world: Place,
        /// What is given.
        give: Good,
        /// What is wanted.
        take: Good,
        /// How much is given.
        amount: i64,
    },
    /// Puts up an offer at the Börse.
    Post {
        /// Who.
        player: PlayerId,
        /// The world the goods lie on.
        world: Place,
        /// What is given.
        give: Good,
        /// How much.
        give_amount: i64,
        /// What is wanted.
        take: Good,
        /// How much.
        take_amount: i64,
    },
    /// Takes an offer of someone else.
    Accept {
        /// Who.
        player: PlayerId,
        /// Which.
        offer: u32,
        /// The world that pays and receives.
        world: Place,
    },
    /// Withdraws an own offer.
    Withdraw {
        /// Who.
        player: PlayerId,
        /// Which.
        offer: u32,
    },
    /// Builds a freighter on an own world.
    BuildFreighter {
        /// Who.
        player: PlayerId,
        /// Where.
        world: Place,
    },
    /// Raids a pirate nest with the idle fighters of the realm.
    RaidNest {
        /// Who.
        player: PlayerId,
        /// Which area.
        area: u32,
    },
    /// Rights, posts and commissions (§91).
    Hanse(HanseCommand),
    /// Sets the minimum stock of a good that the automatic supply keeps on
    /// every own world; zero switches it off.
    SetMinimum {
        /// Who.
        player: PlayerId,
        /// The good.
        good: Good,
        /// The minimum.
        amount: i64,
    },
    /// Borrows Adamant from the Hanse onto an own world (a letter of credit).
    Borrow {
        /// Who.
        player: PlayerId,
        /// The world that gets it and pays the instalments.
        world: Place,
        /// How much.
        amount: i64,
        /// A realm with a trading house of the bent Kreditgeber that lends
        /// instead of the Hanse (§91).
        #[serde(default)]
        lender: Option<PlayerId>,
    },
    /// Pays back a letter of credit: the overdue part first.
    Repay {
        /// Who.
        player: PlayerId,
        /// How much at most.
        amount: i64,
    },
    /// Offers Richtquarz for delivery after the term (a future).
    OfferFuture {
        /// Who.
        player: PlayerId,
        /// The world that sets the margin aside and gets the price.
        world: Place,
        /// Units of Richtquarz.
        amount: i64,
    },
    /// Takes a future of someone else at the price of the day.
    TakeFuture {
        /// Who.
        player: PlayerId,
        /// Which.
        deal: u32,
        /// The world that pays.
        world: Place,
    },
    /// Withdraws an own future nobody took.
    WithdrawFuture {
        /// Who.
        player: PlayerId,
        /// Which.
        deal: u32,
    },
}

/// What happened in trade by a command.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TradeEvent {
    /// Something of rights, posts or commissions (§91).
    Hanse(HanseEvent),
    /// A pirate nest was raided; the area is gone.
    NestRaided {
        /// Who.
        player: PlayerId,
        /// The area that was.
        area: u32,
        /// The realm that held its hand over it.
        patron: Option<PlayerId>,
    },
    /// A route was opened.
    RouteOpened {
        /// Who.
        player: PlayerId,
        /// Its number.
        route: u32,
        /// Its name.
        name: String,
        /// The good.
        good: Good,
        /// The cargo of one trip.
        cargo: i64,
    },
    /// A route was closed.
    RouteClosed {
        /// Who.
        player: PlayerId,
        /// Its number.
        route: u32,
    },
    /// An escort, detour or insurance of a route was switched.
    RouteChanged {
        /// Who.
        player: PlayerId,
        /// Its number.
        route: u32,
        /// `escort`, `detour` or `insurance`.
        what: String,
        /// On or off.
        active: bool,
    },
    /// The toll of a market was set.
    TollSet {
        /// Who.
        player: PlayerId,
        /// Where.
        world: Place,
        /// The toll in %.
        percent: i64,
    },
    /// Goods left on a flight.
    Shipped {
        /// Who.
        player: PlayerId,
        /// The flight.
        flight: u32,
        /// The good.
        good: Good,
        /// How much.
        amount: i64,
        /// When it arrives.
        arrives: GameMs,
    },
    /// A flight turned home.
    Recalled {
        /// Who.
        player: PlayerId,
        /// The flight.
        flight: u32,
        /// When it is home.
        arrives: GameMs,
    },
    /// Goods were exchanged at the Kurs of the Hanse.
    Exchanged {
        /// Who.
        player: PlayerId,
        /// What was given.
        give: Good,
        /// How much.
        gave: i64,
        /// What comes.
        take: Good,
        /// How much.
        received: i64,
    },
    /// An offer was put up.
    OfferPosted {
        /// Who.
        player: PlayerId,
        /// Its number.
        offer: u32,
    },
    /// An offer was taken.
    OfferTaken {
        /// Who took it.
        player: PlayerId,
        /// Its number.
        offer: u32,
        /// Who had offered.
        offerer: PlayerId,
    },
    /// An offer was withdrawn.
    OfferWithdrawn {
        /// Who.
        player: PlayerId,
        /// Its number.
        offer: u32,
    },
    /// A freighter was built.
    FreighterBuilt {
        /// Who.
        player: PlayerId,
        /// Where.
        world: Place,
        /// The Adamant it cost.
        cost: i64,
    },
    /// A minimum stock was set.
    MinimumSet {
        /// Who.
        player: PlayerId,
        /// The good.
        good: Good,
        /// The minimum.
        amount: i64,
    },
    /// A letter of credit was given.
    Borrowed {
        /// Who.
        player: PlayerId,
        /// How much.
        amount: i64,
        /// Its interest per instalment (‰).
        interest: i64,
    },
    /// A letter of credit was paid on.
    Repaid {
        /// Who.
        player: PlayerId,
        /// How much.
        amount: i64,
        /// Whether the letter is paid in full.
        settled: bool,
    },
    /// A future on Richtquarz was offered.
    FutureOffered {
        /// Who.
        player: PlayerId,
        /// Its number.
        deal: u32,
        /// Units.
        amount: i64,
    },
    /// A future was taken.
    FutureTaken {
        /// Who took it.
        player: PlayerId,
        /// Its number.
        deal: u32,
        /// The price per unit.
        price: i64,
        /// Whether the Herold names it.
        named: bool,
    },
    /// A future was withdrawn.
    FutureWithdrawn {
        /// Who.
        player: PlayerId,
        /// Its number.
        deal: u32,
    },
}

impl TradeCommand {
    /// The system of the game the command belongs to: escort, detour and
    /// freighters against the pirates, the minimum stock to the supply, the
    /// rest to trade.
    #[must_use]
    pub fn system(&self) -> crate::System {
        match self {
            TradeCommand::Escort { .. }
            | TradeCommand::Detour { .. }
            | TradeCommand::RaidNest { .. }
            | TradeCommand::BuildFreighter { .. } => crate::System::Pirates,
            TradeCommand::SetMinimum { .. } => crate::System::Supply,
            _ => crate::System::Trade,
        }
    }
}

impl TradeEvent {
    /// The player who caused it.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            TradeEvent::NestRaided { player, .. }
            | TradeEvent::RouteOpened { player, .. }
            | TradeEvent::RouteClosed { player, .. }
            | TradeEvent::RouteChanged { player, .. }
            | TradeEvent::TollSet { player, .. }
            | TradeEvent::Shipped { player, .. }
            | TradeEvent::Recalled { player, .. }
            | TradeEvent::Exchanged { player, .. }
            | TradeEvent::OfferPosted { player, .. }
            | TradeEvent::OfferTaken { player, .. }
            | TradeEvent::OfferWithdrawn { player, .. }
            | TradeEvent::FreighterBuilt { player, .. }
            | TradeEvent::MinimumSet { player, .. }
            | TradeEvent::Borrowed { player, .. }
            | TradeEvent::Repaid { player, .. }
            | TradeEvent::FutureOffered { player, .. }
            | TradeEvent::FutureTaken { player, .. }
            | TradeEvent::FutureWithdrawn { player, .. } => *player,
            TradeEvent::Hanse(event) => event.player(),
        }
    }
}

fn own_route(world: &World, player: PlayerId, route: u32) -> Result<(), Refusal> {
    let found = world.trade.routes.get(&route).ok_or(Refusal::UnknownRoute)?;
    if found.owner == player {
        Ok(())
    } else {
        Err(Refusal::NotYourRoute)
    }
}

/// Applies a command of trade.
///
/// # Errors
///
/// Refuses what the rules of trade do not allow.
pub fn apply(world: &mut World, terms: &Terms<'_>, command: &TradeCommand) -> Result<Vec<TradeEvent>, Refusal> {
    let event = match command {
        TradeCommand::Hanse(asked) => TradeEvent::Hanse(hanse::apply(world, terms, asked)?),
        TradeCommand::OpenRoute {
            player,
            from,
            target,
            good,
            cargo,
        } => {
            let route = routes::open(world, terms, *player, *from, target.clone(), *good, *cargo)?;
            let name = world
                .trade
                .routes
                .get(&route)
                .map_or_else(String::new, |found| found.name.clone());
            TradeEvent::RouteOpened {
                player: *player,
                route,
                name,
                good: *good,
                cargo: *cargo,
            }
        }
        TradeCommand::CloseRoute { player, route } => {
            own_route(world, *player, *route)?;
            // closing the route of a running commission breaks it (§91 K7)
            if let Some((commission, _)) = hanse::commission_of(world, terms, *route) {
                let broken = hanse::apply(
                    world,
                    terms,
                    &HanseCommand::Break {
                        player: *player,
                        commission,
                    },
                )?;
                return Ok(vec![TradeEvent::Hanse(broken)]);
            }
            hanse::close(world, terms, *route);
            TradeEvent::RouteClosed {
                player: *player,
                route: *route,
            }
        }
        TradeCommand::Escort { player, route, active } => {
            own_route(world, *player, *route)?;
            let already = world.trade.routes.get(route).is_some_and(|found| found.escorted);
            if *active && !already && world.trade.free_escorts(*player) <= 0 {
                return Err(Refusal::NoEscort);
            }
            switch(world, *player, *route, "escort", *active, |found, active| {
                found.escorted = active;
            })
        }
        TradeCommand::RaidNest { player, area } => TradeEvent::NestRaided {
            player: *player,
            area: *area,
            patron: raid::raid(world, terms, *player, *area)?,
        },
        TradeCommand::Detour { player, route, active } => {
            own_route(world, *player, *route)?;
            switch(world, *player, *route, "detour", *active, |found, active| {
                found.detour = active;
            })
        }
        TradeCommand::Insure { player, route, active } => {
            own_route(world, *player, *route)?;
            switch(world, *player, *route, "insurance", *active, |found, active| {
                found.insured = active;
            })
        }
        other => return market(world, terms, other).map(|event| vec![event]),
    };
    Ok(vec![event])
}

/// The commands of markets, the Börse, freighters and the supply.
fn market(world: &mut World, terms: &Terms<'_>, command: &TradeCommand) -> Result<TradeEvent, Refusal> {
    Ok(match command {
        TradeCommand::SetToll {
            player,
            world: place,
            percent,
        } => {
            super::seated(world, *player)?;
            routes::owned_by(world, *player, *place)?;
            if hanse::owner(world, place.system_ref()) != Some(*player) {
                return Err(Refusal::NotAllowed("Den Zoll setzt der Besitzer des Markts"));
            }
            let highest = terms.value(Param::TradeTollMaxPercent);
            if !(0..=highest).contains(percent) {
                return Err(Refusal::TollTooHigh(highest));
            }
            world.trade.markets.entry(place.system_ref()).or_default().toll = Some(*percent);
            TradeEvent::TollSet {
                player: *player,
                world: *place,
                percent: *percent,
            }
        }
        TradeCommand::Ship {
            player,
            from,
            destination,
            good,
            amount,
        } => {
            let flight = routes::ship(
                world,
                terms,
                *player,
                Errand::Shipment,
                (*from, *destination),
                *good,
                *amount,
            )?;
            let (amount, arrives) = world
                .trade
                .flights
                .get(&flight)
                .map_or((0, terms.moment()), |found| (found.amount, found.arrives));
            TradeEvent::Shipped {
                player: *player,
                flight,
                good: *good,
                amount,
                arrives,
            }
        }
        TradeCommand::Recall { player, flight } => {
            let arrives = routes::recall(world, terms, *player, *flight)?;
            TradeEvent::Recalled {
                player: *player,
                flight: *flight,
                arrives,
            }
        }
        TradeCommand::BuildFreighter { player, world: place } => {
            super::seated(world, *player)?;
            routes::owned_by(world, *player, *place)?;
            let cost = terms.value(Param::TradeFreighterCostAdamant);
            let stock = world
                .universe
                .planets
                .get(place)
                .map_or(0, |planet| planet.stock_of(Good::Adamant));
            if stock < cost {
                return Err(Refusal::TooLittle { needed: cost, stock });
            }
            load(world, *place, Good::Adamant, cost);
            world.trade.found(terms, *player);
            if let Some(ledger) = world.trade.realms.get_mut(player) {
                ledger.freighters += 1;
            }
            TradeEvent::FreighterBuilt {
                player: *player,
                world: *place,
                cost,
            }
        }
        other => return boerse(world, terms, other),
    })
}

/// The commands of the Börse and of the automatic supply.
fn boerse(world: &mut World, terms: &Terms<'_>, command: &TradeCommand) -> Result<TradeEvent, Refusal> {
    Ok(match command {
        TradeCommand::SetMinimum { player, good, amount } => {
            super::seated(world, *player)?;
            if *amount < 0 {
                return Err(Refusal::NothingToCarry);
            }
            let first = !world
                .trade
                .realms
                .values()
                .any(|ledger| ledger.minimum.values().any(|minimum| *minimum > 0));
            world.trade.found(terms, *player);
            if let Some(ledger) = world.trade.realms.get_mut(player) {
                ledger.minimum.insert(*good, *amount);
            }
            if first {
                world.trade.checked = terms.moment();
            }
            TradeEvent::MinimumSet {
                player: *player,
                good: *good,
                amount: *amount,
            }
        }
        TradeCommand::Exchange {
            player,
            world: place,
            give,
            take,
            amount,
        } => {
            let received = exchange::exchange(world, terms, *player, *place, (*give, *take), *amount)?;
            TradeEvent::Exchanged {
                player: *player,
                give: *give,
                gave: *amount,
                take: *take,
                received,
            }
        }
        TradeCommand::Post {
            player,
            world: place,
            give,
            give_amount,
            take,
            take_amount,
        } => {
            let offer = exchange::post(
                world,
                terms,
                *player,
                *place,
                (*give, *give_amount),
                (*take, *take_amount),
            )?;
            TradeEvent::OfferPosted { player: *player, offer }
        }
        TradeCommand::Accept {
            player,
            offer,
            world: place,
        } => {
            let offerer = world.trade.offers.get(offer).map(|found| found.owner);
            exchange::accept(world, terms, *player, *offer, *place)?;
            TradeEvent::OfferTaken {
                player: *player,
                offer: *offer,
                offerer: offerer.unwrap_or(*player),
            }
        }
        TradeCommand::Withdraw { player, offer } => {
            exchange::withdraw(world, terms, *player, *offer)?;
            TradeEvent::OfferWithdrawn {
                player: *player,
                offer: *offer,
            }
        }
        other => return credit(world, terms, other),
    })
}

/// The commands of the money of the Hanse: letters of credit and futures.
fn credit(world: &mut World, terms: &Terms<'_>, command: &TradeCommand) -> Result<TradeEvent, Refusal> {
    Ok(match command {
        TradeCommand::Borrow {
            player,
            world: place,
            amount,
            lender,
        } => {
            let interest = money::borrow(world, terms, (*player, *lender), *place, *amount)?;
            TradeEvent::Borrowed {
                player: *player,
                amount: *amount,
                interest,
            }
        }
        TradeCommand::Repay { player, amount } => {
            let paid = money::repay(world, terms, *player, *amount)?;
            TradeEvent::Repaid {
                player: *player,
                amount: paid,
                settled: !world.trade.credits.contains_key(player),
            }
        }
        TradeCommand::OfferFuture {
            player,
            world: place,
            amount,
        } => {
            let deal = money::offer(world, terms, *player, *place, *amount)?;
            TradeEvent::FutureOffered {
                player: *player,
                deal,
                amount: *amount,
            }
        }
        TradeCommand::TakeFuture {
            player,
            deal,
            world: place,
        } => {
            let (price, named) = money::take(world, terms, *player, *deal, *place)?;
            TradeEvent::FutureTaken {
                player: *player,
                deal: *deal,
                price,
                named,
            }
        }
        TradeCommand::WithdrawFuture { player, deal } => {
            money::withdraw(world, terms, *player, *deal)?;
            TradeEvent::FutureWithdrawn {
                player: *player,
                deal: *deal,
            }
        }
        _ => return Err(Refusal::NotTraded),
    })
}

fn switch(
    world: &mut World,
    player: PlayerId,
    route: u32,
    what: &str,
    active: bool,
    change: impl FnOnce(&mut super::Route, bool),
) -> TradeEvent {
    if let Some(found) = world.trade.routes.get_mut(&route) {
        change(found, active);
    }
    TradeEvent::RouteChanged {
        player,
        route,
        what: what.to_owned(),
        active,
    }
}
