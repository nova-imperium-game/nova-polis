//! The trade after „Silk & Silver“ (ideas section 91, #144): one market per
//! system with its owner, one competitiveness per realm and good, exclusive
//! rights and monopolies, trading posts with one of three effects,
//! commission routes with a term and an advance, and the expertise of a
//! realm in a good that outlives its ruler.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param};

use super::{Leg, Route, Target, Terms, load, scaled, share, unload};
use crate::politics::{self, Cause};
use crate::universe::{Good, PER_MILLE, Place, SystemRef};
use crate::world::{PlayerId, Refusal, World};

/// What a realm has of the Hanse beyond its routes.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Hanse {
    /// The exclusive rights on a good in a market.
    #[serde(default)]
    pub rights: Vec<Right>,
    /// The trading posts in foreign systems.
    #[serde(default)]
    pub posts: Vec<Post>,
    /// The trading house of each realm that founded one.
    #[serde(default)]
    pub firms: BTreeMap<PlayerId, super::firm::Firm>,
    /// The commissions by number.
    #[serde(default)]
    pub commissions: BTreeMap<u32, Commission>,
    /// The expertise of each realm per good; it belongs to the realm and
    /// outlives the ruler.
    #[serde(default)]
    pub expertise: BTreeMap<PlayerId, BTreeMap<Good, i64>>,
    /// The goods each realm has sold into foreign markets and not yet turned
    /// into expertise.
    #[serde(default)]
    pub practice: BTreeMap<PlayerId, BTreeMap<Good, i64>>,
    /// The broken contracts of each realm.
    #[serde(default)]
    pub breaches: BTreeMap<PlayerId, i64>,
    /// The goods whose monopoly already stirred the worlds, per holder.
    #[serde(default)]
    pub stirred: Vec<(PlayerId, Good)>,
}

/// An exclusive right: only the holder's routes sell `good` in `market`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Right {
    /// The market.
    pub market: SystemRef,
    /// The good.
    pub good: Good,
    /// Who holds it.
    pub holder: PlayerId,
    /// Until when.
    pub until: GameMs,
}

/// The effect of a trading post, one of three.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Effect {
    /// A better price for own routes in the market.
    Price,
    /// Standing with the owner of the market.
    Standing,
    /// Supply for own fleets and troops in the system.
    Supply,
}

impl Effect {
    /// All three.
    pub const ALL: &[Effect] = &[Effect::Price, Effect::Standing, Effect::Supply];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Effect::Price => "Besserer Preis",
            Effect::Standing => "Ansehen beim Besitzer",
            Effect::Supply => "Nachschub",
        }
    }

    /// The code in actions.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Effect::Price => "preis",
            Effect::Standing => "ansehen",
            Effect::Supply => "nachschub",
        }
    }

    /// The effect of a code.
    #[must_use]
    pub fn from_code(text: &str) -> Option<Effect> {
        Effect::ALL.iter().copied().find(|effect| effect.code() == text)
    }
}

/// A trading post of a realm in a foreign system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Post {
    /// Whose.
    pub owner: PlayerId,
    /// Where.
    pub market: SystemRef,
    /// What it does.
    pub effect: Effect,
}

/// A commission: deliver a good to the issuer's market for a term, paid in
/// advance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Commission {
    /// Who offers it.
    pub issuer: PlayerId,
    /// The issuer's world the goods go to.
    pub destination: Place,
    /// The good.
    pub good: Good,
    /// The cargo of one trip.
    pub cargo: i64,
    /// The Adamant paid in advance.
    pub advance: i64,
    /// Who took it and runs it with which route.
    pub taken: Option<(PlayerId, u32)>,
    /// Until when it runs once taken.
    pub until: GameMs,
}

/// What a player asks of the Hanse.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HanseCommand {
    /// The owner of a market grants a realm the exclusive right on a good.
    Grant {
        /// Who grants (the owner of the market).
        player: PlayerId,
        /// The market.
        market: SystemRef,
        /// The good.
        good: Good,
        /// Who gets it.
        holder: PlayerId,
    },
    /// Builds a trading post in a foreign system.
    BuildPost {
        /// Who.
        player: PlayerId,
        /// Where.
        market: SystemRef,
        /// What it does.
        effect: Effect,
    },
    /// Offers a commission to deliver a good to an own world.
    Offer {
        /// Who.
        player: PlayerId,
        /// The own world.
        destination: Place,
        /// The good.
        good: Good,
        /// The cargo of one trip.
        cargo: i64,
    },
    /// Takes a commission and opens its route from an own world.
    Take {
        /// Who.
        player: PlayerId,
        /// Which.
        commission: u32,
        /// The own world the route loads at.
        from: Place,
    },
    /// Breaks a commission: the route closes, the advance goes back and the
    /// breach is remembered.
    Break {
        /// Who.
        player: PlayerId,
        /// Which.
        commission: u32,
    },
    /// Founds the trading house of a realm or changes its bent.
    Choose {
        /// Who.
        player: PlayerId,
        /// The bent, one of three.
        bent: super::firm::Bent,
    },
}

impl HanseCommand {
    /// Who asks.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            HanseCommand::Grant { player, .. }
            | HanseCommand::BuildPost { player, .. }
            | HanseCommand::Offer { player, .. }
            | HanseCommand::Take { player, .. }
            | HanseCommand::Break { player, .. }
            | HanseCommand::Choose { player, .. } => *player,
        }
    }
}

/// The owner of the market of `market`: the realm with the most worlds in the
/// system; between equals the one with the first world.
#[must_use]
pub fn owner(world: &World, market: SystemRef) -> Option<PlayerId> {
    let mut counted: BTreeMap<PlayerId, (i64, Place)> = BTreeMap::new();
    for (place, planet) in &world.universe.planets {
        if place.system_ref() != market {
            continue;
        }
        if let Some(holder) = planet.owner {
            let entry = counted.entry(holder).or_insert((0, *place));
            entry.0 += 1;
        }
    }
    counted
        .into_iter()
        .max_by_key(|(_, (count, first))| (*count, std::cmp::Reverse(*first)))
        .map(|(holder, _)| holder)
}

/// The world of the market owner in `market` that takes the toll.
#[must_use]
pub fn seat(world: &World, market: SystemRef) -> Option<Place> {
    let holder = owner(world, market)?;
    world
        .universe
        .planets
        .iter()
        .find(|(place, planet)| place.system_ref() == market && planet.owner == Some(holder))
        .map(|(place, _)| *place)
}

/// The exclusive right on `good` in `market` at the moment, if any.
#[must_use]
pub fn right(world: &World, terms: &Terms<'_>, market: SystemRef, good: Good) -> Option<Right> {
    world
        .trade
        .hanse
        .rights
        .iter()
        .find(|found| found.market == market && found.good == good && found.until > terms.moment())
        .copied()
}

/// Whether a route of `player` may sell `good` in `market`.
#[must_use]
pub fn may_sell(world: &World, terms: &Terms<'_>, player: PlayerId, market: SystemRef, good: Good) -> bool {
    right(world, terms, market, good)
        .is_none_or(|found| found.holder == player || super::league::shares_with(world, terms, player, found.holder))
}

/// The markets in which `player` holds the exclusive right on `good`.
#[must_use]
pub fn held(world: &World, terms: &Terms<'_>, player: PlayerId, good: Good) -> Vec<SystemRef> {
    world
        .trade
        .hanse
        .rights
        .iter()
        .filter(|found| found.holder == player && found.good == good && found.until > terms.moment())
        .map(|found| found.market)
        .collect()
}

/// Whether `player` holds a monopoly on `good`: the exclusive right in at
/// least `trade.monopoly_markets` markets.
#[must_use]
pub fn monopoly(world: &World, terms: &Terms<'_>, player: PlayerId, good: Good) -> bool {
    let count = i64::try_from(held(world, terms, player, good).len()).unwrap_or(i64::MAX);
    count >= terms.value(Param::TradeMonopolyMarkets).max(1)
}

/// The foreign worlds a monopoly of `player` on `good` touches.
#[must_use]
pub fn touched(world: &World, terms: &Terms<'_>, player: PlayerId, good: Good) -> Vec<Place> {
    let markets = held(world, terms, player, good);
    world
        .universe
        .planets
        .iter()
        .filter(|(place, planet)| {
            markets.contains(&place.system_ref()) && planet.owner.is_some_and(|other| other != player)
        })
        .map(|(place, _)| *place)
        .collect()
}

/// The trading post of `player` in `market`, if any.
#[must_use]
pub fn post(world: &World, player: PlayerId, market: SystemRef) -> Option<Post> {
    world
        .trade
        .hanse
        .posts
        .iter()
        .find(|found| found.owner == player && found.market == market)
        .copied()
}

/// The expertise of `player` in `good`.
#[must_use]
pub fn expertise(world: &World, player: PlayerId, good: Good) -> i64 {
    world
        .trade
        .hanse
        .expertise
        .get(&player)
        .and_then(|goods| goods.get(&good))
        .copied()
        .unwrap_or(0)
}

/// The standing of `player` in a market: a base, less every broken contract,
/// more with a post for standing there.
#[must_use]
pub fn standing(world: &World, terms: &Terms<'_>, player: PlayerId, market: SystemRef) -> i64 {
    let broken = world.trade.hanse.breaches.get(&player).copied().unwrap_or(0);
    let bonus = match post(world, player, market) {
        Some(Post {
            effect: Effect::Standing,
            ..
        }) => terms.value(Param::TradePostStanding),
        _ => 0,
    };
    (terms.value(Param::TradeStandingBase) - broken.saturating_mul(terms.value(Param::TradeStandingBreach)) + bonus)
        .max(0)
}

/// The parts of the competitiveness of `player` with `good` in `market`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Strength {
    /// Expertise in the good.
    pub expertise: i64,
    /// A trading post in the market.
    pub post: i64,
    /// Standing in the market.
    pub standing: i64,
}

impl Strength {
    /// The sum: the one number that splits a market.
    #[must_use]
    pub fn total(self) -> i64 {
        self.expertise + self.post + self.standing
    }
}

/// The competitiveness of `player` with `good` in `market`.
#[must_use]
pub fn strength(world: &World, terms: &Terms<'_>, player: PlayerId, market: SystemRef, good: Good) -> Strength {
    Strength {
        expertise: expertise(world, player, good),
        post: if post(world, player, market).is_some() {
            terms.value(Param::TradePostCompetitiveness)
        } else {
            0
        },
        standing: standing(world, terms, player, market),
    }
}

/// The realms whose routes sell `good` in `market`.
#[must_use]
pub fn sellers(world: &World, market: SystemRef, good: Good) -> Vec<PlayerId> {
    let mut found: Vec<PlayerId> = world
        .trade
        .routes
        .values()
        .filter(|route| route.good == good)
        .filter(|route| match &route.target {
            Target::World(place) => {
                place.system_ref() == market
                    && world.universe.planets.get(place).and_then(|planet| planet.owner) != Some(route.owner)
            }
            Target::Consumer(_) => false,
        })
        .map(|route| route.owner)
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// The share (‰) of `player` among the sellers of `good` in `market`: its
/// competitiveness over the sum of all; alone it has all.
#[must_use]
pub fn market_share(world: &World, terms: &Terms<'_>, player: PlayerId, market: SystemRef, good: Good) -> i64 {
    let mut rivals = sellers(world, market, good);
    if !rivals.contains(&player) {
        rivals.push(player);
    }
    let total: i64 = rivals
        .iter()
        .map(|rival| strength(world, terms, *rival, market, good).total())
        .sum();
    if total <= 0 {
        return PER_MILLE / i64::try_from(rivals.len()).unwrap_or(1).max(1);
    }
    share(strength(world, terms, player, market, good).total(), total)
}

/// The price factor (‰) a seller gets: its share times the number of
/// sellers, at most the full price; a post for price adds its bonus.
#[must_use]
pub fn price_factor(world: &World, terms: &Terms<'_>, player: PlayerId, market: SystemRef, good: Good) -> i64 {
    let mut rivals = sellers(world, market, good);
    if !rivals.contains(&player) {
        rivals.push(player);
    }
    let count = i64::try_from(rivals.len()).unwrap_or(1);
    let base = market_share(world, terms, player, market, good)
        .saturating_mul(count)
        .min(PER_MILLE);
    match post(world, player, market) {
        Some(Post {
            effect: Effect::Price, ..
        }) => scaled(base, terms.value(Param::TradePostPricePermille)),
        _ => base,
    }
}

/// Counts a sale of `amount` of `good` by `player` towards its expertise.
pub fn practise(world: &mut World, terms: &Terms<'_>, player: PlayerId, good: Good, amount: i64) {
    let step = terms.value(Param::TradeExpertisePerUnits).max(1);
    let highest = terms.value(Param::TradeExpertiseMax);
    let hanse = &mut world.trade.hanse;
    let practice = hanse.practice.entry(player).or_default().entry(good).or_insert(0);
    *practice += amount.max(0);
    let gained = *practice / step;
    *practice %= step;
    let level = hanse.expertise.entry(player).or_default().entry(good).or_insert(0);
    *level = (*level + gained).min(highest);
}

/// Whether the commission `id` still runs at the moment.
#[must_use]
pub fn running(commission: &Commission, terms: &Terms<'_>) -> bool {
    commission.taken.is_none() || commission.until > terms.moment()
}

/// The commission a route serves, if any.
#[must_use]
pub fn commission_of(world: &World, terms: &Terms<'_>, route: u32) -> Option<(u32, Commission)> {
    world
        .trade
        .hanse
        .commissions
        .iter()
        .find(|(_, found)| found.taken.is_some_and(|(_, served)| served == route) && running(found, terms))
        .map(|(id, found)| (*id, *found))
}

/// What happened in the Hanse by a command.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HanseEvent {
    /// An exclusive right was granted.
    Granted {
        /// Who granted it.
        player: PlayerId,
        /// The market.
        market: SystemRef,
        /// The good.
        good: Good,
        /// Who holds it.
        holder: PlayerId,
        /// Whether it made a monopoly.
        monopoly: bool,
    },
    /// A trading post was built.
    PostBuilt {
        /// Who.
        player: PlayerId,
        /// Where.
        market: SystemRef,
        /// What it does.
        effect: Effect,
    },
    /// A commission was offered.
    Offered {
        /// Who.
        player: PlayerId,
        /// Its number.
        commission: u32,
    },
    /// A commission was taken.
    Taken {
        /// Who.
        player: PlayerId,
        /// Its number.
        commission: u32,
        /// The route that runs it.
        route: u32,
        /// The advance received.
        advance: i64,
    },
    /// A commission was broken.
    Broken {
        /// Who.
        player: PlayerId,
        /// Its number.
        commission: u32,
    },
    /// A trading house was founded or changed its bent.
    Chosen {
        /// Who.
        player: PlayerId,
        /// The bent.
        bent: super::firm::Bent,
        /// Whether it was founded now.
        founded: bool,
    },
}

impl HanseEvent {
    /// Who caused it.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            HanseEvent::Granted { player, .. }
            | HanseEvent::PostBuilt { player, .. }
            | HanseEvent::Offered { player, .. }
            | HanseEvent::Taken { player, .. }
            | HanseEvent::Broken { player, .. }
            | HanseEvent::Chosen { player, .. } => *player,
        }
    }
}

/// Takes `cost` Adamant from the capital of `player`.
///
/// # Errors
///
/// Without a capital, or when it holds less.
pub(super) fn charge(world: &mut World, player: PlayerId, cost: i64) -> Result<(), Refusal> {
    let home = capital(world, player)?;
    let stock = world
        .universe
        .planets
        .get(&home)
        .map_or(0, |planet| planet.stock_of(Good::Adamant));
    if stock < cost {
        return Err(Refusal::TooLittle { needed: cost, stock });
    }
    load(world, home, Good::Adamant, cost);
    Ok(())
}

fn capital(world: &World, player: PlayerId) -> Result<Place, Refusal> {
    world
        .players
        .get(&player)
        .and_then(|seat| seat.capital)
        .ok_or(Refusal::UnknownPlayer)
}

fn transfer(
    world: &mut World,
    terms: &Terms<'_>,
    debtor: PlayerId,
    creditor: PlayerId,
    amount: i64,
) -> Result<(), Refusal> {
    let from = capital(world, debtor)?;
    let receiver = capital(world, creditor)?;
    let stock = world
        .universe
        .planets
        .get(&from)
        .map_or(0, |planet| planet.stock_of(Good::Adamant));
    if stock < amount {
        return Err(Refusal::TooLittle { needed: amount, stock });
    }
    load(world, from, Good::Adamant, amount);
    unload(world, terms, receiver, Good::Adamant, amount);
    Ok(())
}

/// Carries out a command of the Hanse.
///
/// # Errors
///
/// Refuses what the rules of section 91 do not allow.
pub fn apply(world: &mut World, terms: &Terms<'_>, command: &HanseCommand) -> Result<HanseEvent, Refusal> {
    super::seated(world, command.player())?;
    match command {
        HanseCommand::Grant {
            player,
            market,
            good,
            holder,
        } => grant(world, terms, *player, *market, *good, *holder),
        HanseCommand::BuildPost { player, market, effect } => build_post(world, terms, *player, *market, *effect),
        HanseCommand::Choose { player, bent } => super::firm::choose(world, terms, *player, *bent),
        HanseCommand::Offer {
            player,
            destination,
            good,
            cargo,
        } => {
            super::routes::owned_by(world, *player, *destination)?;
            if *cargo <= 0 {
                return Err(Refusal::NothingToCarry);
            }
            let advance = scaled(
                terms.worth_of(*good, *cargo),
                terms.value(Param::TradeCommissionAdvancePermille),
            );
            let id = world.trade.next_id();
            world.trade.hanse.commissions.insert(
                id,
                Commission {
                    issuer: *player,
                    destination: *destination,
                    good: *good,
                    cargo: *cargo,
                    advance,
                    taken: None,
                    until: terms.moment(),
                },
            );
            Ok(HanseEvent::Offered {
                player: *player,
                commission: id,
            })
        }
        HanseCommand::Take {
            player,
            commission,
            from,
        } => take(world, terms, *player, *commission, *from),
        HanseCommand::Break { player, commission } => breach(world, terms, *player, *commission),
    }
}

/// What a trading post in `market` costs `player`: less where the seat of
/// the market is a republic, which welcomes merchants (§91), and scaled with
/// the economy like every standing mechanic (#167).
#[must_use]
pub fn post_cost(world: &World, terms: &Terms<'_>, player: PlayerId, market: SystemRef) -> i64 {
    let param = Param::TradePostCostAdamant;
    let full = terms.settings().value(param, terms.moment());
    let cost = if seat(world, market).is_some_and(|place| crate::republic::is_republic(world, place)) {
        scaled(full, terms.value(Param::TradeRepublicPostCostPermille))
    } else {
        full
    };
    crate::pricing::scale(world, terms.settings(), terms.moment(), player, param, cost)
}

fn build_post(
    world: &mut World,
    terms: &Terms<'_>,
    player: PlayerId,
    market: SystemRef,
    effect: Effect,
) -> Result<HanseEvent, Refusal> {
    if world
        .universe
        .worlds_of(player)
        .any(|(place, _)| place.system_ref() == market)
    {
        return Err(Refusal::NotAllowed("Ein Handelsposten steht in einem fremden System"));
    }
    if owner(world, market).is_none() {
        return Err(Refusal::NotAllowed("In diesem System ist kein Markt"));
    }
    if post(world, player, market).is_some() {
        return Err(Refusal::NotAllowed("Hier steht schon dein Handelsposten"));
    }
    charge(world, player, post_cost(world, terms, player, market))?;
    world.trade.hanse.posts.push(Post {
        owner: player,
        market,
        effect,
    });
    Ok(HanseEvent::PostBuilt { player, market, effect })
}

fn breach(world: &mut World, terms: &Terms<'_>, player: PlayerId, commission: u32) -> Result<HanseEvent, Refusal> {
    let found = world
        .trade
        .hanse
        .commissions
        .get(&commission)
        .copied()
        .ok_or(Refusal::NotAllowed("Diesen Auftrag gibt es nicht"))?;
    let Some((taker, route)) = found.taken.filter(|(taker, _)| *taker == player) else {
        return Err(Refusal::NotAllowed("Diesen Auftrag hast du nicht angenommen"));
    };
    transfer(world, terms, taker, found.issuer, found.advance)?;
    close(world, terms, route);
    world.trade.hanse.commissions.remove(&commission);
    *world.trade.hanse.breaches.entry(taker).or_insert(0) += 1;
    Ok(HanseEvent::Broken { player, commission })
}

fn grant(
    world: &mut World,
    terms: &Terms<'_>,
    player: PlayerId,
    market: SystemRef,
    good: Good,
    holder: PlayerId,
) -> Result<HanseEvent, Refusal> {
    super::seated(world, holder)?;
    if owner(world, market) != Some(player) {
        return Err(Refusal::NotAllowed("Nur der Besitzer des Markts vergibt Rechte"));
    }
    if right(world, terms, market, good).is_some() {
        return Err(Refusal::NotAllowed(
            "Auf diese Ware gibt es hier schon ein Exklusivrecht",
        ));
    }
    let until = GameMs(terms.moment().0 + terms.value(Param::TradeRightMs));
    world.trade.hanse.rights.push(Right {
        market,
        good,
        holder,
        until,
    });
    let made = monopoly(world, terms, holder, good);
    if made && !world.trade.hanse.stirred.contains(&(holder, good)) {
        world.trade.hanse.stirred.push((holder, good));
        let weight = -terms.value(Param::TradeMonopolyUnrest);
        for place in touched(world, terms, holder, good) {
            politics::remember(world, terms.settings(), place, Cause::Monopoly, weight, terms.moment());
        }
    }
    Ok(HanseEvent::Granted {
        player,
        market,
        good,
        holder,
        monopoly: made,
    })
}

fn take(
    world: &mut World,
    terms: &Terms<'_>,
    player: PlayerId,
    commission: u32,
    from: Place,
) -> Result<HanseEvent, Refusal> {
    let found = world
        .trade
        .hanse
        .commissions
        .get(&commission)
        .copied()
        .ok_or(Refusal::NotAllowed("Diesen Auftrag gibt es nicht"))?;
    if found.taken.is_some() {
        return Err(Refusal::NotAllowed("Dieser Auftrag ist schon vergeben"));
    }
    if found.issuer == player {
        return Err(Refusal::NotAllowed("Das ist dein eigener Auftrag"));
    }
    let route = super::routes::open(
        world,
        terms,
        player,
        from,
        Target::World(found.destination),
        found.good,
        found.cargo,
    )?;
    if let Err(refusal) = transfer(world, terms, found.issuer, player, found.advance) {
        close(world, terms, route);
        return Err(refusal);
    }
    let until = GameMs(terms.moment().0 + terms.value(Param::TradeCommissionMs));
    if let Some(stored) = world.trade.hanse.commissions.get_mut(&commission) {
        stored.taken = Some((player, route));
        stored.until = until;
    }
    let name = format!(
        "Auftrag nach {}",
        super::routes::target_name(world, &Target::World(found.destination))
    );
    if let Some(stored) = world.trade.routes.get_mut(&route) {
        stored.name = name;
    }
    Ok(HanseEvent::Taken {
        player,
        commission,
        route,
        advance: found.advance,
    })
}

/// Closes a route and puts what it carries back home.
pub fn close(world: &mut World, terms: &Terms<'_>, id: u32) {
    if let Some(closed) = world.trade.routes.remove(&id) {
        put_back(world, terms, &closed);
    }
}

fn put_back(world: &mut World, terms: &Terms<'_>, closed: &Route) {
    match closed.stage {
        Leg::Outbound { cargo, .. } => {
            unload(world, terms, closed.from, closed.good, cargo);
        }
        Leg::Inbound { proceeds, returned, .. } => {
            unload(world, terms, closed.from, Good::Adamant, proceeds);
            unload(world, terms, closed.from, closed.good, returned);
        }
    }
}

/// Drops the rights and commissions whose time is over.
pub fn tidy(world: &mut World, terms: &Terms<'_>) {
    let moment = terms.moment();
    let hanse = &mut world.trade.hanse;
    hanse.rights.retain(|found| found.until > moment);
    hanse
        .commissions
        .retain(|_, found| found.taken.is_none() || found.until > moment);
    let kept: Vec<(PlayerId, Good)> = hanse
        .stirred
        .clone()
        .into_iter()
        .filter(|(holder, good)| !held(world, terms, *holder, *good).is_empty())
        .collect();
    world.trade.hanse.stirred = kept;
}
