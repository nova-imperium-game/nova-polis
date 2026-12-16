//! The Börse of the Hanse: a Kurs per raw resource that moves with what is
//! traded and drifts back, and the offers of the players.

use polis_config::{GameMs, Param};

use super::{Errand, Flight, Kurs, Offer, Terms, hours_between, load, routes::owned_by, scaled, unload};
use crate::universe::{Good, PER_MILLE, Place};
use crate::world::{PlayerId, Refusal, World};

/// The Kurs of `good` (‰ of its base value) at the moment of `terms`.
#[must_use]
pub fn kurs(world: &World, terms: &Terms<'_>, good: Good) -> i64 {
    let Some(stored) = world.trade.kurs.get(&good) else {
        return PER_MILLE;
    };
    let drift =
        hours_between(stored.moved, terms.moment()).saturating_mul(terms.value(Param::TradeKursRecoveryPerHour));
    // back toward the base by the drift, never past it
    let offset = stored.permille - PER_MILLE;
    PER_MILLE + offset.signum() * (offset.abs() - drift).max(0)
}

/// What the Hanse gives for `amount` of `give` in `take`, after the fee.
#[must_use]
pub fn quote(world: &World, terms: &Terms<'_>, give: Good, take: Good, amount: i64) -> i64 {
    let paid = i128::from(amount) * i128::from(terms.worth(give)) * i128::from(kurs(world, terms, give));
    let price = i128::from(terms.worth(take)) * i128::from(kurs(world, terms, take));
    if price <= 0 {
        return 0;
    }
    let gross = i64::try_from(paid / price).unwrap_or(i64::MAX);
    gross - scaled(gross, terms.value(Param::TradeExchangeFeePermille))
}

fn move_kurs(world: &mut World, terms: &Terms<'_>, good: Good, amount: i64, sold: bool) {
    let capacity = terms.value(Param::TradeFreighterCapacity).max(1);
    let step = amount.saturating_mul(terms.value(Param::TradeKursImpactPerLoad)) / capacity;
    let current = kurs(world, terms, good);
    let moved = if sold { current - step } else { current + step };
    let permille = moved.clamp(
        terms.value(Param::TradeKursMinPermille),
        terms.value(Param::TradeKursMaxPermille),
    );
    world.trade.kurs.insert(
        good,
        Kurs {
            permille,
            moved: terms.moment(),
        },
    );
}

/// Exchanges `amount` of `give` from the world on `place` at the Kurs of the
/// Hanse; the freighters bring the other good after the trip to the Börse.
/// Returns what comes.
///
/// # Errors
///
/// Refuses a world that is not the player's, goods that are not raw, the
/// same good, too little in stock and too few freighters.
pub fn exchange(
    world: &mut World,
    terms: &Terms<'_>,
    player: PlayerId,
    place: Place,
    (give, take): (Good, Good),
    amount: i64,
) -> Result<i64, Refusal> {
    super::seated(world, player)?;
    owned_by(world, player, place)?;
    super::money::open_to(world, player)?;
    if !give.is_raw() || !take.is_raw() || give == take {
        return Err(Refusal::NotTraded);
    }
    let stock = world
        .universe
        .planets
        .get(&place)
        .map_or(0, |planet| planet.stock_of(give));
    if amount <= 0 || stock < amount {
        return Err(Refusal::TooLittle { needed: amount, stock });
    }
    let comes = quote(world, terms, give, take, amount);
    let freighters = terms.freighters_for(amount.max(comes));
    let free = world.trade.free_freighters(player);
    if free < freighters {
        return Err(Refusal::FewFreighters {
            needed: freighters,
            free,
        });
    }
    load(world, place, give, amount);
    move_kurs(world, terms, give, amount, true);
    move_kurs(world, terms, take, comes, false);
    let id = world.trade.next_id();
    world.trade.flights.insert(
        id,
        Flight {
            owner: player,
            errand: Errand::Exchange,
            from: place,
            destination: place,
            good: take,
            amount: comes,
            freighters,
            departed: terms.moment(),
            arrives: GameMs(terms.moment().0 + terms.value(Param::TradeExchangeTripMs)),
            recalled: false,
            abandoned: None,
        },
    );
    Ok(comes)
}

/// Puts an offer up: the goods are set aside until someone takes it, it is
/// withdrawn or it runs out.
///
/// # Errors
///
/// Refuses a world that is not the player's, the same good, nothing and too
/// little in stock.
pub fn post(
    world: &mut World,
    terms: &Terms<'_>,
    player: PlayerId,
    place: Place,
    (give, give_amount): (Good, i64),
    (take, take_amount): (Good, i64),
) -> Result<u32, Refusal> {
    super::seated(world, player)?;
    owned_by(world, player, place)?;
    super::money::open_to(world, player)?;
    if give == take || give_amount <= 0 || take_amount <= 0 {
        return Err(Refusal::NotTraded);
    }
    let stock = world
        .universe
        .planets
        .get(&place)
        .map_or(0, |planet| planet.stock_of(give));
    if stock < give_amount {
        return Err(Refusal::TooLittle {
            needed: give_amount,
            stock,
        });
    }
    load(world, place, give, give_amount);
    let id = world.trade.next_id();
    world.trade.offers.insert(
        id,
        Offer {
            owner: player,
            world: place,
            give,
            give_amount,
            take,
            take_amount,
            expires: GameMs(terms.moment().0 + terms.value(Param::TradeOfferMs)),
        },
    );
    Ok(id)
}

/// Takes the offer `id`: the price goes to the offerer at once through the
/// Hanse, the own freighters fetch the goods (there and back).
///
/// # Errors
///
/// Refuses an unknown offer, an own offer, a world that is not the player's,
/// another galaxy, too little to pay and too few freighters.
pub fn accept(world: &mut World, terms: &Terms<'_>, player: PlayerId, id: u32, place: Place) -> Result<(), Refusal> {
    super::seated(world, player)?;
    owned_by(world, player, place)?;
    super::money::open_to(world, player)?;
    let offer = world.trade.offers.get(&id).cloned().ok_or(Refusal::UnknownOffer)?;
    if offer.owner == player {
        return Err(Refusal::OwnOffer);
    }
    if offer.world.galaxy != place.galaxy {
        return Err(Refusal::OtherGalaxy);
    }
    let stock = world
        .universe
        .planets
        .get(&place)
        .map_or(0, |planet| planet.stock_of(offer.take));
    if stock < offer.take_amount {
        return Err(Refusal::TooLittle {
            needed: offer.take_amount,
            stock,
        });
    }
    let freighters = terms.freighters_for(offer.give_amount);
    let free = world.trade.free_freighters(player);
    if free < freighters {
        return Err(Refusal::FewFreighters {
            needed: freighters,
            free,
        });
    }
    let travel =
        super::travel_ms(world, terms, place.system_ref(), offer.world.system_ref()).ok_or(Refusal::UnknownWorld)?;
    world.trade.offers.remove(&id);
    load(world, place, offer.take, offer.take_amount);
    unload(world, terms, offer.world, offer.take, offer.take_amount);
    let flight = world.trade.next_id();
    world.trade.flights.insert(
        flight,
        Flight {
            owner: player,
            errand: Errand::Exchange,
            from: offer.world,
            destination: place,
            good: offer.give,
            amount: offer.give_amount,
            freighters,
            departed: terms.moment(),
            arrives: GameMs(terms.moment().0 + travel + travel),
            recalled: false,
            abandoned: None,
        },
    );
    Ok(())
}

/// Withdraws an own offer; the goods go back into the store.
///
/// # Errors
///
/// Refuses an unknown offer and one of someone else.
pub fn withdraw(world: &mut World, terms: &Terms<'_>, player: PlayerId, id: u32) -> Result<Offer, Refusal> {
    let offer = world.trade.offers.get(&id).ok_or(Refusal::UnknownOffer)?;
    if offer.owner != player {
        return Err(Refusal::NotYourOffer);
    }
    let offer = world.trade.offers.remove(&id).ok_or(Refusal::UnknownOffer)?;
    unload(world, terms, offer.world, offer.give, offer.give_amount);
    Ok(offer)
}
