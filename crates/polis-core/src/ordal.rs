//! Ordal, the one glass world of the miners, and its Richtquarz (section 89
//! of the ideas, okf/features/gates-ordal.md): who holds it, how hard it is
//! mined, the unrest of the miners and their uprising, the stock of each
//! realm and the price the guild of navigators pays.
//!
//! Only navigators use Richtquarz: for the bridges between galaxies. Every
//! realm may buy, hoard and sell it; hoarded Richtquarz decays.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};

use crate::gates::chronicle::What;
use crate::gates::guild::{self, GuildId};
use crate::gates::{Entry, Span, drift, milli, per_pulse, purse, share_of};
use crate::politics::Form;
use crate::rng::Rng;
use crate::universe::{Good, PER_MILLE, Place, Price};
use crate::world::{PlayerId, Refusal, World};

/// Who holds Ordal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Holder {
    /// Nobody yet.
    #[default]
    Free,
    /// A realm.
    Realm(PlayerId),
    /// The Schürferbund von Ordal, the sixth house, after a won uprising.
    Bund,
}

/// How hard Ordal is mined.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Pace {
    /// Few units, falling unrest.
    Gentle,
    /// The usual.
    #[default]
    Usual,
    /// Many units, rising unrest and Raubbau.
    Hard,
}

impl Pace {
    /// Every pace.
    pub const ALL: &[Pace] = &[Pace::Gentle, Pace::Usual, Pace::Hard];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Pace::Gentle => "sanft",
            Pace::Usual => "üblich",
            Pace::Hard => "hart",
        }
    }

    /// Units a week.
    #[must_use]
    pub fn units(self, settings: &Settings, moment: GameMs) -> i64 {
        settings.value(
            match self {
                Pace::Gentle => Param::OrdalMiningGentle,
                Pace::Usual => Param::OrdalMiningUsual,
                Pace::Hard => Param::OrdalMiningHard,
            },
            moment,
        )
    }

    /// The change of unrest a week, before Raubbau and grudges.
    #[must_use]
    pub fn unrest(self, settings: &Settings, moment: GameMs) -> i64 {
        match self {
            Pace::Gentle => -settings.value(Param::OrdalUnrestGentle, moment),
            Pace::Usual => settings.value(Param::OrdalUnrestUsual, moment),
            Pace::Hard => settings.value(Param::OrdalUnrestHard, moment),
        }
    }

    fn cost_factor(self, settings: &Settings, moment: GameMs) -> i64 {
        settings.value(
            match self {
                Pace::Gentle => Param::OrdalCostGentle,
                Pace::Usual => Param::OrdalCostUsual,
                Pace::Hard => Param::OrdalCostHard,
            },
            moment,
        )
    }
}

/// A way to calm the miners (section 6: force, money, a say, secrecy, the
/// guild).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Means {
    /// A garrison: costs Adamant, leaves a grudge.
    Garrison,
    /// A share for the miners: every unit costs more from then on.
    Share,
    /// A council of elders: hard mining is no longer allowed.
    Elders,
    /// Find the ringleaders: may fail and anger them.
    Ringleaders,
    /// A shared mission of the guild, only during the uprising.
    Guild,
}

impl Means {
    /// Every means.
    pub const ALL: &[Means] = &[
        Means::Garrison,
        Means::Share,
        Means::Elders,
        Means::Ringleaders,
        Means::Guild,
    ];
}

/// A buyer of Richtquarz besides the main guild.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Buyer {
    /// The Freie Lotsen, a second guild of navigators.
    Lotsen,
    /// Kaltmark, a house that hoards to keep the price high.
    Kaltmark,
}

/// The guild's answer to a price.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Answer {
    /// A contract at this price.
    Accepted,
    /// A counter offer.
    Countered(i64),
    /// No deal.
    Refused,
}

/// A siege of Ordal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Siege {
    /// Who besieges.
    pub player: PlayerId,
    /// When Ordal falls.
    pub ends: GameMs,
}

/// The state of Ordal in a round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ordal {
    /// Where it lies; `None` before the universe exists.
    pub place: Option<Place>,
    /// Who holds it.
    pub holder: Holder,
    /// How hard it is mined.
    pub pace: Pace,
    /// The Raubbau surcharge on the mining cost (‰).
    pub raubbau: i64,
    /// The unrest of the miners (milli-points).
    pub unrest: i64,
    /// Since when the miners have risen.
    pub rising: Option<GameMs>,
    /// Grudges: each adds unrest every week.
    pub grudges: i64,
    /// Whether a council of elders sits (no hard mining).
    pub elders: bool,
    /// Whether the miners get a share (dearer units).
    pub share: bool,
    /// The price of the contract with the main guild.
    pub contract: Option<i64>,
    /// A counter offer of the guild.
    pub counter: Option<i64>,
    /// Richtquarz of each realm (milli-units).
    pub stock: BTreeMap<PlayerId, i64>,
    /// Richtquarz of the Schürferbund (milli-units).
    pub bund: i64,
    /// Since when the contract price lies under the fair price.
    #[serde(default)]
    pub underpaid: Option<GameMs>,
    /// The last delivery to the main guild under contract: milli-units of
    /// Richtquarz and the Adamant paid for them.
    #[serde(default)]
    pub delivered: Option<(i64, i64)>,
    /// A siege under way.
    pub siege: Option<Siege>,
    /// Uprisings so far.
    pub uprisings: u32,
}

/// A command of Ordal.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case", tag = "order")]
pub enum Order {
    /// Occupy Ordal: at once when free, else by a siege.
    Occupy {
        /// Who.
        player: PlayerId,
    },
    /// Set how hard Ordal is mined.
    Mine {
        /// The holder.
        player: PlayerId,
        /// The pace.
        pace: Pace,
    },
    /// Name a price to the main guild.
    Offer {
        /// The holder.
        player: PlayerId,
        /// Adamant per unit.
        price: i64,
    },
    /// Take the guild's counter offer.
    Accept {
        /// The holder.
        player: PlayerId,
    },
    /// Sell a batch to another buyer.
    Sell {
        /// Who sells.
        player: PlayerId,
        /// To whom.
        buyer: Buyer,
    },
    /// Calm the miners.
    Calm {
        /// The holder.
        player: PlayerId,
        /// How.
        means: Means,
    },
}

/// What a command of Ordal did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case", tag = "happening")]
pub enum Happening {
    /// Ordal was taken.
    Occupied {
        /// The new holder.
        player: PlayerId,
    },
    /// A siege began; the holder is warned.
    Besieged {
        /// Who besieges.
        player: PlayerId,
        /// When Ordal falls.
        ends: GameMs,
    },
    /// The pace changed.
    Paced {
        /// The holder.
        player: PlayerId,
        /// The pace.
        pace: Pace,
    },
    /// A price was offered.
    Offered {
        /// The holder.
        player: PlayerId,
        /// Adamant per unit.
        price: i64,
        /// The answer of the guild.
        answer: Answer,
    },
    /// A batch was sold.
    Sold {
        /// Who sold.
        player: PlayerId,
        /// To whom.
        buyer: Buyer,
        /// Units.
        units: i64,
        /// Adamant per unit.
        price: i64,
        /// Standing lost with the main guild.
        standing: i64,
    },
    /// The miners were calmed, or not.
    Calmed {
        /// The holder.
        player: PlayerId,
        /// How.
        means: Means,
        /// The change of unrest in points.
        change: i64,
        /// What it cost.
        price: Price,
    },
}

/// Places Ordal in the middle galaxy, in the system nearest its centre, on an
/// orbit beyond the ordinary worlds.
pub fn found(world: &mut World, settings: &Settings, moment: GameMs) {
    let galaxies: Vec<u32> = world.universe.galaxies.keys().copied().collect();
    let Some(galaxy) = galaxies.get(0_usize.midpoint(galaxies.len())).copied() else {
        return;
    };
    let Some(centre) = drift::centre(&world.universe, galaxy) else {
        return;
    };
    let nearest = world
        .universe
        .systems
        .iter()
        .filter(|(system, _)| system.galaxy == galaxy)
        .min_by_key(|(_, star)| drift::length(star.east - centre.0, star.south - centre.1))
        .map(|(system, _)| *system);
    let Some(system) = nearest else { return };
    let orbit = u32::try_from(settings.value(Param::UniverseOrbits, moment) + 1).unwrap_or(u32::MAX);
    world.ordal = Ordal {
        place: Some(Place {
            galaxy: system.galaxy,
            system: system.system,
            position: orbit,
        }),
        unrest: milli(settings.value(Param::OrdalUnrestStart, moment)),
        ..Ordal::default()
    };
}

/// The price the main guild holds fair at `moment`, in Adamant per unit:
/// more when its bridges lose alignment, less during a drift conjunction.
/// The Börse trades futures at this price (section 90).
#[must_use]
pub fn spot_price(world: &World, settings: &Settings, moment: GameMs) -> i64 {
    let value = |param| settings.value(param, moment);
    let full = milli(value(Param::GatesFull));
    let weakest = world
        .gates
        .gates
        .values()
        .filter(|gate| gate.is_open() && gate.span == Span::Bridge && gate.keeper == guild::MAIN)
        .map(crate::gates::Gate::weakest)
        .min()
        .unwrap_or(full);
    let missing = (full - weakest) / PER_MILLE;
    let fair = share_of(
        value(Param::OrdalFairPrice),
        PER_MILLE + missing * value(Param::OrdalFairPerPoint),
    );
    if drift::current(&world.universe, settings, moment).is_some() {
        share_of(fair, PER_MILLE - value(Param::GatesConjunctionPriceCut))
    } else {
        fair
    }
}

/// Moves `amount` units of Richtquarz from the stock of `from` to `to`.
///
/// # Errors
///
/// Refuses an unknown player, a negative amount and more than `from` holds.
pub fn transfer(world: &mut World, from: PlayerId, receiver: PlayerId, amount: i64) -> Result<(), Refusal> {
    if !world.players.contains_key(&from) || !world.players.contains_key(&receiver) {
        return Err(Refusal::UnknownPlayer);
    }
    let moved = milli(amount);
    if amount < 0 || world.ordal.stock.get(&from).copied().unwrap_or(0) < moved {
        return Err(Refusal::Forbidden("Zu wenig Richtquarz im Lager".to_owned()));
    }
    *world.ordal.stock.entry(from).or_default() -= moved;
    *world.ordal.stock.entry(receiver).or_default() += moved;
    Ok(())
}

/// The mining cost of one unit at `moment`: the base times the pace, the
/// Raubbau and the share of the miners.
#[must_use]
pub fn unit_cost(ordal: &Ordal, settings: &Settings, moment: GameMs) -> i64 {
    let base = settings.value(Param::OrdalCostBase, moment);
    let paced = share_of(base, ordal.pace.cost_factor(settings, moment));
    let robbed = share_of(paced, PER_MILLE + ordal.raubbau);
    if ordal.share {
        share_of(robbed, PER_MILLE + settings.value(Param::OrdalShareCost, moment))
    } else {
        robbed
    }
}

/// The change of unrest a week at the current pace, in points.
#[must_use]
pub fn weekly_unrest(ordal: &Ordal, settings: &Settings, moment: GameMs) -> i64 {
    if ordal.holder == Holder::Free {
        return 0;
    }
    let pace = if ordal.holder == Holder::Bund {
        Pace::Gentle
    } else {
        ordal.pace
    };
    let robbed = if ordal.raubbau >= settings.value(Param::OrdalRaubbauHigh, moment) {
        settings.value(Param::OrdalUnrestRaubbau, moment)
    } else {
        0
    };
    pace.unrest(settings, moment) + robbed + ordal.grudges * settings.value(Param::OrdalUnrestGrudge, moment)
}

/// Buys up to `wanted` milli-units of Richtquarz for `buyer`: from the holder
/// under contract at the contract price, then from the Schürferbund at the
/// fair price, as far as the guild's purse reaches.
pub fn restock(world: &mut World, settings: &Settings, moment: GameMs, buyer: GuildId, wanted: i64) {
    let fair = spot_price(world, settings, moment);
    if let (Holder::Realm(seller), Some(price)) = (world.ordal.holder, world.ordal.contract) {
        let held = world.ordal.stock.get(&seller).copied().unwrap_or(0);
        let bought = purchase(world, buyer, wanted.min(held), price);
        *world.ordal.stock.entry(seller).or_default() -= bought;
        let paid = bought.saturating_mul(price) / PER_MILLE;
        purse::credit(world, seller, Good::Adamant, paid);
        if bought > 0 {
            world.ordal.delivered = Some((bought, paid));
        }
        return;
    }
    if world.ordal.holder == Holder::Bund {
        let bought = purchase(world, buyer, wanted.min(world.ordal.bund), fair);
        world.ordal.bund -= bought;
    }
}

/// The guild `buyer` pays for up to `amount` milli-units at `price`; returns
/// what it got.
fn purchase(world: &mut World, buyer: GuildId, amount: i64, price: i64) -> i64 {
    let Some(kept) = world.gates.guilds.get_mut(&buyer) else {
        return 0;
    };
    let affordable = kept.purse.saturating_mul(PER_MILLE) / price.max(1);
    let bought = amount.max(0).min(affordable);
    kept.purse -= bought.saturating_mul(price) / PER_MILLE;
    kept.quartz += bought;
    bought
}

/// The form of rule of the capital of `player`, whose miners and elders the
/// forms of rule change (ideas §89).
#[must_use]
pub fn form_of_holder(world: &World, player: PlayerId) -> Option<Form> {
    let capital = world.players.get(&player)?.capital?;
    Some(crate::politics::polity(world, capital).form)
}

/// One pulse of Ordal: the siege, mining, Raubbau, unrest, the uprising and
/// the decay of hoarded Richtquarz.
pub fn pulse(world: &mut World, settings: &Settings, moment: GameMs) {
    if world.ordal.place.is_none() {
        return;
    }
    let value = |param| settings.value(param, moment);
    let mut told = Vec::new();
    if let Some(siege) = world.ordal.siege
        && siege.ends <= moment
    {
        take(world, settings, moment, siege.player);
        told.push(What::Taken {
            player: Some(siege.player),
        });
    }
    mine(world, settings, moment);
    let ordal = &mut world.ordal;
    let pulse_raubbau = |param| per_pulse(settings, moment, value(param));
    ordal.raubbau = match ordal.pace {
        Pace::Hard if matches!(ordal.holder, Holder::Realm(_)) => {
            ordal.raubbau + pulse_raubbau(Param::OrdalRaubbauHard)
        }
        Pace::Gentle => (ordal.raubbau - pulse_raubbau(Param::OrdalRaubbauRelief)).max(0),
        _ => ordal.raubbau,
    };
    let full = milli(value(Param::GatesFull));
    let before = ordal.unrest;
    let change = per_pulse(settings, moment, milli(weekly_unrest(ordal, settings, moment)));
    ordal.unrest = (ordal.unrest + change).clamp(0, full);
    let seethe = milli(value(Param::OrdalSeethe));
    if before < seethe && ordal.unrest >= seethe {
        told.push(What::Seethes);
    }
    let mut victory = false;
    match ordal.rising {
        None if ordal.unrest >= milli(value(Param::OrdalRise)) && ordal.holder != Holder::Free => {
            ordal.rising = Some(moment);
            ordal.uprisings += 1;
            told.push(What::Rises);
        }
        Some(_) if ordal.unrest < milli(value(Param::OrdalCalmBelow)) => {
            ordal.rising = None;
            told.push(What::Calmed);
        }
        Some(since) if moment.0 - since.0 >= value(Param::GatesWeekMs).saturating_mul(value(Param::OrdalWinWeeks)) => {
            ordal.rising = None;
            ordal.holder = Holder::Bund;
            ordal.contract = None;
            ordal.delivered = None;
            ordal.counter = None;
            ordal.siege = None;
            ordal.elders = false;
            ordal.share = false;
            ordal.unrest = milli(value(Param::OrdalUnrestStart));
            told.push(What::Won);
            victory = true;
        }
        _ => {}
    }
    let decay = per_pulse(settings, moment, value(Param::OrdalHoardDecay));
    for stock in ordal.stock.values_mut() {
        *stock -= share_of(*stock, decay);
    }
    for what in told {
        world.gates.tell(settings, Entry { happened: moment, what });
    }
    strike_step(world, settings, moment);
    if victory {
        wave(world, settings, moment);
        crate::houses::arise_bund(world, settings, moment);
    }
}

/// The strike of the main guild (ideas §90): a contract under the fair price
/// for `ordal.strike_weeks` weeks, and a quorum of the members who may vote
/// (the holder of Ordal, the other side of the contract, does not), shuts its
/// gates for `gates.strike_ms`; the guild then loses standing with every
/// realm and the weeks start anew.
fn strike_step(world: &mut World, settings: &Settings, moment: GameMs) {
    let value = |param| settings.value(param, moment);
    if let Some(strike) = world.gates.strike
        && strike.ends <= moment
    {
        world.gates.strike = None;
        world.gates.tell(
            settings,
            Entry {
                happened: moment,
                what: What::StrikeEnded,
            },
        );
    }
    let fair = spot_price(world, settings, moment);
    let underpaid = world.ordal.contract.is_some_and(|price| price < fair);
    if !underpaid || world.gates.strike.is_some() {
        world.ordal.underpaid = None;
        return;
    }
    let since = *world.ordal.underpaid.get_or_insert(moment);
    let waited = moment.0 - since.0 >= value(Param::GatesWeekMs).saturating_mul(value(Param::OrdalStrikeWeeks));
    if !waited {
        return;
    }
    let holder = match world.ordal.holder {
        Holder::Realm(player) => Some(player),
        _ => None,
    };
    let Some(members) = world.gates.guilds.get(&guild::MAIN).map(|kept| {
        // only navigators with a living career vote: a few players cannot stop a
        // server of thousands, and members who left long ago do not count
        kept.members
            .iter()
            .copied()
            .filter(|member| world.gates.is_navigator(settings, moment, *member))
            .collect::<Vec<PlayerId>>()
    }) else {
        return;
    };
    let total = i64::try_from(members.len()).unwrap_or(i64::MAX);
    let voted = i64::try_from(members.iter().filter(|member| Some(**member) != holder).count()).unwrap_or(0);
    if voted.saturating_mul(PER_MILLE) < total.saturating_mul(value(Param::GatesStrikeQuorum)) || total == 0 {
        return;
    }
    world.gates.strike = Some(crate::gates::Strike {
        ends: GameMs(moment.0.saturating_add(value(Param::GatesStrikeMs))),
        voted,
        members: total,
    });
    world.ordal.underpaid = None;
    let loss = value(Param::GatesStrikeStanding);
    let players: Vec<PlayerId> = world.players.keys().copied().collect();
    for player in players {
        world.gates.shift_standing(settings, moment, guild::MAIN, player, -loss);
    }
    world.gates.tell(
        settings,
        Entry {
            happened: moment,
            what: What::Strike,
        },
    );
}

/// The wave of a won uprising: every owned world with a mood under
/// `ordal.wave_below` grows unhappier by `ordal.wave_weight` (ideas §89).
fn wave(world: &mut World, settings: &Settings, moment: GameMs) {
    let below = settings.value(Param::OrdalWaveBelow, moment);
    let weight = settings.value(Param::OrdalWaveWeight, moment);
    let unhappy: Vec<Place> = world
        .universe
        .planets
        .iter()
        .filter(|(_, planet)| planet.owner.is_some())
        .map(|(place, _)| *place)
        .filter(|place| crate::politics::mood(world, settings, moment, *place) < below)
        .collect();
    for place in unhappy {
        crate::politics::remember(world, settings, place, crate::politics::Cause::Ordal, -weight, moment);
    }
}

fn mine(world: &mut World, settings: &Settings, moment: GameMs) {
    if world.ordal.rising.is_some() {
        return;
    }
    match world.ordal.holder {
        Holder::Free => {}
        Holder::Bund => {
            world.ordal.bund += per_pulse(settings, moment, milli(Pace::Gentle.units(settings, moment)));
        }
        Holder::Realm(player) => {
            let wanted = per_pulse(settings, moment, milli(world.ordal.pace.units(settings, moment)));
            let cost = unit_cost(&world.ordal, settings, moment).max(1);
            let affordable = purse::held(world, player, Good::Adamant).saturating_mul(PER_MILLE) / cost;
            let mined = wanted.min(affordable);
            purse::spend(world, player, Good::Adamant, mined.saturating_mul(cost) / PER_MILLE);
            *world.ordal.stock.entry(player).or_default() += mined;
        }
    }
}

fn take(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId) {
    let value = |param| settings.value(param, moment);
    let ordal = &mut world.ordal;
    let retaken = ordal.holder == Holder::Bund;
    ordal.holder = Holder::Realm(player);
    ordal.siege = None;
    ordal.contract = None;
    ordal.delivered = None;
    ordal.counter = None;
    ordal.rising = None;
    ordal.unrest = (ordal.unrest + milli(value(Param::OrdalOccupyUnrest))).min(milli(value(Param::GatesFull)));
    if retaken {
        ordal.unrest = ordal.unrest.max(milli(value(Param::OrdalRetakeUnrest)));
        let loss = value(Param::OrdalRetakeStanding);
        crate::houses::lose_standing(world, player, loss);
    }
}

fn holder(world: &World, player: PlayerId) -> Result<(), Refusal> {
    if world.ordal.holder == Holder::Realm(player) {
        Ok(())
    } else {
        Err(Refusal::Forbidden("Ordal gehört dir nicht".to_owned()))
    }
}

fn refused(text: &'static str) -> Refusal {
    Refusal::Forbidden(text.to_owned())
}

/// Applies `order` at `moment`.
///
/// # Errors
///
/// Refuses what the rules of Ordal do not allow.
pub fn apply(world: &mut World, settings: &Settings, moment: GameMs, order: &Order) -> Result<Vec<Happening>, Refusal> {
    let player = match order {
        Order::Occupy { player }
        | Order::Mine { player, .. }
        | Order::Offer { player, .. }
        | Order::Accept { player }
        | Order::Sell { player, .. }
        | Order::Calm { player, .. } => *player,
    };
    if !world.players.contains_key(&player) {
        return Err(Refusal::UnknownPlayer);
    }
    if world.ordal.place.is_none() {
        return Err(refused("Ordal ist noch nicht entdeckt"));
    }
    match order {
        Order::Occupy { .. } => occupy(world, settings, moment, player),
        Order::Mine { pace, .. } => {
            holder(world, player)?;
            if *pace == Pace::Hard && world.ordal.elders {
                return Err(refused("Der Ältestenrat erlaubt keine harte Förderung"));
            }
            world.ordal.pace = *pace;
            Ok(vec![Happening::Paced { player, pace: *pace }])
        }
        Order::Offer { price, .. } => offer(world, settings, moment, player, *price),
        Order::Accept { .. } => {
            holder(world, player)?;
            let price = world
                .ordal
                .counter
                .take()
                .ok_or_else(|| refused("Es liegt kein Gegenangebot vor"))?;
            world.ordal.contract = Some(price);
            Ok(vec![Happening::Offered {
                player,
                price,
                answer: Answer::Accepted,
            }])
        }
        Order::Sell { buyer, .. } => sell(world, settings, moment, player, *buyer),
        Order::Calm { means, .. } => calm(world, settings, moment, player, *means),
    }
}

fn occupy(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId) -> Result<Vec<Happening>, Refusal> {
    match world.ordal.holder {
        Holder::Realm(held) if held == player => Err(refused("Ordal gehört dir schon")),
        Holder::Free => {
            take(world, settings, moment, player);
            world.gates.tell(
                settings,
                Entry {
                    happened: moment,
                    what: What::Taken { player: Some(player) },
                },
            );
            Ok(vec![Happening::Occupied { player }])
        }
        _ => {
            if world.ordal.siege.is_some() {
                return Err(refused("Ordal wird schon belagert"));
            }
            let ends = GameMs(moment.0 + settings.value(Param::OrdalSiegeMs, moment));
            world.ordal.siege = Some(super::ordal::Siege { player, ends });
            Ok(vec![Happening::Besieged { player, ends }])
        }
    }
}

/// The guild's answer to `price` at `moment`.
#[must_use]
pub fn answer(world: &World, settings: &Settings, moment: GameMs, price: i64) -> Answer {
    let fair = spot_price(world, settings, moment);
    if price <= fair {
        Answer::Accepted
    } else if price <= share_of(fair, settings.value(Param::OrdalCounterUpTo, moment)) {
        Answer::Countered(share_of(fair, settings.value(Param::OrdalCounterAt, moment)))
    } else {
        Answer::Refused
    }
}

fn offer(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    price: i64,
) -> Result<Vec<Happening>, Refusal> {
    holder(world, player)?;
    if price <= 0 {
        return Err(refused("Ein Preis muss über null liegen"));
    }
    let answer = answer(world, settings, moment, price);
    let ordal = &mut world.ordal;
    match answer {
        Answer::Accepted => {
            ordal.contract = Some(price);
            ordal.counter = None;
        }
        Answer::Countered(counter) => {
            ordal.contract = None;
            ordal.counter = Some(counter);
        }
        Answer::Refused => {
            ordal.contract = None;
            ordal.counter = None;
        }
    }
    Ok(vec![Happening::Offered { player, price, answer }])
}

/// What `buyer` pays a unit at `moment`, and the standing it costs with the
/// main guild.
#[must_use]
pub fn bid_of(world: &World, settings: &Settings, moment: GameMs, buyer: Buyer) -> (i64, i64) {
    match buyer {
        Buyer::Lotsen => (
            share_of(
                spot_price(world, settings, moment),
                settings.value(Param::OrdalLotsenShare, moment),
            ),
            settings.value(Param::OrdalLotsenStanding, moment),
        ),
        Buyer::Kaltmark => (
            settings.value(Param::OrdalKaltmarkPrice, moment),
            settings.value(Param::OrdalKaltmarkStanding, moment),
        ),
    }
}

fn sell(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    buyer: Buyer,
) -> Result<Vec<Happening>, Refusal> {
    let units = settings.value(Param::OrdalBatch, moment);
    let (price, standing) = bid_of(world, settings, moment, buyer);
    if world.ordal.stock.get(&player).copied().unwrap_or(0) < milli(units) {
        return Err(refused("Zu wenig Richtquarz im Lager"));
    }
    *world.ordal.stock.entry(player).or_default() -= milli(units);
    purse::credit(world, player, Good::Adamant, price.saturating_mul(units));
    if buyer == Buyer::Lotsen
        && let Some(pilots) = world.gates.guilds.get_mut(&guild::PILOTS)
    {
        pilots.quartz += milli(units);
    }
    world
        .gates
        .shift_standing(settings, moment, guild::MAIN, player, -standing);
    Ok(vec![Happening::Sold {
        player,
        buyer,
        units,
        price,
        standing,
    }])
}

/// What `means` does at `moment`: the change of unrest in points and the
/// price; `None` when it is not possible now.
#[must_use]
pub fn means_effect(
    ordal: &Ordal,
    settings: &Settings,
    moment: GameMs,
    means: Means,
    form: Option<Form>,
) -> Option<(i64, Price)> {
    let value = |param| settings.value(param, moment);
    let adamant = |amount| Price {
        adamant: amount,
        psikristall: 0,
    };
    match means {
        Means::Garrison => {
            let cost = value(Param::OrdalGarrisonCost);
            let cost = if form == Some(Form::People) {
                share_of(cost, value(Param::OrdalPeopleGarrison))
            } else {
                cost
            };
            Some((-value(Param::OrdalGarrisonCalm), adamant(cost)))
        }
        Means::Share if !ordal.share => Some((-value(Param::OrdalShareCalm), adamant(0))),
        Means::Elders if !ordal.elders && form != Some(Form::Tyranny) => {
            Some((-value(Param::OrdalEldersCalm), adamant(0)))
        }
        Means::Ringleaders => Some((-value(Param::OrdalRingleadersCalm), adamant(0))),
        Means::Guild if ordal.rising.is_some() => {
            Some((-value(Param::OrdalGuildCalm), adamant(value(Param::OrdalGuildCost))))
        }
        _ => None,
    }
}

fn calm(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    means: Means,
) -> Result<Vec<Happening>, Refusal> {
    holder(world, player)?;
    let (mut change, price) = means_effect(&world.ordal, settings, moment, means, form_of_holder(world, player))
        .ok_or_else(|| refused("Dieses Mittel geht jetzt nicht"))?;
    if !purse::spend(world, player, Good::Adamant, price.adamant) {
        return Err(Refusal::CannotPay(price));
    }
    let ordal = &mut world.ordal;
    match means {
        Means::Garrison => ordal.grudges += 1,
        Means::Share => ordal.share = true,
        Means::Elders => {
            ordal.elders = true;
            if ordal.pace == Pace::Hard {
                ordal.pace = Pace::Usual;
            }
        }
        Means::Ringleaders => {
            let seed = u64::try_from(settings.value(Param::UniverseSeed, moment)).unwrap_or(0) ^ world.seq;
            let draw = Rng::new(seed).below(u64::try_from(PER_MILLE).unwrap_or(0));
            if i64::try_from(draw).unwrap_or(i64::MAX) < settings.value(Param::OrdalRingleadersFail, moment) {
                change = settings.value(Param::OrdalRingleadersBacklash, moment);
                ordal.grudges += 1;
            }
        }
        Means::Guild => {}
    }
    let full = milli(settings.value(Param::GatesFull, moment));
    ordal.unrest = (ordal.unrest + milli(change)).clamp(0, full);
    if means == Means::Guild && ordal.rising.take().is_some() {
        world.gates.tell(
            settings,
            Entry {
                happened: moment,
                what: What::Calmed,
            },
        );
    }
    Ok(vec![Happening::Calmed {
        player,
        means,
        change,
        price,
    }])
}

#[cfg(test)]
mod tests {
    use polis_config::{GameMs, Param, Settings};

    use super::*;
    use crate::gates::chronicle::What;
    use crate::gates::guild::{MAIN, PILOTS};
    use crate::gates::tests::{DAY, LEA, TOM, WEEK, fixture, set_adamant, sys};
    use crate::gates::{Gate, GateId, Stage};
    use crate::world::{Command, EventKind};

    fn play(world: &mut World, settings: &Settings, moment: i64, order: Order) -> Result<Vec<Happening>, Refusal> {
        world
            .apply(settings, GameMs(moment), &Command::Ordal(order))
            .map(|events| {
                events
                    .into_iter()
                    // other systems (the houses) may tell of the time passed
                    .filter_map(|event| match event.kind {
                        EventKind::Ordal(what) => Some(what),
                        _ => None,
                    })
                    .collect()
            })
    }

    fn told(world: &World) -> Vec<What> {
        world.gates.chronicle.iter().map(|entry| entry.what).collect()
    }

    fn held_by_lea() -> (World, Settings) {
        let (mut world, settings) = fixture();
        world.ordal.holder = Holder::Realm(LEA);
        set_adamant(&mut world, LEA, 1_000_000);
        (world, settings)
    }

    #[test]
    fn ordal_lies_in_the_middle_galaxy_beyond_the_ordinary_orbits() {
        let (world, settings) = fixture();
        let place = world.ordal.place.unwrap();
        assert_eq!((place.galaxy, place.position), (2, 16));
        let centre = drift::centre(&world.universe, 2).unwrap();
        let star = world.universe.systems[&place.system_ref()];
        let off = drift::length(star.east - centre.0, star.south - centre.1);
        assert!(off < 600, "{off}");
        assert!(!world.universe.planets.contains_key(&place), "no ordinary world");
        assert_eq!(world.ordal.holder, Holder::Free);
        assert_eq!(world.ordal.unrest, 30_000);
        let mut empty = World::default();
        found(&mut empty, &settings, GameMs(0));
        assert_eq!(empty.ordal, Ordal::default());
    }

    #[test]
    fn a_free_ordal_is_taken_at_once_a_held_one_by_a_siege() {
        let (mut world, settings) = fixture();
        assert_eq!(
            play(&mut world, &settings, 1000, Order::Occupy { player: LEA }).unwrap(),
            vec![Happening::Occupied { player: LEA }]
        );
        assert_eq!(world.ordal.holder, Holder::Realm(LEA));
        assert_eq!(world.ordal.unrest, 45_000);
        assert_eq!(told(&world), vec![What::Taken { player: Some(LEA) }]);
        assert_eq!(
            play(&mut world, &settings, 1000, Order::Occupy { player: LEA }),
            Err(Refusal::Forbidden("Ordal gehört dir schon".to_owned()))
        );
        world.ordal.contract = Some(20_000);
        assert_eq!(
            play(&mut world, &settings, 1000, Order::Occupy { player: TOM }).unwrap(),
            vec![Happening::Besieged {
                player: TOM,
                ends: GameMs(1000 + 2 * DAY)
            }]
        );
        assert_eq!(
            play(&mut world, &settings, 1000, Order::Occupy { player: TOM }),
            Err(Refusal::Forbidden("Ordal wird schon belagert".to_owned()))
        );
        world.advance(&settings, GameMs(2 * DAY));
        assert_eq!(world.ordal.holder, Holder::Realm(LEA));
        world.advance(&settings, GameMs(3 * DAY));
        assert_eq!(world.ordal.holder, Holder::Realm(TOM));
        assert_eq!(world.ordal.siege, None);
        assert_eq!(world.ordal.contract, None, "a contract ends with its holder");
        assert_eq!(told(&world).last(), Some(&What::Taken { player: Some(TOM) }));
    }

    #[test]
    fn retaking_ordal_from_the_bund_leaves_it_restless() {
        let (mut world, settings) = fixture();
        world.ordal.holder = Holder::Bund;
        world.ordal.unrest = 10_000;
        world.ordal.rising = Some(GameMs(0));
        play(&mut world, &settings, 1000, Order::Occupy { player: LEA }).unwrap();
        world.advance(&settings, GameMs(3 * DAY));
        assert_eq!(world.ordal.holder, Holder::Realm(LEA));
        assert!(world.ordal.rising.is_none());
        // 60 at the least, then a pulse of usual mining
        assert_eq!(world.ordal.unrest, 60_000 + 142);
    }

    #[test]
    fn the_holder_pays_for_each_unit_and_mines_what_he_can_pay() {
        let (mut world, settings) = held_by_lea();
        assert_eq!(unit_cost(&world.ordal, &settings, GameMs(0)), 32_000);
        world.advance(&settings, GameMs(DAY));
        assert_eq!(world.ordal.stock[&LEA], 1428 - 9, "a pulse of usual mining, 7 ‰ decay");
        assert_eq!(purse::held(&world, LEA, Good::Adamant), 1_000_000 - 45_696);
        set_adamant(&mut world, LEA, 16_000);
        world.ordal.stock.insert(LEA, 0);
        world.advance(&settings, GameMs(2 * DAY));
        assert_eq!(world.ordal.stock[&LEA], 500 - 3);
        assert_eq!(purse::held(&world, LEA, Good::Adamant), 0);
    }

    #[test]
    fn hard_mining_costs_more_and_robs_the_world() {
        let (mut world, settings) = held_by_lea();
        play(
            &mut world,
            &settings,
            1000,
            Order::Mine {
                player: LEA,
                pace: Pace::Hard,
            },
        )
        .unwrap();
        assert_eq!(unit_cost(&world.ordal, &settings, GameMs(0)), 56_000);
        world.advance(&settings, GameMs(WEEK));
        assert_eq!(world.ordal.raubbau, 49);
        assert_eq!(unit_cost(&world.ordal, &settings, GameMs(0)), 56_000 * 1049 / 1000);
        world.ordal.share = true;
        assert_eq!(
            unit_cost(&world.ordal, &settings, GameMs(0)),
            56_000 * 1049 / 1000 * 1250 / 1000
        );
        play(
            &mut world,
            &settings,
            WEEK,
            Order::Mine {
                player: LEA,
                pace: Pace::Usual,
            },
        )
        .unwrap();
        world.advance(&settings, GameMs(2 * WEEK));
        assert_eq!(world.ordal.raubbau, 49, "usual mining keeps it");
        play(
            &mut world,
            &settings,
            2 * WEEK,
            Order::Mine {
                player: LEA,
                pace: Pace::Gentle,
            },
        )
        .unwrap();
        world.advance(&settings, GameMs(3 * WEEK));
        assert_eq!(world.ordal.raubbau, 0);
        world.advance(&settings, GameMs(4 * WEEK));
        assert_eq!(world.ordal.raubbau, 0, "never below zero");
        world.ordal.holder = Holder::Bund;
        world.ordal.pace = Pace::Hard;
        world.advance(&settings, GameMs(5 * WEEK));
        assert_eq!(world.ordal.raubbau, 0, "only a realm robs");
        assert_eq!(
            play(
                &mut world,
                &settings,
                5 * WEEK,
                Order::Mine {
                    player: TOM,
                    pace: Pace::Gentle
                }
            ),
            Err(Refusal::Forbidden("Ordal gehört dir nicht".to_owned()))
        );
    }

    #[test]
    fn the_pace_sets_the_unrest_of_a_week() {
        let (mut world, settings) = held_by_lea();
        let moment = GameMs(0);
        let weekly = |ordal: &Ordal| weekly_unrest(ordal, &settings, moment);
        assert_eq!(weekly(&world.ordal), 1);
        world.ordal.pace = Pace::Hard;
        assert_eq!(weekly(&world.ordal), 6);
        world.ordal.raubbau = 200;
        assert_eq!(weekly(&world.ordal), 8);
        world.ordal.raubbau = 199;
        world.ordal.grudges = 2;
        assert_eq!(weekly(&world.ordal), 8);
        world.ordal.pace = Pace::Gentle;
        assert_eq!(weekly(&world.ordal), -2);
        let mut bitter = settings.clone();
        bitter.change(Param::OrdalUnrestGrudge, 3, moment, false).unwrap();
        assert_eq!(weekly_unrest(&world.ordal, &bitter, moment), -4 + 6);
        world.ordal.holder = Holder::Bund;
        world.ordal.pace = Pace::Hard;
        world.ordal.grudges = 0;
        assert_eq!(weekly(&world.ordal), -4, "the Bund mines gently");
        world.ordal.holder = Holder::Free;
        assert_eq!(weekly(&world.ordal), 0);
        assert_eq!(
            Pace::ALL.iter().map(|pace| pace.label()).collect::<Vec<_>>(),
            vec!["sanft", "üblich", "hart"]
        );
        assert_eq!(
            Pace::ALL
                .iter()
                .map(|pace| pace.units(&settings, moment))
                .collect::<Vec<_>>(),
            vec![4, 10, 18]
        );
    }

    #[test]
    fn the_miners_seethe_rise_and_win() {
        let (mut world, settings) = held_by_lea();
        world.ordal.pace = Pace::Hard;
        world.ordal.unrest = 59_900;
        world.ordal.contract = Some(20_000);
        world.advance(&settings, GameMs(DAY));
        assert_eq!(told(&world), vec![What::Seethes]);
        world.ordal.unrest = 84_900;
        world.advance(&settings, GameMs(2 * DAY));
        assert_eq!(world.ordal.rising, Some(GameMs(2 * DAY)));
        assert_eq!(world.ordal.uprisings, 1);
        assert_eq!(told(&world).last(), Some(&What::Rises));
        let stock = world.ordal.stock[&LEA];
        world.advance(&settings, GameMs(3 * DAY));
        assert!(world.ordal.stock[&LEA] < stock, "no mining while they rise");
        world.advance(&settings, GameMs(2 * DAY + 3 * WEEK - DAY));
        assert_eq!(world.ordal.holder, Holder::Realm(LEA));
        world.ordal.delivered = Some((1000, 20_000));
        world.advance(&settings, GameMs(2 * DAY + 3 * WEEK));
        assert_eq!(world.ordal.holder, Holder::Bund);
        assert_eq!(world.ordal.rising, None);
        assert_eq!(world.ordal.contract, None);
        assert_eq!(
            world.ordal.delivered, None,
            "the old holder's delivery is not told to the Bund"
        );
        assert_eq!(world.ordal.unrest, 30_000);
        assert_eq!(told(&world).last(), Some(&What::Won));
        assert_eq!(world.ordal.uprisings, 1);
        world.advance(&settings, GameMs(3 * DAY + 3 * WEEK));
        assert_eq!(world.ordal.bund, 571);
    }

    #[test]
    fn lines_count_only_when_crossed_and_gentle_mining_heals() {
        let (mut world, settings) = held_by_lea();
        world.ordal.pace = Pace::Usual;
        world.ordal.unrest = 60_000;
        world.advance(&settings, GameMs(DAY));
        assert_eq!(world.ordal.unrest, 60_142);
        assert_eq!(told(&world), Vec::new(), "already seething");
        let (mut world, settings) = held_by_lea();
        world.ordal.pace = Pace::Gentle;
        world.ordal.raubbau = 200;
        world.ordal.rising = Some(GameMs(0));
        world.ordal.unrest = 50_571;
        world.advance(&settings, GameMs(DAY));
        assert_eq!(world.ordal.unrest, 50_000);
        assert_eq!(world.ordal.rising, Some(GameMs(0)), "fifty is not below fifty");
        assert_eq!(world.ordal.raubbau, 193);
    }

    #[test]
    fn the_ringleaders_fail_by_a_seeded_draw() {
        let (mut world, mut settings) = held_by_lea();
        let seed = u64::try_from(settings.value(Param::UniverseSeed, GameMs(0))).unwrap() ^ world.seq;
        let draw = i64::try_from(crate::rng::Rng::new(seed).below(1000)).unwrap();
        settings
            .change(Param::OrdalRingleadersFail, draw, GameMs(0), false)
            .unwrap();
        world.ordal.unrest = 70_000;
        calm(&mut world, &settings, GameMs(0), LEA, Means::Ringleaders).unwrap();
        assert_eq!(world.ordal.grudges, 0, "a draw equal to the chance holds");
        let mut failing = settings.clone();
        failing
            .change(Param::OrdalRingleadersFail, draw + 1, GameMs(0), false)
            .unwrap();
        let (mut world, _) = held_by_lea();
        world.ordal.unrest = 70_000;
        calm(&mut world, &failing, GameMs(0), LEA, Means::Ringleaders).unwrap();
        assert_eq!(world.ordal.grudges, 1, "a draw below the chance fails");
        for seq in 1..40_u64 {
            let (mut world, settings) = held_by_lea();
            world.seq = seq;
            world.ordal.unrest = 70_000;
            let seed = u64::try_from(settings.value(Param::UniverseSeed, GameMs(0))).unwrap() ^ seq;
            let fails = i64::try_from(crate::rng::Rng::new(seed).below(1000)).unwrap()
                < settings.value(Param::OrdalRingleadersFail, GameMs(0));
            calm(&mut world, &settings, GameMs(0), LEA, Means::Ringleaders).unwrap();
            assert_eq!(world.ordal.grudges == 1, fails, "seq {seq}");
        }
    }

    #[test]
    fn an_uprising_ends_below_fifty() {
        let (mut world, settings) = held_by_lea();
        world.ordal.unrest = 89_000;
        world.advance(&settings, GameMs(DAY));
        assert!(world.ordal.rising.is_some());
        assert_eq!(
            play(
                &mut world,
                &settings,
                DAY,
                Order::Calm {
                    player: LEA,
                    means: Means::Guild
                }
            )
            .unwrap(),
            vec![Happening::Calmed {
                player: LEA,
                means: Means::Guild,
                change: -40,
                price: Price {
                    adamant: 100_000,
                    psikristall: 0
                }
            }]
        );
        world.advance(&settings, GameMs(2 * DAY));
        assert_eq!(world.ordal.rising, None);
        assert_eq!(told(&world).last(), Some(&What::Calmed));
        let (mut nobody, settings) = fixture();
        nobody.ordal.unrest = 99_000;
        nobody.advance(&settings, GameMs(DAY));
        assert_eq!(nobody.ordal.rising, None, "a free Ordal does not rise");
    }

    #[test]
    fn the_guild_accepts_counters_or_refuses_a_price() {
        let (mut world, settings) = held_by_lea();
        let offer = |price| Order::Offer { player: LEA, price };
        let answer_of = |done: Vec<Happening>| match &done[0] {
            Happening::Offered { answer, .. } => *answer,
            _ => panic!(),
        };
        assert_eq!(
            answer_of(play(&mut world, &settings, 1000, offer(25_000)).unwrap()),
            Answer::Accepted
        );
        assert_eq!(world.ordal.contract, Some(25_000));
        assert_eq!(
            answer_of(play(&mut world, &settings, 1000, offer(32_000)).unwrap()),
            Answer::Countered(27_500)
        );
        assert_eq!((world.ordal.contract, world.ordal.counter), (None, Some(27_500)));
        assert_eq!(
            answer_of(play(&mut world, &settings, 1000, offer(40_000)).unwrap()),
            Answer::Countered(27_500)
        );
        assert_eq!(
            answer_of(play(&mut world, &settings, 1000, offer(40_001)).unwrap()),
            Answer::Refused
        );
        assert_eq!((world.ordal.contract, world.ordal.counter), (None, None));
        assert_eq!(
            play(&mut world, &settings, 1000, Order::Accept { player: LEA }),
            Err(Refusal::Forbidden("Es liegt kein Gegenangebot vor".to_owned()))
        );
        play(&mut world, &settings, 1000, offer(32_000)).unwrap();
        assert_eq!(
            play(&mut world, &settings, 1000, Order::Accept { player: LEA }).unwrap(),
            vec![Happening::Offered {
                player: LEA,
                price: 27_500,
                answer: Answer::Accepted
            }]
        );
        assert_eq!((world.ordal.contract, world.ordal.counter), (Some(27_500), None));
        play(&mut world, &settings, 1000, offer(32_000)).unwrap();
        play(&mut world, &settings, 1000, offer(20_000)).unwrap();
        assert_eq!((world.ordal.contract, world.ordal.counter), (Some(20_000), None));
        assert!(play(&mut world, &settings, 1000, offer(0)).is_err());
        assert!(play(&mut world, &settings, 1000, Order::Offer { player: TOM, price: 1 }).is_err());
        assert!(play(&mut world, &settings, 1000, Order::Accept { player: TOM }).is_err());
    }

    #[test]
    fn others_buy_a_batch_for_a_price_and_some_standing() {
        let (mut world, settings) = held_by_lea();
        world.ordal.stock.insert(LEA, 25_000);
        assert_eq!(bid_of(&world, &settings, GameMs(0), Buyer::Lotsen), (23_750, 2));
        assert_eq!(bid_of(&world, &settings, GameMs(0), Buyer::Kaltmark), (40_000, 4));
        let done = play(
            &mut world,
            &settings,
            1000,
            Order::Sell {
                player: LEA,
                buyer: Buyer::Lotsen,
            },
        )
        .unwrap();
        assert_eq!(
            done,
            vec![Happening::Sold {
                player: LEA,
                buyer: Buyer::Lotsen,
                units: 10,
                price: 23_750,
                standing: 2
            }]
        );
        assert_eq!(world.ordal.stock[&LEA], 15_000);
        assert_eq!(purse::held(&world, LEA, Good::Adamant), 1_237_500);
        assert_eq!(world.gates.guilds[&PILOTS].quartz, 10_000);
        assert_eq!(world.gates.standing(&settings, GameMs(0), MAIN, LEA), 48);
        play(
            &mut world,
            &settings,
            1000,
            Order::Sell {
                player: LEA,
                buyer: Buyer::Kaltmark,
            },
        )
        .unwrap();
        assert_eq!(world.ordal.stock[&LEA], 5000);
        assert_eq!(purse::held(&world, LEA, Good::Adamant), 1_637_500);
        assert_eq!(world.gates.guilds[&PILOTS].quartz, 10_000, "Kaltmark hoards");
        assert_eq!(world.gates.standing(&settings, GameMs(0), MAIN, LEA), 44);
        assert_eq!(
            play(
                &mut world,
                &settings,
                1000,
                Order::Sell {
                    player: LEA,
                    buyer: Buyer::Kaltmark
                }
            ),
            Err(Refusal::Forbidden("Zu wenig Richtquarz im Lager".to_owned()))
        );
        world.ordal.stock.insert(TOM, 10_000);
        assert!(
            play(
                &mut world,
                &settings,
                1000,
                Order::Sell {
                    player: TOM,
                    buyer: Buyer::Lotsen
                }
            )
            .is_ok(),
            "any realm may resell"
        );
    }

    #[test]
    fn each_means_calms_in_its_own_way() {
        let (mut world, mut settings) = held_by_lea();
        world.ordal.unrest = 80_000;
        world.ordal.pace = Pace::Hard;
        let calm = |means| Order::Calm { player: LEA, means };
        play(&mut world, &settings, 1000, calm(Means::Garrison)).unwrap();
        assert_eq!((world.ordal.unrest, world.ordal.grudges), (60_000, 1));
        assert_eq!(purse::held(&world, LEA, Good::Adamant), 940_000);
        play(&mut world, &settings, 1000, calm(Means::Share)).unwrap();
        assert_eq!(world.ordal.unrest, 35_000);
        assert!(world.ordal.share);
        assert!(play(&mut world, &settings, 1000, calm(Means::Share)).is_err(), "once");
        play(&mut world, &settings, 1000, calm(Means::Elders)).unwrap();
        assert_eq!(world.ordal.unrest, 5000);
        assert!(world.ordal.elders);
        assert_eq!(world.ordal.pace, Pace::Usual);
        assert!(play(&mut world, &settings, 1000, calm(Means::Elders)).is_err());
        assert_eq!(
            play(
                &mut world,
                &settings,
                1000,
                Order::Mine {
                    player: LEA,
                    pace: Pace::Hard
                }
            ),
            Err(Refusal::Forbidden(
                "Der Ältestenrat erlaubt keine harte Förderung".to_owned()
            ))
        );
        assert!(
            play(&mut world, &settings, 1000, calm(Means::Guild)).is_err(),
            "only while they rise"
        );
        world.ordal.unrest = 50_000;
        settings
            .change(Param::OrdalRingleadersFail, 0, GameMs(1000), true)
            .unwrap();
        play(&mut world, &settings, 1000, calm(Means::Ringleaders)).unwrap();
        assert_eq!((world.ordal.unrest, world.ordal.grudges), (15_000, 1));
        settings
            .change(Param::OrdalRingleadersFail, 1000, GameMs(1000), true)
            .unwrap();
        let done = play(&mut world, &settings, 1000, calm(Means::Ringleaders)).unwrap();
        assert!(matches!(done[0], Happening::Calmed { change: 15, .. }));
        assert_eq!((world.ordal.unrest, world.ordal.grudges), (30_000, 2));
        world.ordal.unrest = 0;
        play(&mut world, &settings, 1000, calm(Means::Garrison)).unwrap();
        assert_eq!(world.ordal.unrest, 0, "never below zero");
        set_adamant(&mut world, LEA, 0);
        assert!(matches!(
            play(&mut world, &settings, 1000, calm(Means::Garrison)),
            Err(Refusal::CannotPay(_))
        ));
        assert!(
            play(
                &mut world,
                &settings,
                1000,
                Order::Calm {
                    player: TOM,
                    means: Means::Garrison
                }
            )
            .is_err()
        );
        assert_eq!(Means::ALL.len(), 5);
        world.ordal.pace = Pace::Gentle;
        world.ordal.elders = false;
        play(&mut world, &settings, 1000, calm(Means::Share)).ok();
        world.ordal.share = false;
        set_adamant(&mut world, LEA, 0);
        play(&mut world, &settings, 1000, calm(Means::Elders)).unwrap();
        assert_eq!(world.ordal.pace, Pace::Gentle, "the elders keep a gentle pace");
    }

    #[test]
    fn the_fair_price_follows_the_bridges_and_the_drift() {
        let (mut world, settings) = fixture();
        assert_eq!(spot_price(&world, &settings, GameMs(0)), 25_000);
        world.gates.gates.get_mut(&GateId(2)).unwrap().sides[1].condition = 90_000;
        assert_eq!(spot_price(&world, &settings, GameMs(0)), 27_500);
        let near = drift::conjunction(&world.universe, &settings, 1).unwrap();
        assert_eq!(spot_price(&world, &settings, near.begins), 22_000);
        let mut foreign = Gate::new(sys(1, 4), sys(2, 4), Span::Bridge, 10_000, GameMs(0));
        foreign.keeper = PILOTS;
        world.gates.gates.insert(GateId(3), foreign);
        let mut wreck = Gate::new(sys(1, 5), sys(2, 5), Span::Bridge, 10_000, GameMs(0));
        wreck.stage = Stage::Wreck;
        world.gates.gates.insert(GateId(4), wreck);
        world.gates.gates.insert(
            GateId(5),
            Gate::new(sys(1, 6), sys(1, 7), Span::Inner, 10_000, GameMs(0)),
        );
        assert_eq!(
            spot_price(&world, &settings, GameMs(0)),
            27_500,
            "only open bridges of the main guild"
        );
        assert_eq!(answer(&world, &settings, GameMs(0), 27_500), Answer::Accepted);
    }

    #[test]
    fn the_guild_buys_no_more_than_its_purse_pays() {
        let (mut world, settings) = held_by_lea();
        world.ordal.contract = Some(20_000);
        world.ordal.stock.insert(LEA, 5000);
        world.gates.guilds.get_mut(&MAIN).unwrap().purse = 20_000;
        world.gates.guilds.get_mut(&MAIN).unwrap().quartz = 0;
        restock(&mut world, &settings, GameMs(0), MAIN, 3000);
        assert_eq!(world.gates.guilds[&MAIN].quartz, 1000);
        assert_eq!(world.gates.guilds[&MAIN].purse, 0);
        assert_eq!(world.ordal.stock[&LEA], 4000);
        assert_eq!(world.ordal.delivered, Some((1000, 20_000)), "the last delivery is told");
        world.gates.guilds.get_mut(&MAIN).unwrap().purse = 0;
        restock(&mut world, &settings, GameMs(0), MAIN, 3000);
        assert_eq!(
            world.ordal.delivered,
            Some((1000, 20_000)),
            "a call that buys nothing leaves it as it was"
        );
    }

    #[test]
    fn the_guild_ends_an_uprising_at_once_but_force_and_time_do_not() {
        let (mut world, settings) = held_by_lea();
        world.ordal.unrest = 90_000;
        world.ordal.rising = Some(GameMs(0));
        set_adamant(&mut world, LEA, 1_000_000);
        calm(&mut world, &settings, GameMs(0), LEA, Means::Garrison).unwrap();
        assert_eq!(world.ordal.rising, Some(GameMs(0)), "a garrison does not end it");
        assert_ne!(told(&world).last(), Some(&What::Calmed));
        calm(&mut world, &settings, GameMs(0), LEA, Means::Guild).unwrap();
        assert_eq!(world.ordal.rising, None);
        assert_eq!(told(&world).last(), Some(&What::Calmed));
    }

    fn set_base(world: &mut World, player: PlayerId, base: i64) -> crate::universe::Place {
        let capital = world.players[&player].capital.unwrap();
        world.politics.make_mut().worlds.entry(capital).or_default().base = Some(base);
        capital
    }

    fn waved(world: &World, place: crate::universe::Place) -> bool {
        crate::politics::polity(world, place)
            .memories
            .iter()
            .any(|memory| memory.cause == crate::politics::Cause::Ordal)
    }

    #[test]
    fn a_won_uprising_sends_a_wave_on_unhappy_worlds_and_a_sixth_house() {
        let (mut world, settings) = held_by_lea();
        crate::houses::settle(&mut world, &settings, GameMs(0));
        let gloomy = set_base(&mut world, LEA, 10);
        let high = set_base(&mut world, TOM, 90);
        let below = settings.value(Param::OrdalWaveBelow, GameMs(0));
        let mood = crate::politics::mood(&world, &settings, GameMs(5 * WEEK), high);
        set_base(&mut world, TOM, 90 + below - mood);
        assert_eq!(crate::politics::mood(&world, &settings, GameMs(5 * WEEK), high), below);
        world.ordal.unrest = 99_000;
        world.ordal.rising = Some(GameMs(0));
        world.advance(&settings, GameMs(5 * WEEK));
        assert_eq!(world.ordal.holder, Holder::Bund);
        assert!(waved(&world, gloomy), "an unhappy world feels the wave");
        assert!(!waved(&world, high), "a world exactly at the line does not");
        let weight = settings.value(Param::OrdalWaveWeight, GameMs(0));
        let wave = crate::politics::polity(&world, gloomy)
            .memories
            .into_iter()
            .find(|memory| memory.cause == crate::politics::Cause::Ordal)
            .unwrap();
        assert_eq!(wave.weight, -weight);
        for player in [LEA, TOM] {
            let bund = &world.houses.realms[&player].houses[&crate::houses::HouseId::Bund];
            assert!(bund.greeted);
            assert_eq!(bund.stance, crate::houses::Stance::Rival);
            assert_eq!(bund.standing, settings.value(Param::HousesStandingBund, GameMs(0)));
        }
        world
            .houses
            .realms
            .get_mut(&LEA)
            .unwrap()
            .houses
            .get_mut(&crate::houses::HouseId::Bund)
            .unwrap()
            .standing = 1;
        crate::houses::arise_bund(&mut world, &settings, GameMs(WEEK));
        assert_eq!(
            world.houses.realms[&LEA].houses[&crate::houses::HouseId::Bund].standing,
            1,
            "the house arises once"
        );
    }

    #[test]
    fn retaking_ordal_costs_standing_with_every_house() {
        let (mut world, settings) = held_by_lea();
        crate::houses::settle(&mut world, &settings, GameMs(0));
        world.ordal.holder = Holder::Bund;
        let houses = &mut world.houses.realms.get_mut(&LEA).unwrap().houses;
        for (house, standing) in [(crate::houses::HouseId::Veyr, 50), (crate::houses::HouseId::Askar, 4)] {
            houses.entry(house).or_insert_with(|| crate::houses::Relation {
                appeared: GameMs(0),
                greeted: true,
                stance: crate::houses::Stance::Rival,
                standing,
                claim: None,
                plea: None,
                last_plea: GameMs(0),
                last_tribute: GameMs(0),
                council_seat: false,
                levied: false,
            });
            houses.get_mut(&house).unwrap().standing = standing;
        }
        world.ordal.delivered = Some((1000, 20_000));
        take(&mut world, &settings, GameMs(0), LEA);
        assert_eq!(
            world.ordal.delivered, None,
            "a new holder starts without the old delivery"
        );
        let loss = settings.value(Param::OrdalRetakeStanding, GameMs(0));
        let houses = &world.houses.realms[&LEA].houses;
        assert_eq!(houses[&crate::houses::HouseId::Veyr].standing, 50 - loss);
        assert_eq!(houses[&crate::houses::HouseId::Askar].standing, 0, "never below zero");
    }

    #[test]
    fn the_form_of_rule_changes_the_means() {
        let (mut world, settings) = held_by_lea();
        let capital = world.players[&LEA].capital.unwrap();
        let forms = [
            (
                Form::Tyranny,
                false,
                settings.value(Param::OrdalGarrisonCost, GameMs(0)),
            ),
            (Form::Estates, true, settings.value(Param::OrdalGarrisonCost, GameMs(0))),
            (
                Form::People,
                true,
                share_of(
                    settings.value(Param::OrdalGarrisonCost, GameMs(0)),
                    settings.value(Param::OrdalPeopleGarrison, GameMs(0)),
                ),
            ),
        ];
        for (form, elders, garrison) in forms {
            world.politics.make_mut().worlds.entry(capital).or_default().form = form;
            let held = form_of_holder(&world, LEA);
            assert_eq!(held, Some(form));
            let effect = |means| means_effect(&world.ordal, &settings, GameMs(0), means, held);
            assert_eq!(effect(Means::Elders).is_some(), elders, "{form:?}");
            assert_eq!(effect(Means::Garrison).unwrap().1.adamant, garrison, "{form:?}");
        }
        assert_eq!(form_of_holder(&world, PlayerId(99)), None);
        let (mut calm_world, settings) = held_by_lea();
        let capital = calm_world.players[&LEA].capital.unwrap();
        calm_world.politics.make_mut().worlds.entry(capital).or_default().form = Form::Tyranny;
        assert!(calm(&mut calm_world, &settings, GameMs(0), LEA, Means::Elders).is_err());
    }

    fn striking_guild() -> (World, Settings) {
        let (mut world, settings) = held_by_lea();
        world.ordal.contract = Some(20_000);
        world.ordal.underpaid = Some(GameMs(-20 * DAY));
        let main = world.gates.guilds.get_mut(&MAIN).unwrap();
        main.members = [LEA, TOM, PlayerId(7), PlayerId(8)].into_iter().collect();
        for member in [LEA, TOM, PlayerId(7), PlayerId(8)] {
            world.gates.careers.insert(
                member,
                crate::gates::guild::Career {
                    deeds: 1,
                    last: GameMs(0),
                },
            );
        }
        (world, settings)
    }

    #[test]
    fn a_contract_under_the_fair_price_for_weeks_makes_the_guild_strike() {
        let (mut world, settings) = striking_guild();
        world.advance(&settings, GameMs(DAY));
        assert_eq!(told(&world).last(), Some(&What::Strike));
        let strike = world.gates.strike.unwrap();
        assert_eq!((strike.voted, strike.members), (3, 4), "the holder does not vote");
        assert_eq!(strike.ends.0, DAY + settings.value(Param::GatesStrikeMs, GameMs(0)));
        let loss = settings.value(Param::GatesStrikeStanding, GameMs(0));
        for player in [LEA, TOM] {
            assert_eq!(
                world.gates.standing(&settings, GameMs(DAY), MAIN, player),
                settings.value(Param::GatesStandingStart, GameMs(0)) - loss
            );
        }
        assert_eq!(world.ordal.underpaid, None, "the weeks start anew");
        world.advance(&settings, GameMs(3 * DAY));
        assert!(world.gates.strike.is_some(), "still on strike before its end");
        world.advance(&settings, GameMs(4 * DAY));
        assert_eq!(world.gates.strike, None, "over at the moment it ends");
        assert_eq!(told(&world).last(), Some(&What::StrikeEnded));
    }

    #[test]
    fn no_strike_without_weeks_quorum_or_underpayment() {
        let (mut world, settings) = striking_guild();
        world.ordal.underpaid = Some(GameMs(-18 * DAY));
        world.advance(&settings, GameMs(DAY));
        assert_eq!(world.gates.strike, None, "19 days are under three weeks");
        assert!(world.ordal.underpaid.is_some());
        let (mut fair, settings) = striking_guild();
        fair.ordal.contract = Some(spot_price(&fair, &settings, GameMs(0)));
        fair.advance(&settings, GameMs(DAY));
        assert_eq!(fair.gates.strike, None);
        assert_eq!(fair.ordal.underpaid, None, "a fair contract is no grievance");
        let (mut small, settings) = striking_guild();
        small.gates.guilds.get_mut(&MAIN).unwrap().members =
            [LEA, TOM, PlayerId(7), PlayerId(8)].into_iter().take(1).collect();
        small.advance(&settings, GameMs(DAY));
        assert_eq!(small.gates.strike, None, "the holder alone has no quorum");
        let (mut half, settings) = striking_guild();
        half.gates.guilds.get_mut(&MAIN).unwrap().members = [LEA, TOM].into_iter().collect();
        half.advance(&settings, GameMs(DAY));
        assert!(half.gates.strike.is_some(), "exactly the quorum is enough");
        let (mut retired, settings) = striking_guild();
        retired
            .gates
            .careers
            .retain(|player, _| *player == LEA || *player == TOM);
        retired.advance(&settings, GameMs(DAY));
        assert_eq!(
            retired.gates.strike.map(|strike| (strike.voted, strike.members)),
            Some((1, 2)),
            "members without a career are not counted"
        );
        let (mut lapsed, settings) = striking_guild();
        lapsed.gates.careers.retain(|player, _| *player == LEA);
        lapsed.advance(&settings, GameMs(DAY));
        assert_eq!(lapsed.gates.strike, None, "the holder alone has no quorum");
        let (mut empty, settings) = striking_guild();
        empty.gates.guilds.get_mut(&MAIN).unwrap().members.clear();
        empty.advance(&settings, GameMs(DAY));
        assert_eq!(empty.gates.strike, None);
    }

    #[test]
    fn the_miners_calm_down_below_fifty_and_not_at_fifty() {
        let (mut world, settings) = held_by_lea();
        world.ordal.pace = Pace::Usual;
        world.ordal.unrest = 70_000;
        world.ordal.rising = Some(GameMs(0));
        world.advance(&settings, GameMs(DAY));
        assert!(world.ordal.rising.is_some(), "still above the line");
        world.ordal.unrest = 49_000;
        world.advance(&settings, GameMs(2 * DAY));
        assert_eq!(world.ordal.rising, None);
    }

    #[test]
    fn richtquarz_moves_between_realms_and_decays_in_store() {
        let (mut world, settings) = fixture();
        world.ordal.stock.insert(LEA, 20_000);
        transfer(&mut world, LEA, TOM, 15).unwrap();
        assert_eq!((world.ordal.stock[&LEA], world.ordal.stock[&TOM]), (5000, 15_000));
        assert!(transfer(&mut world, LEA, TOM, 6).is_err());
        assert!(transfer(&mut world, LEA, TOM, -1).is_err());
        assert_eq!(transfer(&mut world, LEA, PlayerId(9), 1), Err(Refusal::UnknownPlayer));
        assert_eq!(transfer(&mut world, PlayerId(9), LEA, 1), Err(Refusal::UnknownPlayer));
        transfer(&mut world, LEA, TOM, 5).unwrap();
        assert_eq!(world.ordal.stock[&LEA], 0);
        transfer(&mut world, LEA, TOM, 0).unwrap();
        world.advance(&settings, GameMs(WEEK));
        assert_eq!(
            world.ordal.stock[&TOM],
            (0..7).fold(20_000, |stock, _| stock - stock * 7 / 1000)
        );
    }

    #[test]
    fn an_undiscovered_ordal_refuses_and_rests() {
        let settings = Settings::defaults();
        let mut world = World::default();
        world.players.insert(
            LEA,
            crate::world::Player {
                name: "Lea".to_owned(),
                joined: GameMs(0),
                home: crate::economy::HomeWorld { ore: 0, mines: 0 },
                capital: None,
            },
        );
        assert_eq!(
            apply(&mut world, &settings, GameMs(0), &Order::Occupy { player: LEA }),
            Err(Refusal::Forbidden("Ordal ist noch nicht entdeckt".to_owned()))
        );
        assert_eq!(
            apply(&mut world, &settings, GameMs(0), &Order::Occupy { player: TOM }),
            Err(Refusal::UnknownPlayer)
        );
        world.ordal.holder = Holder::Realm(LEA);
        world.ordal.unrest = 99_000;
        pulse(&mut world, &settings, GameMs(DAY));
        assert_eq!(world.ordal.rising, None);
    }
}
