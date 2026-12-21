//! Trade, convoys, pirates and supply (okf/features/trade-convoys-pirates.md,
//! build plan B1): the Börse of the Hanse with its Kurs and the offers of the
//! players, fixed routes run by convoys again and again, one-off flights,
//! pirate areas that take a share of the cargo, escorts, detours, the
//! convoy insurance, the tolls and the price memory of the markets, the
//! automatic supply by a minimum stock and the consumers of fuel cells that
//! a fleet registers.
//!
//! Like the ticks of the worlds, a trip is no event: it follows from the
//! time. `World::advance` stops at every moment a convoy is due
//! ([`next_due`]) and settles it ([`settle`]); the commands of the players
//! are events.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};

use crate::rng::Rng;
use crate::universe::{Good, PER_MILLE, Place, Rates, SystemRef};
use crate::world::{PlayerId, Refusal, World};

pub mod command;
pub mod exchange;
pub mod firm;
pub mod hanse;
pub mod league;
pub mod marks;
pub mod money;
pub mod raid;
pub mod routes;

pub use command::{TradeCommand, TradeEvent};
pub use raid::regard;

/// One hundred: the unit of tolls and shown shares in %.
pub const PERCENT: i64 = 100;

/// The trade of a round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Trade {
    /// What each realm has for trade.
    #[serde(default)]
    pub realms: BTreeMap<PlayerId, Ledger>,
    /// The routes by number.
    #[serde(default)]
    pub routes: BTreeMap<u32, Route>,
    /// The one-off flights by number.
    #[serde(default)]
    pub flights: BTreeMap<u32, Flight>,
    /// The offers at the Börse by number.
    #[serde(default)]
    pub offers: BTreeMap<u32, Offer>,
    /// The Kurs of the Hanse per raw resource.
    #[serde(default)]
    pub kurs: BTreeMap<Good, Kurs>,
    /// The markets that have a toll or a memory: one per system (§91 K1).
    #[serde(default)]
    pub markets: BTreeMap<SystemRef, Market>,
    /// The pirate areas by number.
    #[serde(default)]
    pub areas: BTreeMap<u32, PirateArea>,
    /// What eats fuel cells away from the worlds (fleets), by key.
    #[serde(default)]
    pub consumers: BTreeMap<String, Consumer>,
    /// The letters of credit of the Hanse by realm.
    #[serde(default)]
    pub credits: BTreeMap<PlayerId, money::Credit>,
    /// The futures on Richtquarz by number.
    #[serde(default)]
    pub deals: BTreeMap<u32, money::Deal>,
    /// How a realm regards another, 0–100, where it was moved (by raiding
    /// the nest it protects); else `trade.regard_start`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub regard: BTreeMap<PlayerId, BTreeMap<PlayerId, i64>>,
    /// Until when a fleet that raided a nest is tired (by fleet number); a
    /// fleet is rested again at that moment.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tired: BTreeMap<u32, GameMs>,
    /// The last number given to a route, flight, offer or area.
    #[serde(default)]
    pub last_id: u32,
    /// The last check of the automatic supply.
    #[serde(default)]
    pub checked: GameMs,
    /// Rights, posts, commissions and expertise (§91).
    #[serde(default)]
    pub hanse: Box<hanse::Hanse>,
}

/// The trade of one realm.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ledger {
    /// The freighters (Frachtläufer) the realm has.
    pub freighters: i64,
    /// The escort ships the realm can put on routes.
    pub escorts: i64,
    /// The minimum stock per good that the automatic supply keeps on every
    /// own world.
    #[serde(default)]
    pub minimum: BTreeMap<Good, i64>,
    /// The instalments of letters of credit the realm missed: its standing
    /// with the Hanse.
    #[serde(default)]
    pub missed: i64,
}

/// Where a route ends.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Target {
    /// A world, own (supply) or foreign (profit).
    World(Place),
    /// A consumer such as a fleet, by key.
    Consumer(String),
}

/// Where a convoy of a route is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Leg {
    /// Loaded, on the way to the target.
    Outbound {
        /// When it arrives.
        arrives: GameMs,
        /// What it carries.
        cargo: i64,
    },
    /// On the way home with the proceeds.
    Inbound {
        /// When it is back and loads again.
        returns: GameMs,
        /// The Adamant it brings: sale and payout of the insurance.
        proceeds: i64,
        /// The cargo it brings back unsold (an exclusive right of another, an embargo).
        #[serde(default)]
        returned: i64,
    },
}

/// One trip of a route, as the owner learns of it.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Trip {
    /// When the convoy arrived.
    pub arrived: GameMs,
    /// What it carried.
    pub cargo: i64,
    /// What arrived.
    pub delivered: i64,
    /// What the pirates took.
    pub lost: i64,
    /// The Adamant of the sale after toll and fee.
    pub earned: i64,
    /// The toll paid.
    pub toll: i64,
    /// What the insurance pays.
    pub payout: i64,
    /// The pirate area it lost cargo in.
    pub area: Option<u32>,
    /// Whether an exclusive right of another realm kept it from selling.
    #[serde(default)]
    pub barred: bool,
    /// What the captains of a letter of marque took (B2).
    #[serde(default)]
    pub seized: i64,
    /// The realm whose letter of marque raided it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub privateer: Option<PlayerId>,
    /// What the market did not buy because of an embargo.
    #[serde(default)]
    pub unsold: i64,
}

/// A fixed route between two markets, run by a convoy again and again.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Route {
    /// The owner.
    pub owner: PlayerId,
    /// The name („Aschenweg“).
    pub name: String,
    /// The own world it loads at.
    pub from: Place,
    /// Where it goes.
    pub target: Target,
    /// The good.
    pub good: Good,
    /// The cargo of one trip.
    pub load: i64,
    /// The freighters bound to it.
    pub freighters: i64,
    /// Whether an escort ship flies with it.
    pub escorted: bool,
    /// Whether it flies around the pirate areas.
    pub detour: bool,
    /// Whether the Hanse insures it.
    pub insured: bool,
    /// Where the convoy is.
    pub stage: Leg,
    /// The last trip that arrived.
    pub last: Option<Trip>,
}

/// What a one-off flight is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Errand {
    /// Sent by the player (Versorgungsflug).
    Shipment,
    /// Sent by the automatic supply; it loses the shrinkage.
    Supply,
    /// Brings what was bought at the Börse.
    Exchange,
}

/// A one-off flight of freighters.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Flight {
    /// The owner.
    pub owner: PlayerId,
    /// What it is for.
    pub errand: Errand,
    /// Where it started.
    pub from: Place,
    /// Where it unloads.
    pub destination: Place,
    /// The good.
    pub good: Good,
    /// How much.
    pub amount: i64,
    /// The freighters bound to it.
    pub freighters: i64,
    /// When it started.
    pub departed: GameMs,
    /// When it arrives.
    pub arrives: GameMs,
    /// Whether it was called back.
    pub recalled: bool,
    /// The destination it gave up when it was called back.
    #[serde(default)]
    pub abandoned: Option<Place>,
}

/// An offer at the Börse: goods set aside for a price in another good.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Offer {
    /// Who offers.
    pub owner: PlayerId,
    /// The world the goods lie on.
    pub world: Place,
    /// What is given.
    pub give: Good,
    /// How much.
    pub give_amount: i64,
    /// What is wanted.
    pub take: Good,
    /// How much.
    pub take_amount: i64,
    /// When it is withdrawn by itself.
    pub expires: GameMs,
}

/// The Kurs of a raw resource at the Börse of the Hanse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Kurs {
    /// ‰ of the base value.
    pub permille: i64,
    /// When it was last moved.
    pub moved: GameMs,
}

/// A market: a system whose owner sets a toll; it remembers what it gets.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Market {
    /// The toll in %, if the owner set one.
    pub toll: Option<i64>,
    /// How sated the market is per good (‰ off the price), and when.
    #[serde(default)]
    pub saturation: BTreeMap<Good, (i64, GameMs)>,
}

/// An area where pirates roam (§84).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PirateArea {
    /// The name.
    pub name: String,
    /// The system at its centre.
    pub centre: SystemRef,
    /// Its radius in map units.
    pub radius: i64,
    /// The share of the cargo it takes (‰).
    pub pressure: i64,
    /// The realm that holds its hand over it (a letter of marque) and gets a
    /// share of the loot.
    pub patron: Option<PlayerId>,
}

/// Something away from the worlds that eats fuel cells: a fleet registers
/// itself here (build plan B2) and is supplied by a route.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Consumer {
    /// The owner.
    pub owner: PlayerId,
    /// The name („Raubgeschwader“).
    pub name: String,
    /// Where it stands.
    pub system: SystemRef,
    /// Fuel cells per tick.
    pub need: i64,
    /// Fuel cells on board at `counted`.
    pub store: i64,
    /// When the store was counted.
    pub counted: GameMs,
}

/// Numbers of trade at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Terms<'set> {
    settings: &'set Settings,
    moment: GameMs,
}

impl Terms<'_> {
    /// The numbers of `settings` at `moment`.
    #[must_use]
    pub fn new(settings: &Settings, moment: GameMs) -> Terms<'_> {
        Terms { settings, moment }
    }

    /// One number.
    #[must_use]
    pub fn value(&self, param: Param) -> i64 {
        self.settings.value(param, self.moment)
    }

    /// The moment.
    #[must_use]
    pub fn moment(&self) -> GameMs {
        self.moment
    }

    /// The settings.
    #[must_use]
    pub fn settings(&self) -> &Settings {
        self.settings
    }

    /// The value of one unit of `good` in ‰ Adamant: the raw resources and
    /// Nahrung by number, a made good as its inputs times the markup.
    #[must_use]
    pub fn worth(&self, good: Good) -> i64 {
        match good {
            Good::Adamant => self.value(Param::TradeValueAdamant),
            Good::Psikristall => self.value(Param::TradeValuePsikristall),
            Good::Promethium => self.value(Param::TradeValuePromethium),
            Good::Food => self.value(Param::TradeValueFood),
            made => {
                let inputs: i64 = made
                    .inputs()
                    .iter()
                    .map(|input| self.worth(*input))
                    .sum::<i64>()
                    .saturating_mul(self.value(Param::WorldsWorkshopInput));
                inputs.saturating_mul(self.value(Param::TradeMadeMarkupPermille)) / PER_MILLE
            }
        }
    }

    /// The Adamant `amount` of `good` is worth.
    #[must_use]
    pub fn worth_of(&self, good: Good, amount: i64) -> i64 {
        amount.saturating_mul(self.worth(good)) / PER_MILLE
    }

    /// The freighters `amount` needs.
    #[must_use]
    pub fn freighters_for(&self, amount: i64) -> i64 {
        let capacity = self.value(Param::TradeFreighterCapacity).max(1);
        (amount.max(0) + capacity - 1) / capacity
    }
}

/// `part` of `whole` in ‰.
#[must_use]
pub fn share(part: i64, whole: i64) -> i64 {
    if whole <= 0 {
        0
    } else {
        part.saturating_mul(PER_MILLE) / whole
    }
}

/// `amount` cut to `permille` ‰.
#[must_use]
pub fn scaled(amount: i64, permille: i64) -> i64 {
    amount.saturating_mul(permille) / PER_MILLE
}

impl Trade {
    /// A new number for a route, flight, offer or area.
    pub fn next_id(&mut self) -> u32 {
        self.last_id += 1;
        self.last_id
    }

    /// The ledger of `player`.
    #[must_use]
    pub fn ledger(&self, player: PlayerId) -> Ledger {
        self.realms.get(&player).cloned().unwrap_or_default()
    }

    /// The freighters of `player` not bound to a route or a flight.
    #[must_use]
    pub fn free_freighters(&self, player: PlayerId) -> i64 {
        let bound: i64 = self
            .routes
            .values()
            .filter(|route| route.owner == player)
            .map(|route| route.freighters)
            .chain(
                self.flights
                    .values()
                    .filter(|flight| flight.owner == player)
                    .map(|flight| flight.freighters),
            )
            .sum();
        self.ledger(player).freighters - bound
    }

    /// The escorts of `player` not flying with a route.
    #[must_use]
    pub fn free_escorts(&self, player: PlayerId) -> i64 {
        let bound = self
            .routes
            .values()
            .filter(|route| route.owner == player && route.escorted)
            .count();
        self.ledger(player).escorts - i64::try_from(bound).unwrap_or(i64::MAX)
    }

    /// Gives a new realm its freighters and escorts.
    pub fn found(&mut self, terms: &Terms<'_>, player: PlayerId) {
        self.realms.entry(player).or_insert_with(|| Ledger {
            freighters: terms.value(Param::TradeStartFreighters),
            escorts: terms.value(Param::TradeStartEscorts),
            minimum: BTreeMap::new(),
            missed: 0,
        });
    }

    /// Draws the pirate areas of a new universe.
    pub fn draw_areas(&mut self, terms: &Terms<'_>, world_systems: &BTreeMap<SystemRef, crate::universe::StarSystem>) {
        let seed = u64::try_from(terms.value(Param::UniverseSeed)).unwrap_or(0);
        let mut random = Rng::new(seed.wrapping_add(1));
        let per_galaxy = terms.value(Param::TradePirateAreasPerGalaxy);
        let (lowest, highest) = (
            terms.value(Param::TradePiratePressureMin),
            terms.value(Param::TradePiratePressureMax),
        );
        let mut galaxies: BTreeMap<u32, Vec<SystemRef>> = BTreeMap::new();
        for here in world_systems.keys() {
            galaxies.entry(here.galaxy).or_default().push(*here);
        }
        for systems in galaxies.values() {
            let count = u64::try_from(systems.len()).unwrap_or(0);
            for _ in 0..per_galaxy {
                if count == 0 {
                    break;
                }
                let centre = systems[usize::try_from(random.below(count)).unwrap_or(0)];
                let spread = u64::try_from((highest - lowest).max(0) + 1).unwrap_or(1);
                let pressure = lowest + i64::try_from(random.below(spread)).unwrap_or(0);
                let id = self.next_id();
                self.areas.insert(
                    id,
                    PirateArea {
                        name: format!("Piratengebiet bei {centre}"),
                        centre,
                        radius: terms.value(Param::TradePirateRadius),
                        pressure,
                        patron: None,
                    },
                );
            }
        }
    }

    /// The toll of the market of the system of `place` in %.
    #[must_use]
    pub fn toll(&self, terms: &Terms<'_>, place: Place) -> i64 {
        self.markets
            .get(&place.system_ref())
            .and_then(|market| market.toll)
            .unwrap_or_else(|| terms.value(Param::TradeTollDefaultPercent))
    }

    /// How sated the market of the system of `place` is with `good` (‰ off the price) at
    /// the moment of `terms`.
    #[must_use]
    pub fn saturation(&self, terms: &Terms<'_>, place: Place, good: Good) -> i64 {
        let Some((level, since)) = self
            .markets
            .get(&place.system_ref())
            .and_then(|market| market.saturation.get(&good))
        else {
            return 0;
        };
        let hours = hours_between(*since, terms.moment());
        (level - hours.saturating_mul(terms.value(Param::TradeSaturationDecayPerHour))).max(0)
    }

    fn sate(&mut self, terms: &Terms<'_>, place: Place, good: Good, delivered: i64) {
        let current = self.saturation(terms, place, good);
        let capacity = terms.value(Param::TradeFreighterCapacity).max(1);
        let rise = delivered.saturating_mul(terms.value(Param::TradeSaturationPerLoad)) / capacity;
        let level = (current + rise).min(terms.value(Param::TradeSaturationMaxPermille));
        self.markets
            .entry(place.system_ref())
            .or_default()
            .saturation
            .insert(good, (level, terms.moment()));
    }
}

/// Whole hours of game time from `since` to `until`.
#[must_use]
pub fn hours_between(since: GameMs, until: GameMs) -> i64 {
    (until.0 - since.0).max(0) / hour_ms()
}

/// The milliseconds of an hour.
#[must_use]
pub fn hour_ms() -> i64 {
    i64::try_from(std::time::Duration::from_hours(1).as_millis()).unwrap_or(i64::MAX)
}

/// The map coordinates of a system.
#[must_use]
pub fn star(world: &World, system: SystemRef) -> Option<(i64, i64)> {
    world
        .universe
        .systems
        .get(&system)
        .map(|found| (found.east, found.south))
}

/// The distance of two systems in whole map units.
#[must_use]
pub fn distance(world: &World, start: SystemRef, finish: SystemRef) -> Option<i64> {
    let (east, south) = star(world, start)?;
    let (other_east, other_south) = star(world, finish)?;
    let (across, down) = (i128::from(other_east - east), i128::from(other_south - south));
    let squared = across * across + down * down;
    Some(i64::try_from(squared.isqrt()).unwrap_or(i64::MAX))
}

/// The flight time of a convoy from `start` to `finish`.
#[must_use]
pub fn travel_ms(world: &World, terms: &Terms<'_>, start: SystemRef, finish: SystemRef) -> Option<i64> {
    let length = distance(world, start, finish)?;
    Some(
        length
            .saturating_mul(terms.value(Param::TradeTravelMsPerUnit))
            .max(terms.value(Param::TradeTravelMinMs)),
    )
}

/// Puts `amount` of `good` into the store of the world on `place`; what does
/// not fit is lost. Returns what went in.
pub fn unload(world: &mut World, terms: &Terms<'_>, place: Place, good: Good, amount: i64) -> i64 {
    let rates = Rates::valid_at(terms.settings(), terms.moment());
    let Some(planet) = world.universe.planets.get_mut(&place) else {
        return 0;
    };
    let room = (planet.store(good, &rates) - planet.stock_of(good)).max(0);
    let stored = amount.clamp(0, room);
    *planet.stock.entry(good).or_insert(0) += stored;
    stored
}

/// Takes up to `amount` of `good` from the world on `place`; returns what it
/// took.
pub fn load(world: &mut World, place: Place, good: Good, amount: i64) -> i64 {
    let Some(planet) = world.universe.planets.get_mut(&place) else {
        return 0;
    };
    let taken = amount.clamp(0, planet.stock_of(good));
    *planet.stock.entry(good).or_insert(0) -= taken;
    taken
}

/// The next moment something of trade is due, if any.
#[must_use]
pub fn next_due(world: &World, settings: &Settings) -> Option<GameMs> {
    let trade = &world.trade;
    let routes = trade.routes.values().map(|route| match route.stage {
        Leg::Outbound { arrives, .. } => arrives,
        Leg::Inbound { returns, .. } => returns,
    });
    let flights = trade.flights.values().map(|flight| flight.arrives);
    let offers = trade.offers.values().map(|offer| offer.expires);
    let check = trade
        .realms
        .values()
        .any(|ledger| ledger.minimum.values().any(|amount| *amount > 0))
        .then(|| {
            let every = settings.value(Param::TradeAutoCheckMs, trade.checked).max(1);
            GameMs(trade.checked.0 + every)
        });
    routes
        .chain(flights)
        .chain(offers)
        .chain(check)
        .chain(money::next_due(world))
        .min()
}

/// Settles everything of trade that is due by `moment`, in the order it is
/// due.
pub fn settle(world: &mut World, settings: &Settings, moment: GameMs) {
    let terms = Terms::new(settings, moment);
    let routes: Vec<u32> = world
        .trade
        .routes
        .iter()
        .filter(|(_, route)| match route.stage {
            Leg::Outbound { arrives, .. } => arrives <= moment,
            Leg::Inbound { returns, .. } => returns <= moment,
        })
        .map(|(id, _)| *id)
        .collect();
    for id in routes {
        routes::step(world, &terms, id);
    }
    let flights: Vec<u32> = world
        .trade
        .flights
        .iter()
        .filter(|(_, flight)| flight.arrives <= moment)
        .map(|(id, _)| *id)
        .collect();
    for id in flights {
        if let Some(flight) = world.trade.flights.remove(&id) {
            let amount = if flight.errand == Errand::Supply && !flight.recalled {
                flight.amount - scaled(flight.amount, terms.value(Param::TradeAutoLossPermille))
            } else {
                flight.amount
            };
            unload(world, &terms, flight.destination, flight.good, amount);
        }
    }
    let offers: Vec<u32> = world
        .trade
        .offers
        .iter()
        .filter(|(_, offer)| offer.expires <= moment)
        .map(|(id, _)| *id)
        .collect();
    for id in offers {
        if let Some(offer) = world.trade.offers.remove(&id) {
            unload(world, &terms, offer.world, offer.give, offer.give_amount);
        }
    }
    money::settle(world, &terms);
    hanse::tidy(world, &terms);
    let every = terms.value(Param::TradeAutoCheckMs).max(1);
    if world.trade.checked.0 + every <= moment.0 {
        world.trade.checked = moment;
        routes::supply(world, &terms);
    }
}

/// Lets a fleet (build plan B2) take fuel cells from trade: it registers as a
/// consumer at `at` with `need` per tick.
pub fn register(world: &mut World, consumer_key: &str, consumer: Consumer) {
    world.trade.consumers.insert(consumer_key.to_owned(), consumer);
}

/// The fuel cells a consumer has at `moment`, and how many ticks they last.
#[must_use]
pub fn consumer_store(consumer: &Consumer, settings: &Settings, moment: GameMs) -> (i64, Option<i64>) {
    let tick = settings.value(Param::ClockTickMs, moment).max(1);
    let ticks = (moment.0 - consumer.counted.0).max(0) / tick;
    let left = (consumer.store - consumer.need.saturating_mul(ticks)).max(0);
    let lasts = (consumer.need > 0).then(|| left / consumer.need);
    (left, lasts)
}

/// Whether a route supplies the consumer `key` (build plan B2 reads it).
#[must_use]
pub fn supplied(world: &World, consumer_key: &str) -> bool {
    let by_route = world
        .trade
        .routes
        .values()
        .any(|route| route.target == Target::Consumer(consumer_key.to_owned()));
    // a trading post for supply in its system feeds it too (§91)
    let by_post = world.trade.consumers.get(consumer_key).is_some_and(|consumer| {
        hanse::post(world, consumer.owner, consumer.system).is_some_and(|found| found.effect == hanse::Effect::Supply)
    });
    by_route || by_post
}

/// Checks that `player` sits in the round.
///
/// # Errors
///
/// Refuses an unknown seat.
pub fn seated(world: &World, player: PlayerId) -> Result<(), Refusal> {
    if world.players.contains_key(&player) {
        Ok(())
    } else {
        Err(Refusal::UnknownPlayer)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod firm_tests;
#[cfg(test)]
mod hanse_tests;
#[cfg(test)]
mod league_tests;
#[cfg(test)]
mod republic_tests;
