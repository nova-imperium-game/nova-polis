//! The money of the Hanse (§90 of the study): letters of credit
//! (Akkreditive) that a realm pays back in instalments, the embargo that
//! follows a missed instalment, and futures on Richtquarz that deliver
//! through the stock of Ordal at the price of the day
//! (okf/features/trade-convoys-pirates.md).
//!
//! Like the trips of the convoys, an instalment and a delivery are no
//! events: they follow from the time ([`next_due`], [`settle`]).

use polis_config::{GameMs, Param};

use super::{Terms, load, routes::owned_by, scaled, unload};
use crate::ordal::{self, Holder};
use crate::universe::{Good, Place};
use crate::world::{PlayerId, Refusal, World};

/// A letter of credit of the Hanse.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Credit {
    /// The world it was paid to and that pays the instalments.
    pub world: Place,
    /// What is still owed of the sum lent.
    pub debt: i64,
    /// The part of the sum paid back with each instalment.
    pub instalment: i64,
    /// The interest on the debt with each instalment (‰).
    pub interest: i64,
    /// Missed payments with their penalty; the embargo lasts while it is
    /// not paid.
    pub overdue: i64,
    /// When the next instalment is due.
    pub payable: GameMs,
    /// The realm that lent it as a trading house with the bent Kreditgeber
    /// (§91); without one, the Hanse.
    #[serde(default)]
    pub lender: Option<PlayerId>,
}

/// A future on Richtquarz at the Börse.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Deal {
    /// Who sells.
    pub seller: PlayerId,
    /// The world of the seller: margin and price.
    pub origin: Place,
    /// The units of Richtquarz.
    pub amount: i64,
    /// The Adamant the seller set aside.
    pub margin: i64,
    /// Who bought, once taken.
    pub buyer: Option<PlayerId>,
    /// The world of the buyer that paid.
    pub destination: Option<Place>,
    /// The price per unit in Adamant, fixed when taken.
    pub price: i64,
    /// When an offer nobody took runs out.
    pub expires: GameMs,
    /// When a taken deal delivers.
    pub delivery: Option<GameMs>,
    /// Whether the Herold names it: the holder of Ordal is a party.
    pub named: bool,
}

impl Deal {
    /// The Adamant the buyer pays.
    #[must_use]
    pub fn total(&self) -> i64 {
        self.price.saturating_mul(self.amount)
    }
}

fn refused(text: &str) -> Refusal {
    Refusal::Forbidden(text.to_owned())
}

fn adamant(world: &World, place: Place) -> i64 {
    world
        .universe
        .planets
        .get(&place)
        .map_or(0, |planet| planet.stock_of(Good::Adamant))
}

/// Whether the Hanse holds `player` under embargo: an instalment is
/// overdue.
#[must_use]
pub fn embargoed(world: &World, player: PlayerId) -> bool {
    world
        .trade
        .credits
        .get(&player)
        .is_some_and(|credit| credit.overdue > 0)
}

/// Refuses a realm under embargo.
///
/// # Errors
///
/// The embargo of the Hanse.
pub fn open_to(world: &World, player: PlayerId) -> Result<(), Refusal> {
    if embargoed(world, player) {
        Err(refused(
            "Die Hanse hält dein Reich unter Embargo: eine Rate ist überfällig",
        ))
    } else {
        Ok(())
    }
}

/// The interest the Hanse asks of `player` per instalment (‰): the base,
/// more for every instalment missed before, more when the worlds are in a
/// bad mood.
#[must_use]
pub fn interest(world: &World, terms: &Terms<'_>, player: PlayerId) -> i64 {
    let missed = world.trade.ledger(player).missed;
    let worlds: Vec<i64> = world
        .universe
        .worlds_of(player)
        .map(|(place, _)| crate::houses::mood(world, terms.settings(), terms.moment(), *place))
        .collect();
    let count = i64::try_from(worlds.len()).unwrap_or(i64::MAX).max(1);
    let mood = worlds.iter().sum::<i64>() / count;
    let gloom = if mood < terms.value(Param::TradeCreditMoodLow) {
        terms.value(Param::TradeCreditMoodPermille)
    } else {
        0
    };
    terms.value(Param::TradeCreditInterestPermille)
        + missed.saturating_mul(terms.value(Param::TradeCreditMissedPermille))
        + gloom
}

/// What the next instalment takes: the part of the sum and the interest on
/// the debt.
#[must_use]
pub fn next_payment(credit: &Credit) -> i64 {
    credit.instalment.min(credit.debt) + scaled(credit.debt, credit.interest)
}

/// Lends `amount` Adamant to `player` onto the world on `place`.
///
/// # Errors
///
/// Refuses a world that is not the player's, nothing, more than the limit
/// or the store holds, and a second letter.
pub fn borrow(
    world: &mut World,
    terms: &Terms<'_>,
    (player, lender): (PlayerId, Option<PlayerId>),
    place: Place,
    amount: i64,
) -> Result<i64, Refusal> {
    super::seated(world, player)?;
    owned_by(world, player, place)?;
    if amount <= 0 {
        return Err(Refusal::NothingToCarry);
    }
    if world.trade.credits.contains_key(&player) {
        return Err(refused("Es läuft schon ein Akkreditiv"));
    }
    if amount > terms.value(Param::TradeCreditMax) {
        return Err(refused("So viel leiht die Hanse nicht"));
    }
    let rates = crate::universe::Rates::valid_at(terms.settings(), terms.moment());
    let room = world.universe.planets.get(&place).map_or(0, |planet| {
        planet.store(Good::Adamant, &rates) - planet.stock_of(Good::Adamant)
    });
    if amount > room {
        return Err(refused("So viel Adamant fasst das Lager nicht"));
    }
    if let Some(giver) = lender {
        lends(world, giver, player)?;
        super::hanse::charge(world, giver, amount)?;
    }
    let rate = interest(world, terms, player);
    let instalments = terms.value(Param::TradeCreditInstalments).max(1);
    unload(world, terms, place, Good::Adamant, amount);
    world.trade.found(terms, player);
    world.trade.credits.insert(
        player,
        Credit {
            world: place,
            debt: amount,
            instalment: amount / instalments,
            interest: rate,
            overdue: 0,
            payable: GameMs(terms.moment().0 + terms.value(Param::TradeCreditPeriodMs)),
            lender,
        },
    );
    Ok(rate)
}

/// Refuses a lender that is the borrower or has no trading house with the
/// bent Kreditgeber.
fn lends(world: &World, giver: PlayerId, player: PlayerId) -> Result<(), Refusal> {
    let lender = super::firm::firm(world, giver).is_some_and(|found| found.bent == super::firm::Bent::Lender);
    if giver == player || !lender {
        return Err(refused("Dieses Reich leiht nicht als Kreditgeber"));
    }
    Ok(())
}

/// Hands what a letter of a realm took back to the lender's capital.
fn pass_on(world: &mut World, terms: &Terms<'_>, credit: &Credit, paid: i64) {
    let Some(giver) = credit.lender else {
        return;
    };
    if let Some(home) = home_of(world, giver, None) {
        unload(world, terms, home, Good::Adamant, paid);
    }
}

/// Where Adamant owed to `player` lands: on `place` while the realm owns
/// it, else on its capital while it owns that; a realm that lost both gets
/// nothing, so a conqueror never takes in what was owed to another realm
/// (nacht-review 2026-12-18, #512).
fn home_of(world: &World, player: PlayerId, place: Option<Place>) -> Option<Place> {
    let capital = world.players.get(&player).and_then(|seat| seat.capital);
    place
        .into_iter()
        .chain(capital)
        .find(|candidate| owned_by(world, player, *candidate).is_ok())
}

/// Pays `amount` Adamant owed to `player` towards `place` (see [`home_of`]).
fn pay_home(world: &mut World, terms: &Terms<'_>, player: PlayerId, place: Place, amount: i64) {
    if let Some(home) = home_of(world, player, Some(place)) {
        unload(world, terms, home, Good::Adamant, amount);
    }
}

/// Pays up to `amount` of the letter of `player` from its world: the overdue
/// part first, then the debt. Returns what was paid.
///
/// # Errors
///
/// Refuses without a letter, nothing, a world the realm no longer owns
/// (nacht-review 2026-12-17: else it pays with the conqueror's Adamant) and
/// a world without Adamant.
pub fn repay(world: &mut World, terms: &Terms<'_>, player: PlayerId, amount: i64) -> Result<i64, Refusal> {
    let credit = world
        .trade
        .credits
        .get(&player)
        .cloned()
        .ok_or_else(|| refused("Es läuft kein Akkreditiv"))?;
    if amount <= 0 {
        return Err(Refusal::NothingToCarry);
    }
    owned_by(world, player, credit.world)?;
    let stock = adamant(world, credit.world);
    let wanted = amount.min(credit.overdue + credit.debt);
    if stock <= 0 {
        return Err(Refusal::TooLittle { needed: wanted, stock });
    }
    let paid = load(world, credit.world, Good::Adamant, wanted);
    pass_on(world, terms, &credit, paid);
    let to_overdue = paid.min(credit.overdue);
    let left = Credit {
        overdue: credit.overdue - to_overdue,
        debt: credit.debt - (paid - to_overdue),
        ..credit
    };
    close_or_keep(world, player, left);
    Ok(paid)
}

fn close_or_keep(world: &mut World, player: PlayerId, credit: Credit) {
    if credit.debt + credit.overdue > 0 {
        world.trade.credits.insert(player, credit);
    } else {
        world.trade.credits.remove(&player);
    }
}

/// Takes the instalment of `player`: what lies on the world, the rest is
/// overdue with a penalty. A world the realm lost pays nothing; its owner's
/// Adamant is not the realm's.
fn instalment(world: &mut World, terms: &Terms<'_>, player: PlayerId) {
    let Some(credit) = world.trade.credits.get(&player).cloned() else {
        return;
    };
    let payment = next_payment(&credit);
    let paid = if owned_by(world, player, credit.world).is_ok() {
        load(world, credit.world, Good::Adamant, payment)
    } else {
        0
    };
    pass_on(world, terms, &credit, paid);
    let missed = payment - paid;
    let overdue = if missed > 0 {
        world.trade.found(terms, player);
        if let Some(ledger) = world.trade.realms.get_mut(&player) {
            ledger.missed += 1;
        }
        credit.overdue + missed + scaled(missed, terms.value(Param::TradeCreditPenaltyPermille))
    } else {
        credit.overdue
    };
    let left = Credit {
        debt: credit.debt - credit.instalment.min(credit.debt),
        overdue,
        payable: GameMs(credit.payable.0 + terms.value(Param::TradeCreditPeriodMs).max(1)),
        ..credit
    };
    close_or_keep(world, player, left);
}

/// Offers `amount` units of Richtquarz for delivery after the term; the
/// seller sets the margin aside.
///
/// # Errors
///
/// Refuses a world that is not the player's, nothing, an embargo and too
/// little Adamant for the margin.
pub fn offer(
    world: &mut World,
    terms: &Terms<'_>,
    player: PlayerId,
    place: Place,
    amount: i64,
) -> Result<u32, Refusal> {
    super::seated(world, player)?;
    owned_by(world, player, place)?;
    if amount <= 0 {
        return Err(Refusal::NothingToCarry);
    }
    open_to(world, player)?;
    let value = ordal::spot_price(world, terms.settings(), terms.moment()).saturating_mul(amount);
    let margin = scaled(value, terms.value(Param::TradeFutureMarginPermille));
    let stock = adamant(world, place);
    if stock < margin {
        return Err(Refusal::TooLittle { needed: margin, stock });
    }
    load(world, place, Good::Adamant, margin);
    let id = world.trade.next_id();
    world.trade.deals.insert(
        id,
        Deal {
            seller: player,
            origin: place,
            amount,
            margin,
            buyer: None,
            destination: None,
            price: 0,
            expires: GameMs(terms.moment().0 + terms.value(Param::TradeOfferMs)),
            delivery: None,
            named: false,
        },
    );
    Ok(id)
}

/// Takes the deal `id` at the price of the day; the buyer pays at once and
/// the Hanse holds the Adamant until the delivery. Returns the price and
/// whether the Herold names the deal.
///
/// # Errors
///
/// Refuses an unknown or taken deal, an own deal, a world that is not the
/// player's, an embargo and too little Adamant.
pub fn take(
    world: &mut World,
    terms: &Terms<'_>,
    player: PlayerId,
    id: u32,
    place: Place,
) -> Result<(i64, bool), Refusal> {
    super::seated(world, player)?;
    owned_by(world, player, place)?;
    let deal = world
        .trade
        .deals
        .get(&id)
        .filter(|deal| deal.buyer.is_none())
        .cloned()
        .ok_or(Refusal::UnknownOffer)?;
    if deal.seller == player {
        return Err(Refusal::OwnOffer);
    }
    open_to(world, player)?;
    let price = ordal::spot_price(world, terms.settings(), terms.moment());
    let taken = Deal {
        buyer: Some(player),
        destination: Some(place),
        price,
        delivery: Some(GameMs(terms.moment().0 + terms.value(Param::TradeFutureTermMs))),
        named: [deal.seller, player]
            .iter()
            .any(|party| world.ordal.holder == Holder::Realm(*party)),
        ..deal
    };
    let stock = adamant(world, place);
    if stock < taken.total() {
        return Err(Refusal::TooLittle {
            needed: taken.total(),
            stock,
        });
    }
    load(world, place, Good::Adamant, taken.total());
    let named = taken.named;
    world.trade.deals.insert(id, taken);
    Ok((price, named))
}

/// Withdraws an own deal nobody took; the margin comes back.
///
/// # Errors
///
/// Refuses an unknown deal, one of someone else and a taken one.
pub fn withdraw(world: &mut World, terms: &Terms<'_>, player: PlayerId, id: u32) -> Result<(), Refusal> {
    let deal = world.trade.deals.get(&id).ok_or(Refusal::UnknownOffer)?;
    if deal.seller != player {
        return Err(Refusal::NotYourOffer);
    }
    if deal.buyer.is_some() {
        return Err(refused("Ein angenommenes Termingeschäft gilt bis zur Lieferung"));
    }
    if let Some(deal) = world.trade.deals.remove(&id) {
        pay_home(world, terms, player, deal.origin, deal.margin);
    }
    Ok(())
}

/// The open deals the Herold names.
pub fn named(world: &World) -> impl Iterator<Item = (&u32, &Deal)> {
    world.trade.deals.iter().filter(|(_, deal)| deal.named)
}

/// The moment a deal is due: its delivery once taken, else the end of the
/// offer.
#[must_use]
pub fn deal_due(deal: &Deal) -> GameMs {
    deal.delivery.unwrap_or(deal.expires)
}

/// The next instalment, delivery or end of an offer, if any. A letter that
/// is only overdue keeps its rhythm; its instalment takes nothing.
#[must_use]
pub fn next_due(world: &World) -> Option<GameMs> {
    let instalments = world.trade.credits.values().map(|credit| credit.payable);
    let deals = world.trade.deals.values().map(deal_due);
    instalments.chain(deals).min()
}

/// Settles the instalments and deals due by the moment of `terms`.
pub fn settle(world: &mut World, terms: &Terms<'_>) {
    let moment = terms.moment();
    let payable: Vec<PlayerId> = world
        .trade
        .credits
        .iter()
        .filter(|(_, credit)| credit.payable <= moment)
        .map(|(player, _)| *player)
        .collect();
    for player in payable {
        instalment(world, terms, player);
    }
    let deals: Vec<u32> = world
        .trade
        .deals
        .iter()
        .filter(|(_, deal)| deal_due(deal) <= moment)
        .map(|(id, _)| *id)
        .collect();
    for id in deals {
        if let Some(deal) = world.trade.deals.remove(&id) {
            deliver(world, terms, &deal);
        }
    }
}

fn deliver(world: &mut World, terms: &Terms<'_>, deal: &Deal) {
    let (Some(buyer), Some(destination)) = (deal.buyer, deal.destination) else {
        // nobody took it: the margin comes back
        pay_home(world, terms, deal.seller, deal.origin, deal.margin);
        return;
    };
    if ordal::transfer(world, deal.seller, buyer, deal.amount).is_ok() {
        pay_home(world, terms, deal.seller, deal.origin, deal.total() + deal.margin);
    } else {
        // not delivered: the buyer gets his Adamant back, the margin goes to
        // the Hanse
        pay_home(world, terms, buyer, destination, deal.total());
    }
}
