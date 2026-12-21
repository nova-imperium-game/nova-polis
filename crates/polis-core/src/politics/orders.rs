//! What a ruler orders in politics and what follows: laws and their flood,
//! the seat, forms of rule, measures per world, answers to demands and
//! uprisings, the council and its proposals, sectors; and what happens by
//! itself when a deadline passes (`settle`).

use polis_config::{GameMs, Param, Settings};

use super::court::{Advisor, Office, Standing};
use super::laws::{Enactment, Law, Temper};
use super::sectors::{Focus, Sector};
use super::{Cause, Form, Polity, Situation, Trait, mood, polity, realm, remember, seat, seat_form};
use crate::universe::{Facility, Good, PER_MILLE, Place, Price, Rates};
use crate::world::{Command, Event, EventKind, PlayerId, Refusal, World};

/// An order of politics.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Order {
    /// Set `law` to `option`.
    Enact {
        /// The law.
        statute: Law,
        /// The option.
        option: usize,
    },
    /// Move the seat of the ruler to `to`.
    MoveSeat {
        /// The new seat.
        target: Place,
    },
    /// Give a world another form of rule.
    ChangeForm {
        /// The world.
        world: Place,
        /// The form.
        form: Form,
    },
    /// Answer a demand, an uprising or a report of a sector.
    Answer {
        /// The world.
        world: Place,
        /// How.
        answer: Answer,
    },
    /// A measure for one world.
    Measure {
        /// The world.
        world: Place,
        /// Which.
        measure: Measure,
    },
    /// Do what the seat proposes.
    Follow {
        /// The seat.
        office: Office,
    },
    /// Put the proposal of the seat off.
    Defer {
        /// The seat.
        office: Office,
    },
    /// No more proposals from the seat.
    Silence {
        /// The seat.
        office: Office,
    },
    /// Fill an empty seat.
    Appoint {
        /// The seat.
        office: Office,
    },
    /// Cut a sector out of own worlds; they leave other sectors.
    CutSector {
        /// The name.
        name: String,
        /// The worlds.
        worlds: Vec<Place>,
    },
    /// Set the focus of a sector.
    SetFocus {
        /// The sector (index).
        sector: usize,
        /// The focus.
        focus: Focus,
    },
    /// Give a sector a free hand or take it back.
    FreeHand {
        /// The sector (index).
        sector: usize,
        /// Free hand or not.
        free: bool,
    },
}

impl Order {
    /// The system of the order: the council is the court, the rest is mood
    /// and politics.
    #[must_use]
    pub fn system(&self) -> crate::System {
        match self {
            Order::Follow { .. } | Order::Defer { .. } | Order::Silence { .. } | Order::Appoint { .. } => {
                crate::System::Court
            }
            _ => crate::System::MoodPolitics,
        }
    }
}

/// An answer to what a world asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Answer {
    /// Allow the rule of the people.
    AllowPeople,
    /// Set up a council of estates.
    Estates,
    /// Put it down by force.
    PutDown,
    /// Ask the guild to put the uprising down.
    AskGuild,
    /// Try to put the uprising down with the own garrison.
    Alone,
    /// Let the governor of the sector decide.
    Delegate,
    /// Lower the dues.
    LowerDues,
    /// Troops from the neighbour.
    Troops,
    /// Deliver what is short from the seat world.
    Deliver,
}

impl Answer {
    /// Every answer.
    pub const ALL: &[Answer] = &[
        Answer::AllowPeople,
        Answer::Estates,
        Answer::PutDown,
        Answer::AskGuild,
        Answer::Alone,
        Answer::Delegate,
        Answer::LowerDues,
        Answer::Troops,
        Answer::Deliver,
    ];

    /// The stable code.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Answer::AllowPeople => "volk",
            Answer::Estates => "stand",
            Answer::PutDown => "nieder",
            Answer::AskGuild => "gilde",
            Answer::Alone => "allein",
            Answer::Delegate => "statthalter",
            Answer::LowerDues => "abgaben",
            Answer::Troops => "truppen",
            Answer::Deliver => "liefern",
        }
    }

    /// The answer of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|answer| answer.code() == code)
    }
}

/// A measure for one world (§5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Measure {
    /// A feast.
    Feast,
    /// A tax gift; envious worlds look.
    TaxGift,
    /// A stronger garrison; the grudge grows.
    Garrison,
}

impl Measure {
    /// Every measure.
    pub const ALL: &[Measure] = &[Measure::Feast, Measure::TaxGift, Measure::Garrison];

    /// The stable code.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Measure::Feast => "fest",
            Measure::TaxGift => "geschenk",
            Measure::Garrison => "garnison",
        }
    }

    /// The measure of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|measure| measure.code() == code)
    }

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Measure::Feast => "Fest",
            Measure::TaxGift => "Steuergeschenk",
            Measure::Garrison => "Garnison verstärken",
        }
    }

    /// The price, paid from the seat world.
    #[must_use]
    pub fn price(self, settings: &Settings, moment: GameMs) -> Price {
        let value = |param| settings.value(param, moment);
        match self {
            Measure::Feast => Price {
                adamant: 0,
                psikristall: value(Param::PoliticsFeastCost),
            },
            Measure::TaxGift => Price {
                adamant: value(Param::PoliticsTaxgiftCost),
                psikristall: 0,
            },
            Measure::Garrison => Price {
                adamant: value(Param::PoliticsGarrisonCost),
                psikristall: 0,
            },
        }
    }
}

/// What happened in politics, for the log and the chronicle.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Deed {
    /// A law was set.
    Enacted {
        /// The law.
        statute: Law,
        /// The option.
        option: usize,
        /// The attitude it cost.
        cost: i64,
    },
    /// The seat moved.
    SeatMoved {
        /// From.
        from: Place,
        /// To.
        target: Place,
    },
    /// A world got another form of rule.
    FormChanged {
        /// The world.
        world: Place,
        /// The form.
        form: Form,
    },
    /// A world got an answer.
    Answered {
        /// The world.
        world: Place,
        /// The answer.
        answer: Answer,
        /// Whether it settled the matter.
        settled: bool,
    },
    /// A measure was taken.
    Measured {
        /// The world.
        world: Place,
        /// The measure.
        measure: Measure,
    },
    /// A proposal was followed.
    Followed {
        /// The seat.
        office: Office,
    },
    /// A proposal was put off.
    Deferred {
        /// The seat.
        office: Office,
        /// Whether the advisor took offence.
        offended: bool,
    },
    /// A seat makes no more proposals.
    Silenced {
        /// The seat.
        office: Office,
    },
    /// A seat was filled.
    Appointed {
        /// The seat.
        office: Office,
        /// Who.
        name: String,
    },
    /// An advisor left the court.
    Left {
        /// The seat.
        office: Office,
        /// Who.
        name: String,
        /// Whether he rebelled.
        rebelled: bool,
        /// Whether he went over to the enemy (every advisor but the treasurer
        /// who does not rebel). Departures logged before this field existed
        /// read as not defected.
        #[serde(default)]
        defected: bool,
    },
    /// A sector was cut.
    SectorCut {
        /// The name.
        name: String,
        /// Its worlds.
        worlds: usize,
        /// The governor.
        governor: String,
    },
    /// The focus of a sector changed.
    FocusSet {
        /// The sector.
        sector: usize,
        /// The focus.
        focus: Focus,
    },
    /// A sector got or lost the free hand.
    FreeHandSet {
        /// The sector.
        sector: usize,
        /// Free hand or not.
        free: bool,
    },
    /// A world raised a demand.
    DemandRaised {
        /// The world.
        world: Place,
    },
}

/// What a seat proposes and on which world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Proposal {
    /// The seat.
    pub office: Office,
    /// What.
    pub kind: Proposed,
    /// Where.
    pub world: Place,
}

/// The kinds of proposals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proposed {
    /// Raise the Sonnenkathedrale: energy is short.
    Cathedral,
    /// Raise the Gewölbe: a store runs full.
    Vault,
    /// Give a feast: the mood sinks.
    Feast,
    /// Raise the garrison: an uprising is stronger.
    Garrison,
    /// Set up a council of estates: a world demands a say.
    Estates,
}

fn refuse(text: impl Into<String>) -> Refusal {
    Refusal::Politics(text.into())
}

fn week(settings: &Settings, moment: GameMs) -> i64 {
    settings.value(Param::PoliticsWeekMs, moment).max(1)
}

fn weeks(settings: &Settings, moment: GameMs, param: Param) -> i64 {
    settings.value(param, moment).saturating_mul(week(settings, moment))
}

pub(crate) fn seed_of(player: PlayerId, stream: u64, moment: GameMs) -> u64 {
    u64::from(player.0)
        .rotate_left(u32::try_from(stream).unwrap_or(0))
        .wrapping_add(u64::try_from(moment.0).unwrap_or(0))
        .wrapping_add(stream)
}

/// Sets up the politics of a new realm: its capital's people and a full
/// council.
pub fn found(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId) {
    let loyalty = settings.value(Param::PoliticsLoyaltyStart, moment);
    if let Some(capital) = world.players.get(&player).and_then(|seat| seat.capital) {
        world.politics.make_mut().worlds.entry(capital).or_default().people =
            settings.value(Param::PoliticsStartPeople, moment);
    }
    world.politics.make_mut().realms.entry(player).or_default().undrawn = Some(super::Undrawn { moment, loyalty });
}

fn owned_by(world: &World, player: PlayerId, place: Place) -> Result<(), Refusal> {
    if !world.players.contains_key(&player) {
        return Err(Refusal::UnknownPlayer);
    }
    let planet = world.universe.planets.get(&place).ok_or(Refusal::UnknownWorld)?;
    if planet.owner == Some(player) {
        Ok(())
    } else {
        Err(Refusal::NotYours)
    }
}

/// The own worlds of `player`, in a fixed order.
#[must_use]
pub fn worlds_of(world: &World, player: PlayerId) -> Vec<Place> {
    world.universe.worlds_of(player).map(|(place, _)| *place).collect()
}

fn pay_from_seat(world: &mut World, player: PlayerId, price: Price) -> Result<(), Refusal> {
    let seat_place = seat(world, player).ok_or(Refusal::UnknownPlayer)?;
    let planet = world
        .universe
        .planets
        .get_mut(&seat_place)
        .ok_or(Refusal::UnknownWorld)?;
    if !planet.affords(price) {
        return Err(Refusal::CannotPay(price));
    }
    planet.pay_price(price);
    Ok(())
}

/// Carries out `order` of `player` at `moment`.
///
/// # Errors
///
/// Refuses what the rules of politics do not allow.
pub fn apply(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    order: &Order,
) -> Result<Vec<Event>, Refusal> {
    if !world.players.contains_key(&player) {
        return Err(Refusal::UnknownPlayer);
    }
    super::realm_mut(world, player);
    let mut events = Vec::new();
    let deeds = match order {
        Order::Enact { statute, option } => vec![enact(world, settings, moment, player, *statute, *option)?],
        Order::MoveSeat { target } => vec![move_seat(world, settings, moment, player, *target)?],
        Order::ChangeForm { world: place, form } => {
            owned_by(world, player, *place)?;
            let entry = world.politics.make_mut().worlds.entry(*place).or_default();
            if entry.form == *form {
                return Err(refuse(format!("Die Welt lebt schon unter {}", form.label())));
            }
            entry.form = *form;
            let weight = settings.value(Param::PoliticsFormChangeMood, moment);
            remember(world, settings, *place, Cause::Granted, weight, moment);
            vec![Deed::FormChanged {
                world: *place,
                form: *form,
            }]
        }
        Order::Answer { world: place, answer } => vec![respond(world, settings, moment, player, *place, *answer)?],
        Order::Measure { world: place, measure } => {
            owned_by(world, player, *place)?;
            vec![take_measure(world, settings, moment, player, *place, *measure)?]
        }
        Order::Follow { office } => {
            let proposal = proposal(world, settings, moment, player, *office)
                .ok_or_else(|| refuse(format!("{} schlägt gerade nichts vor", office.label())))?;
            events.extend(follow(world, settings, moment, player, proposal)?);
            if let Some(advisor) = council_of(world, player, *office) {
                let gain = settings.value(Param::PoliticsLoyaltyFollowed, moment);
                advisor.shift(settings, moment, gain, false);
                advisor.ignored = 0;
            }
            vec![Deed::Followed { office: *office }]
        }
        Order::Defer { office } => {
            let limit = settings.value(Param::PoliticsIgnoredLimit, moment);
            let loss = settings.value(Param::PoliticsLoyaltyIgnored, moment);
            let advisor = council_of(world, player, *office)
                .ok_or_else(|| refuse(format!("Der Sitz {} ist leer", office.label())))?;
            advisor.ignored += 1;
            let offended = advisor.ignored >= limit;
            if offended {
                advisor.shift(settings, moment, -loss, true);
                advisor.ignored = 0;
            }
            vec![Deed::Deferred {
                office: *office,
                offended,
            }]
        }
        Order::Silence { office } => {
            let entry = world.politics.make_mut().realms.entry(player).or_default();
            if !entry.silenced.contains(office) {
                entry.silenced.push(*office);
            }
            vec![Deed::Silenced { office: *office }]
        }
        Order::Appoint { office } => {
            let loyalty = settings.value(Param::PoliticsLoyaltyRestaff, moment);
            let entry = world.politics.make_mut().realms.entry(player).or_default();
            if entry.council.contains_key(office) {
                return Err(refuse(format!("Der Sitz {} ist besetzt", office.label())));
            }
            let stream = u64::try_from(entry.enacted.len() + entry.sectors.len()).unwrap_or(0);
            let advisor = Advisor::drawn(*office, seed_of(player, stream, moment), loyalty, moment);
            let name = advisor.name.clone();
            entry.council.insert(*office, advisor);
            vec![Deed::Appointed { office: *office, name }]
        }
        Order::CutSector { name, worlds } => vec![cut_sector(world, settings, moment, player, name, worlds)?],
        Order::SetFocus { sector, focus } => {
            sector_of(world, player, *sector)?.focus = *focus;
            vec![Deed::FocusSet {
                sector: *sector,
                focus: *focus,
            }]
        }
        Order::FreeHand { sector, free } => vec![set_free_hand(world, settings, moment, player, *sector, *free)?],
    };
    let mut every = deeds;
    every.extend(departures(world, settings, moment, player));
    every.extend(demands(world, settings, moment, player));
    events.extend(
        every
            .into_iter()
            .map(|deed| world.event(settings, moment, EventKind::Politics { player, deed })),
    );
    Ok(events)
}

fn council_of(world: &mut World, player: PlayerId, office: Office) -> Option<&mut Advisor> {
    world
        .politics
        .make_mut()
        .realms
        .get_mut(&player)
        .and_then(|entry| entry.council.get_mut(&office))
}

fn sector_of(world: &mut World, player: PlayerId, index: usize) -> Result<&mut Sector, Refusal> {
    world
        .politics
        .make_mut()
        .realms
        .get_mut(&player)
        .and_then(|entry| entry.sectors.get_mut(index))
        .ok_or_else(|| refuse("Diesen Sektor gibt es nicht"))
}

/// Why `statute` cannot be set to `option` now, if it cannot. A repeal (back
/// to the start) is never blocked by the houses of an estates council.
#[must_use]
pub fn blocked(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    statute: Law,
    option: usize,
) -> Option<String> {
    let form = seat_form(world, player);
    let stored = realm(world, player);
    if form != Form::Tyranny {
        for (office, advisor) in &stored.council {
            if office.guards(statute) && advisor.standing(settings, moment) >= Standing::Blocking {
                return Some(format!(
                    "{} {} blockiert Gesetze seines Bereichs (Treue {})",
                    office.label(),
                    advisor.name,
                    advisor.loyalty_at(settings, moment)
                ));
            }
        }
    }
    if statute.touches_estates() && option != statute.start() {
        let limit = settings.value(Param::PoliticsEstatesBlockMood, moment);
        for place in worlds_of(world, player) {
            if polity(world, place).form == Form::Estates && mood(world, settings, moment, place) < limit {
                let name = world.universe.planets.get(&place).map(|planet| planet.name.clone());
                return Some(format!(
                    "Die Häuser im Ständerat von {} blockieren Gesetze zu ihren Rechten",
                    name.unwrap_or_default()
                ));
            }
        }
    }
    None
}

/// How much a flood law that costs `cost` takes from the mood of `place`,
/// before the traits weigh it: each world measures it by its own form
/// against the form of the seat world; the seat world itself is spared.
#[must_use]
pub fn world_minds(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    place: Place,
    cost: i64,
) -> i64 {
    if seat(world, player) == Some(place) {
        return 0;
    }
    let affect = super::laws::flood_affect(polity(world, place).form, seat_form(world, player), settings, moment);
    (cost.saturating_mul(affect) + PER_MILLE / 2) / PER_MILLE
}

/// The number of laws that count now and what the next one costs.
#[must_use]
pub fn flood(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> (Temper, i64, i64) {
    let stored = realm(world, player);
    let temper = Temper::under(seat_form(world, player), settings, moment).stretched(
        &stored.enacted,
        moment,
        settings.value(Param::PoliticsWeekMs, moment),
    );
    let count = temper.count(&stored.enacted, moment);
    (temper, count, temper.cost(count + 1))
}

/// The change of mood `law` set to `option` brings `place` (before the
/// traits weigh it and before the flood).
#[must_use]
pub fn law_effect(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    statute: Law,
    option: usize,
) -> i64 {
    let Some(param) = statute.mood() else { return 0 };
    let current = realm(world, player).option_of(statute);
    let steps = i64::try_from(option).unwrap_or(0) - i64::try_from(current).unwrap_or(0);
    settings.value(param, moment).saturating_mul(steps)
}

fn enact(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    statute: Law,
    option: usize,
) -> Result<Deed, Refusal> {
    if option >= statute.options().len() {
        return Err(refuse("Diese Wahl gibt es nicht"));
    }
    if realm(world, player).option_of(statute) == option {
        return Err(refuse(format!(
            "{}: {} gilt schon",
            statute.label(),
            statute.options()[option]
        )));
    }
    if let Some(reason) = blocked(world, settings, moment, player, statute, option) {
        return Err(refuse(reason));
    }
    let (temper, _count, next) = flood(world, settings, moment, player);
    let repeal = option == statute.start();
    let cost = if repeal && temper.repeal < 0 { 0 } else { next };
    let effect = law_effect(world, settings, moment, player, statute, option);
    let places = worlds_of(world, player);
    for place in &places {
        if effect != 0 {
            remember(world, settings, *place, Cause::Law, effect, moment);
        }
        let minds = world_minds(world, settings, moment, player, *place, cost);
        if minds > 0 {
            remember(world, settings, *place, Cause::Law, -minds, moment);
        }
    }
    let entry = world.politics.make_mut().realms.entry(player).or_default();
    if cost > 0 {
        for advisor in entry.council.values_mut() {
            advisor.shift(settings, moment, -cost, true);
        }
    }
    entry.laws.insert(statute, option);
    entry.enacted.push(Enactment {
        statute,
        option,
        moment,
        cost,
        repeal,
    });
    Ok(Deed::Enacted { statute, option, cost })
}

/// When the seat may move again, if it is locked at `moment`.
#[must_use]
pub fn seat_locked_until(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> Option<GameMs> {
    let moved = realm(world, player).seat_moved?;
    let until = GameMs(
        moved
            .0
            .saturating_add(weeks(settings, moment, Param::PoliticsSeatLockWeeks)),
    );
    (until > moment).then_some(until)
}

/// The price of moving the seat.
#[must_use]
pub fn seat_price(settings: &Settings, moment: GameMs) -> Price {
    Price {
        adamant: settings.value(Param::PoliticsSeatCostAdamant, moment),
        psikristall: settings.value(Param::PoliticsSeatCostPsikristall, moment),
    }
}

fn move_seat(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    target: Place,
) -> Result<Deed, Refusal> {
    owned_by(world, player, target)?;
    let from = seat(world, player).ok_or(Refusal::UnknownPlayer)?;
    if from == target {
        return Err(refuse("Der Herrschersitz ist schon hier"));
    }
    if seat_locked_until(world, settings, moment, player).is_some() {
        return Err(refuse("Der Herrschersitz ist noch gesperrt"));
    }
    if polity(world, from).occupier.is_some() {
        return Err(refuse("Ohne Zustimmung des Besatzers zieht der Herrschersitz nicht um"));
    }
    pay_from_seat(world, player, seat_price(settings, moment))?;
    let entry = world.politics.make_mut().realms.entry(player).or_default();
    entry.seat = Some(target);
    entry.seat_moved = Some(moment);
    Ok(Deed::SeatMoved { from, target })
}

/// What a feast on the world at `place` brings, before its traits: a
/// republic gains `politics.republic_feast_share` ‰ of it (§91).
#[must_use]
pub fn feast_weight(world: &World, settings: &Settings, moment: GameMs, place: Place) -> i64 {
    let weight = settings.value(Param::PoliticsFeastMood, moment);
    if polity(world, place).form == Form::Republic {
        weight.saturating_mul(settings.value(Param::PoliticsRepublicFeastShare, moment)) / PER_MILLE
    } else {
        weight
    }
}

/// `weight` as the herald's loyalty lets it work: feasts and gifts weigh less
/// when the spokesman grumbles or sabotages (§87).
fn heralded(world: &World, settings: &Settings, moment: GameMs, player: PlayerId, weight: i64) -> i64 {
    (weight.saturating_mul(super::office_share(world, settings, moment, player, Office::Herald)) + PER_MILLE / 2)
        / PER_MILLE
}

fn take_measure(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    place: Place,
    measure: Measure,
) -> Result<Deed, Refusal> {
    pay_from_seat(world, player, measure.price(settings, moment))?;
    let value = |param| settings.value(param, moment);
    match measure {
        Measure::Feast => {
            let weight = heralded(
                world,
                settings,
                moment,
                player,
                feast_weight(world, settings, moment, place),
            );
            remember(world, settings, place, Cause::Feast, weight, moment);
        }
        Measure::TaxGift => {
            remember(
                world,
                settings,
                place,
                Cause::TaxGift,
                heralded(world, settings, moment, player, value(Param::PoliticsTaxgiftMood)),
                moment,
            );
            for other in worlds_of(world, player) {
                if other != place && polity(world, other).traits.contains(&Trait::Envious) {
                    remember(
                        world,
                        settings,
                        other,
                        Cause::TaxGift,
                        value(Param::PoliticsTaxgiftEnvy),
                        moment,
                    );
                }
            }
        }
        Measure::Garrison => {
            world.politics.make_mut().worlds.entry(place).or_default().garrison +=
                value(Param::PoliticsGarrisonStrength);
            remember(
                world,
                settings,
                place,
                Cause::Garrison,
                value(Param::PoliticsGarrisonMood),
                moment,
            );
        }
    }
    Ok(Deed::Measured { world: place, measure })
}

fn put_down(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId, place: Place) {
    let value = |param| settings.value(param, moment);
    remember(
        world,
        settings,
        place,
        Cause::PutDown,
        value(Param::PoliticsPutdownMood),
        moment,
    );
    for other in worlds_of(world, player) {
        if other != place && polity(world, other).traits.contains(&Trait::FreedomLoving) {
            remember(
                world,
                settings,
                other,
                Cause::Heard,
                value(Param::PoliticsPutdownHeard),
                moment,
            );
        }
    }
}

fn respond(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    place: Place,
    answer: Answer,
) -> Result<Deed, Refusal> {
    owned_by(world, player, place)?;
    if answer == Answer::Deliver {
        deliver(world, settings, moment, player, place)?;
        return Ok(Deed::Answered {
            world: place,
            answer,
            settled: true,
        });
    }
    let value = |param| settings.value(param, moment);
    let situation = polity(world, place)
        .situation
        .ok_or_else(|| refuse("Diese Welt fordert gerade nichts"))?;
    let uprising = matches!(situation, Situation::Uprising { .. });
    let fits = match answer {
        Answer::AskGuild | Answer::Alone => uprising,
        Answer::AllowPeople | Answer::Estates | Answer::Delegate | Answer::LowerDues => !uprising,
        Answer::Deliver | Answer::PutDown | Answer::Troops => true,
    };
    if !fits {
        return Err(refuse("Diese Antwort passt nicht zu dem, was die Welt tut"));
    }
    let granted = value(Param::PoliticsGrantedMood);
    let mut settled = true;
    match answer {
        Answer::AllowPeople | Answer::Estates => {
            let form = if answer == Answer::AllowPeople {
                Form::People
            } else {
                Form::Estates
            };
            world.politics.make_mut().worlds.entry(place).or_default().form = form;
            remember(world, settings, place, Cause::Granted, granted, moment);
        }
        Answer::PutDown | Answer::Alone | Answer::Troops => {
            settled = force(
                world,
                settings,
                moment,
                player,
                place,
                situation,
                answer == Answer::Troops,
            );
        }
        Answer::AskGuild => {
            pay_from_seat(
                world,
                player,
                Price {
                    adamant: 0,
                    psikristall: value(Param::PoliticsGuildFee),
                },
            )?;
            remember(
                world,
                settings,
                place,
                Cause::PutDown,
                value(Param::PoliticsGuildMood),
                moment,
            );
        }
        Answer::Delegate => {
            let weight = value(Param::PoliticsGovernorSettleMood);
            remember(world, settings, place, Cause::Granted, weight, moment);
        }
        Answer::LowerDues => {
            remember(
                world,
                settings,
                place,
                Cause::TaxGift,
                value(Param::PoliticsTaxgiftMood),
                moment,
            );
        }
        Answer::Deliver => {}
    }
    if settled {
        calm(world, settings, moment, place);
    }
    Ok(Deed::Answered {
        world: place,
        answer,
        settled,
    })
}

/// Puts a demand or an uprising down; `false` when the garrison is too weak.
fn force(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    place: Place,
    situation: Situation,
    troops: bool,
) -> bool {
    let value = |param| settings.value(param, moment);
    let strength = match situation {
        Situation::Uprising { strength, .. } => strength,
        Situation::Demand { .. } => 0,
    };
    if troops {
        world.politics.make_mut().worlds.entry(place).or_default().garrison += value(Param::PoliticsGarrisonStrength);
    }
    if polity(world, place).garrison >= strength {
        put_down(world, settings, moment, player, place);
        return true;
    }
    if let Some(Situation::Uprising { strength, .. }) =
        &mut world.politics.make_mut().worlds.entry(place).or_default().situation
    {
        *strength += value(Param::PoliticsUprisingGrowth);
    }
    remember(
        world,
        settings,
        place,
        Cause::PutDown,
        value(Param::PoliticsSpreadMood),
        moment,
    );
    false
}

fn deliver(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    place: Place,
) -> Result<(), Refusal> {
    let amount = settings.value(Param::PoliticsDelivery, moment);
    let from = seat(world, player).ok_or(Refusal::UnknownPlayer)?;
    let wants: Vec<Good> = world
        .universe
        .planets
        .get(&place)
        .map_or_else(Vec::new, |planet| planet.wants.keys().copied().collect());
    let mut moved = Vec::new();
    if let Some(source) = world.universe.planets.get_mut(&from) {
        for good in wants {
            let taken = amount.min(source.stock_of(good));
            if taken > 0 {
                *source.stock.entry(good).or_insert(0) -= taken;
                moved.push((good, taken));
            }
        }
    }
    if moved.is_empty() {
        return Err(refuse("Der Kernsektor hat nichts, was dort fehlt"));
    }
    if let Some(target) = world.universe.planets.get_mut(&place) {
        for (good, taken) in moved {
            *target.stock.entry(good).or_insert(0) += taken;
        }
    }
    Ok(())
}

fn cut_sector(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    name: &str,
    places: &[Place],
) -> Result<Deed, Refusal> {
    let name = name.trim();
    if name.is_empty() || places.is_empty() {
        return Err(refuse("Ein Sektor braucht einen Namen und Welten"));
    }
    let most = usize::try_from(settings.value(Param::PoliticsSectorMaxWorlds, moment)).unwrap_or(usize::MAX);
    if places.len() > most {
        return Err(refuse("Zu viele Welten für einen Sektor"));
    }
    for place in places {
        owned_by(world, player, *place)?;
    }
    let loyalty = settings.value(Param::PoliticsLoyaltyStart, moment);
    let entry = world.politics.make_mut().realms.entry(player).or_default();
    for sector in &mut entry.sectors {
        sector.worlds.retain(|place| !places.contains(place));
    }
    let stream = u64::try_from(entry.sectors.len()).unwrap_or(0);
    let governor = Advisor::governor(seed_of(player, stream, moment), loyalty, moment);
    let governor_name = governor.name.clone();
    entry.sectors.push(Sector {
        name: name.to_owned(),
        worlds: places.to_vec(),
        governor: Some(governor),
        focus: Focus::default(),
        free_hand: false,
    });
    Ok(Deed::SectorCut {
        name: name.to_owned(),
        worlds: places.len(),
        governor: governor_name,
    })
}

/// Advisors under the line of leaving go, or rebel (§87).
fn departures(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId) -> Vec<Deed> {
    let tyranny = seat_form(world, player) == Form::Tyranny;
    let leaving: Vec<(Office, Advisor)> = world.politics.realms.get(&player).map_or_else(Vec::new, |entry| {
        entry
            .council
            .iter()
            .filter(|(_, advisor)| advisor.standing(settings, moment) == Standing::Leaving)
            .map(|(office, advisor)| (*office, advisor.clone()))
            .collect()
    });
    let mut deeds = Vec::new();
    for (office, advisor) in leaving {
        if let Some(entry) = world.politics.make_mut().realms.get_mut(&player) {
            entry.council.remove(&office);
        }
        let rebelled = advisor.rebellious() && !tyranny;
        if rebelled {
            let weight = settings.value(Param::PoliticsSpreadMood, moment);
            for place in worlds_of(world, player) {
                remember(world, settings, place, Cause::Heard, weight, moment);
            }
        }
        deeds.push(Deed::Left {
            office,
            name: advisor.name,
            rebelled,
            defected: !rebelled && office != Office::Treasurer,
        });
    }
    deeds
}

/// Whether the world lies in a sector whose governor has a free hand.
#[must_use]
pub fn free_hand(world: &World, player: PlayerId, place: Place) -> bool {
    world.politics.realms.get(&player).is_some_and(|entry| {
        entry
            .sector_of(place)
            .is_some_and(|index| entry.sectors[index].free_hand && entry.sectors[index].governor.is_some())
    })
}

/// Ends the situation of a world; it raises no new demand for a while.
fn calm(world: &mut World, settings: &Settings, moment: GameMs, place: Place) {
    let entry = world.politics.make_mut().worlds.entry(place).or_default();
    entry.situation = None;
    entry.calm_until = Some(GameMs(moment.0.saturating_add(weeks(
        settings,
        moment,
        Param::PoliticsDemandWeeks,
    ))));
}

fn set_free_hand(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    sector: usize,
    free: bool,
) -> Result<Deed, Refusal> {
    sector_of(world, player, sector)?.free_hand = free;
    if free {
        settle_open_demands(world, settings, moment, player, sector);
    }
    Ok(Deed::FreeHandSet { sector, free })
}

/// The governor of the sector answers the report of a world as with
/// `Answer::Delegate`: the world feels granted and is calm for a while.
fn governor_settles(world: &mut World, settings: &Settings, moment: GameMs, place: Place) {
    let weight = settings.value(Param::PoliticsGovernorSettleMood, moment);
    remember(world, settings, place, Cause::Granted, weight, moment);
    calm(world, settings, moment, place);
}

/// With a free hand given, the governor of `sector` settles the open demands
/// of its worlds (uprisings stay with the ruler; other sectors keep theirs).
fn settle_open_demands(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId, sector: usize) {
    let places = realm(world, player)
        .sectors
        .get(sector)
        .map_or_default(|entry| entry.worlds.clone());
    for place in places {
        let demanding = matches!(polity(world, place).situation, Some(Situation::Demand { .. }));
        if demanding && free_hand(world, player, place) {
            governor_settles(world, settings, moment, place);
        }
    }
}

/// Worlds under the line of demands that have no situation yet raise one.
fn demands(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId) -> Vec<Deed> {
    let limit = settings.value(Param::PoliticsDemandMood, moment);
    let deadline = GameMs(
        moment
            .0
            .saturating_add(weeks(settings, moment, Param::PoliticsDemandWeeks)),
    );
    let mut deeds = Vec::new();
    for place in worlds_of(world, player) {
        let current = polity(world, place);
        let quiet = current.calm_until.is_some_and(|until| until > moment);
        if current.situation.is_none() && !quiet && mood(world, settings, moment, place) < limit {
            if free_hand(world, player, place) {
                governor_settles(world, settings, moment, place);
                continue;
            }
            world.politics.make_mut().worlds.entry(place).or_default().situation = Some(Situation::Demand {
                since: moment,
                deadline,
            });
            deeds.push(Deed::DemandRaised { world: place });
        }
    }
    deeds
}

/// Lets every deadline up to `until` pass: an unanswered demand becomes an
/// uprising or a grudge, an uprising loots and spreads to the next world.
pub fn settle(world: &mut World, settings: &Settings, until: GameMs) {
    loop {
        let next = world
            .politics
            .worlds
            .iter()
            .filter_map(|(place, polity)| polity.situation.map(|situation| (situation.deadline(), *place)))
            .filter(|(deadline, _)| *deadline <= until)
            .min();
        let Some((deadline, place)) = next else { return };
        pass_deadline(world, settings, deadline, place);
    }
}

fn pass_deadline(world: &mut World, settings: &Settings, moment: GameMs, place: Place) {
    let value = |param| settings.value(param, moment);
    let owner = world.universe.planets.get(&place).and_then(|planet| planet.owner);
    let Some(player) = owner else {
        world.politics.make_mut().worlds.entry(place).or_default().situation = None;
        return;
    };
    let current = polity(world, place).situation;
    let uprising_weeks = weeks(settings, moment, Param::PoliticsUprisingWeeks);
    match current {
        Some(Situation::Demand { .. }) if free_hand(world, player, place) => {
            governor_settles(world, settings, moment, place);
        }
        Some(Situation::Demand { .. }) => {
            let level = mood(world, settings, moment, place);
            let line = value(Param::PoliticsUprisingMood);
            if level < line {
                world.politics.make_mut().worlds.entry(place).or_default().situation = Some(Situation::Uprising {
                    since: moment,
                    deadline: GameMs(moment.0.saturating_add(uprising_weeks)),
                    strength: value(Param::PoliticsUprisingBase)
                        .saturating_add((line - level).saturating_mul(value(Param::PoliticsUprisingPerPoint))),
                });
            } else {
                remember(
                    world,
                    settings,
                    place,
                    Cause::Refused,
                    value(Param::PoliticsRefusedMood),
                    moment,
                );
                calm(world, settings, moment, place);
            }
        }
        Some(Situation::Uprising { since, strength, .. }) => {
            let loot = value(Param::PoliticsUprisingLoot);
            if let Some(planet) = world.universe.planets.get_mut(&place) {
                for amount in planet.stock.values_mut() {
                    *amount -= *amount * loot / PER_MILLE;
                }
            }
            world.politics.make_mut().worlds.entry(place).or_default().situation = Some(Situation::Uprising {
                since,
                deadline: GameMs(moment.0.saturating_add(uprising_weeks)),
                strength: strength.saturating_add(value(Param::PoliticsUprisingGrowth)),
            });
            if let Some(next) = neighbour(world, player, place) {
                remember(
                    world,
                    settings,
                    next,
                    Cause::Heard,
                    value(Param::PoliticsSpreadMood),
                    moment,
                );
                demands(world, settings, moment, player);
            }
        }
        None => {}
    }
}

/// The next own world after `place` in a fixed order, round the realm.
fn neighbour(world: &World, player: PlayerId, place: Place) -> Option<Place> {
    let places = worlds_of(world, player);
    let index = places.iter().position(|other| *other == place)?;
    let next = places[(index + 1) % places.len()];
    (next != place).then_some(next)
}

/// What the seat `office` of `player` proposes now, if anything.
#[must_use]
pub fn proposal(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    office: Office,
) -> Option<Proposal> {
    let stored = realm(world, player);
    if stored.silenced.contains(&office) || !stored.council.contains_key(&office) {
        return None;
    }
    let places = worlds_of(world, player);
    let rates = Rates::valid_at(settings, moment);
    let warning = settings.value(Param::WorldsFullWarning, moment);
    let found = |kind: Proposed, test: &dyn Fn(Place) -> bool| {
        places.iter().copied().find(|place| test(*place)).map(|place| Proposal {
            office,
            kind,
            world: place,
        })
    };
    let planet = |place: Place| world.universe.planets.get(&place);
    match office {
        Office::Treasurer => found(Proposed::Cathedral, &|place| {
            planet(place).is_some_and(|found_planet| found_planet.energy(&rates).is_short())
        })
        .or_else(|| {
            found(Proposed::Vault, &|place| {
                planet(place).is_some_and(|found_planet| {
                    Good::RAW.iter().any(|good| {
                        found_planet.stock_of(*good).saturating_mul(PER_MILLE)
                            >= found_planet.store(*good, &rates).saturating_mul(warning)
                    })
                })
            })
        })
        .or_else(|| {
            let line = settings.value(Param::PoliticsDemandMood, moment);
            found(Proposed::Feast, &|place| {
                polity(world, place).situation.is_none() && mood(world, settings, moment, place) < line
            })
        }),
        Office::Marshal => found(Proposed::Garrison, &|place| {
            let entry = polity(world, place);
            matches!(entry.situation, Some(Situation::Uprising { strength, .. }) if entry.garrison < strength)
        }),
        Office::Herald => found(Proposed::Estates, &|place| {
            matches!(polity(world, place).situation, Some(Situation::Demand { .. }))
        }),
        Office::Spymaster | Office::Astronomer => None,
    }
}

fn follow(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    proposal: Proposal,
) -> Result<Vec<Event>, Refusal> {
    let place = proposal.world;
    let raise = |facility| Command::Raise {
        player,
        world: place,
        facility,
    };
    match proposal.kind {
        Proposed::Cathedral => world.apply(settings, moment, &raise(Facility::SunCathedral)),
        Proposed::Vault => world.apply(settings, moment, &raise(Facility::Vault)),
        Proposed::Feast => take_measure(world, settings, moment, player, place, Measure::Feast)
            .map(|deed| vec![world.event(settings, moment, EventKind::Politics { player, deed })]),
        Proposed::Garrison => take_measure(world, settings, moment, player, place, Measure::Garrison)
            .map(|deed| vec![world.event(settings, moment, EventKind::Politics { player, deed })]),
        Proposed::Estates => respond(world, settings, moment, player, place, Answer::Estates)
            .map(|deed| vec![world.event(settings, moment, EventKind::Politics { player, deed })]),
    }
}

/// The polity of a world, for windows that need it without a clone.
#[must_use]
pub fn polity_ref(world: &World, place: Place) -> Option<&Polity> {
    world.politics.worlds.get(&place)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::politics::{Polity, Trait};

    const LEA: PlayerId = PlayerId(1);

    #[test]
    fn a_departure_logged_before_defection_existed_still_reads() {
        let mut old = serde_json::to_value(Deed::Left {
            office: Office::Marshal,
            name: "Vara".to_owned(),
            rebelled: false,
            defected: true,
        })
        .expect("a deed serializes");
        let fields = old
            .as_object_mut()
            .and_then(|deed| deed.values_mut().next())
            .and_then(serde_json::Value::as_object_mut)
            .expect("an externally tagged variant");
        assert!(fields.remove("defected").is_some());
        let read: Deed = serde_json::from_value(old).expect("an old departure reads");
        assert_eq!(
            read,
            Deed::Left {
                office: Office::Marshal,
                name: "Vara".to_owned(),
                rebelled: false,
                defected: false,
            }
        );
    }

    struct Realm3 {
        world: World,
        settings: Settings,
        aurelia: Place,
        kestrel: Place,
        nox: Place,
    }

    fn realm3() -> Realm3 {
        let mut world = World::default();
        let settings = Settings::defaults();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let aurelia = world.players[&LEA].capital.unwrap();
        let free: Vec<Place> = world
            .universe
            .planets
            .iter()
            .filter(|(_, planet)| planet.owner.is_none())
            .map(|(place, _)| *place)
            .take(2)
            .collect();
        for place in &free {
            world.universe.grant(*place, Some(LEA));
        }
        let (kestrel, nox) = (free[0], free[1]);
        Realm3 {
            world,
            settings,
            aurelia,
            kestrel,
            nox,
        }
    }

    fn order(realm: &mut Realm3, moment: i64, order: Order) -> Result<Vec<Event>, Refusal> {
        realm.world.apply(
            &realm.settings,
            GameMs(moment),
            &Command::Politics { player: LEA, order },
        )
    }

    fn deeds(events: &[Event]) -> Vec<Deed> {
        events
            .iter()
            .filter_map(|event| match &event.kind {
                EventKind::Politics { deed, .. } => Some(deed.clone()),
                _ => None,
            })
            .collect()
    }

    fn week(realm: &Realm3) -> i64 {
        realm.settings.value(Param::PoliticsWeekMs, GameMs(0))
    }

    #[test]
    fn an_empty_seat_costs_a_share_of_the_yield_of_every_world() {
        let (ticks, deep) = (3, 40);
        let yielded = |vacant: bool| {
            let mut realm = realm3();
            if vacant {
                crate::politics::realm_mut(&mut realm.world, LEA)
                    .council
                    .remove(&Office::Treasurer);
            }
            let aurelia = realm.aurelia;
            let planet = realm.world.universe.planets.get_mut(&aurelia).unwrap();
            planet.stock.insert(Good::Adamant, 0);
            planet.facilities.insert(Facility::AdamantDrill, deep);
            planet.facilities.insert(Facility::SunCathedral, deep);
            let tick = realm.settings.value(Param::ClockTickMs, GameMs(0));
            realm.world.advance(&realm.settings, GameMs(tick * ticks));
            let stock = |place: Place| {
                realm.world.universe.planets[&place]
                    .stock
                    .get(&Good::Adamant)
                    .copied()
                    .unwrap_or(0)
            };
            (stock(realm.aurelia), 0)
        };
        let (full, _) = yielded(false);
        let (less, _) = yielded(true);
        let malus = realm3().settings.value(Param::PoliticsEmptySeatMalus, GameMs(0));
        assert!(less < full, "the world yields less: {full} against {less}");
        assert!(
            (full - less) * PER_MILLE >= full * (malus - malus / 4)
                && (full - less) * PER_MILLE <= full * (malus + malus / 4),
            "about the malus of the seat: {full} against {less}"
        );
    }

    #[test]
    fn a_flood_law_is_measured_by_each_world_and_spares_the_seat() {
        let mut realm = realm3();
        let (seat, nox) = (realm.aurelia, realm.nox);
        let minds =
            |realm: &Realm3, place, cost| world_minds(&realm.world, &realm.settings, GameMs(0), LEA, place, cost);
        let form_of = |realm: &Realm3, place| polity(&realm.world, place).form;
        assert_eq!(minds(&realm, seat, 9), 0, "the seat world is spared");
        let affect = |realm: &Realm3| {
            super::super::laws::flood_affect(
                form_of(realm, nox),
                seat_form(&realm.world, LEA),
                &realm.settings,
                GameMs(0),
            )
        };
        realm.world.politics.make_mut().worlds.entry(nox).or_default().form = Form::People;
        let affected = affect(&realm);
        assert!(affected > 0);
        assert_eq!(minds(&realm, nox, 0), 0);
        assert_eq!(minds(&realm, nox, 4), (4 * affected + PER_MILLE / 2) / PER_MILLE);
        realm
            .settings
            .change(Param::PoliticsFloodAffPeopleGovernor, 250, GameMs(0), false)
            .unwrap();
        assert_eq!(minds(&realm, nox, 2), 1, "half a point rounds up");
        assert_eq!(minds(&realm, nox, 1), 0, "a quarter of a point is nothing");
        let (one, two) = (minds(&realm, nox, 1), minds(&realm, nox, 2));
        assert!(two >= one && two > 0, "the displeasure grows with the law");
    }

    #[test]
    fn a_seat_works_by_the_loyalty_of_its_advisor_and_the_form_of_the_seat() {
        let mut realm = realm3();
        let value = |realm: &Realm3, param| realm.settings.value(param, GameMs(0));
        let (grumble, block, leave) = (
            value(&realm, Param::PoliticsLoyaltyOutput),
            value(&realm, Param::PoliticsLoyaltyBlock),
            value(&realm, Param::PoliticsLoyaltyLeave),
        );
        let (mild, harsh) = (
            value(&realm, Param::PoliticsOutputMalus),
            value(&realm, Param::PoliticsSabotageMalus),
        );
        let share = |realm: &Realm3| {
            crate::politics::office_share(&realm.world, &realm.settings, GameMs(0), LEA, Office::Marshal)
        };
        let set = |realm: &mut Realm3, loyalty| {
            crate::politics::realm_mut(&mut realm.world, LEA)
                .council
                .get_mut(&Office::Marshal)
                .unwrap()
                .loyalty = loyalty;
        };
        let full = PER_MILLE;
        assert_eq!(share(&realm), full);
        set(&mut realm, grumble - 1);
        assert_eq!(share(&realm), full - mild);
        set(&mut realm, block - 1);
        assert_eq!(share(&realm), full - harsh);
        set(&mut realm, leave - 1);
        assert_eq!(share(&realm), full - harsh);
        crate::politics::realm_mut(&mut realm.world, LEA)
            .council
            .remove(&Office::Marshal);
        assert_eq!(
            share(&realm),
            full - harsh,
            "a vacated seat works as badly as a sabotaging one"
        );
        let pace = |realm: &Realm3| crate::politics::flight_pace(&realm.world, &realm.settings, GameMs(0), LEA);
        assert_eq!(pace(&realm), full + harsh);
        let aurelia = realm.aurelia;
        realm.world.politics.make_mut().worlds.entry(aurelia).or_default().form = Form::Tyranny;
        assert_eq!(share(&realm), full - harsh, "an empty seat costs even under tyranny");
        assert_eq!(pace(&realm), full + harsh);
        crate::politics::realm_mut(&mut realm.world, LEA).draw(LEA);
        let held = |realm: &mut Realm3, loyalty| {
            let council = &mut crate::politics::realm_mut(&mut realm.world, LEA).council;
            let advisor = council
                .entry(Office::Marshal)
                .or_insert_with(|| Advisor::drawn(Office::Marshal, 1, loyalty, GameMs(0)));
            advisor.loyalty = loyalty;
        };
        for loyalty in [block - 1, leave - 1] {
            held(&mut realm, loyalty);
            assert_eq!(
                share(&realm),
                full - mild,
                "nobody sabotages under tyranny at {loyalty}"
            );
        }
        assert_eq!(pace(&realm), full + mild);
        let treasurer = |realm: &Realm3| {
            crate::politics::office_share(&realm.world, &realm.settings, GameMs(0), LEA, Office::Treasurer)
        };
        crate::politics::realm_mut(&mut realm.world, LEA)
            .council
            .remove(&Office::Treasurer);
        assert_eq!(
            treasurer(&realm),
            full - value(&realm, Param::PoliticsEmptySeatMalus),
            "the treasurer's empty seat has its own number"
        );
    }

    #[test]
    fn the_spymaster_and_the_astronomer_set_the_pace_of_reports_and_research() {
        let mut realm = realm3();
        let slow = realm.settings.value(Param::PoliticsSabotageMalus, GameMs(0));
        for (office, pace) in [
            (
                Office::Spymaster,
                crate::politics::aging_pace as fn(&World, &Settings, GameMs, PlayerId) -> i64,
            ),
            (Office::Astronomer, crate::politics::research_pace),
        ] {
            assert_eq!(pace(&realm.world, &realm.settings, GameMs(0), LEA), PER_MILLE);
            crate::politics::realm_mut(&mut realm.world, LEA)
                .council
                .remove(&office);
            assert_eq!(pace(&realm.world, &realm.settings, GameMs(0), LEA), PER_MILLE + slow);
        }
        assert_eq!(
            crate::politics::loyalty_of(&realm.world, &realm.settings, GameMs(0), LEA, Office::Herald),
            Some(realm.settings.value(Param::PoliticsLoyaltyStart, GameMs(0)))
        );
        assert_eq!(
            crate::politics::loyalty_of(&realm.world, &realm.settings, GameMs(0), LEA, Office::Astronomer),
            None
        );
    }

    #[test]
    fn a_herald_who_works_less_weakens_feasts_and_gifts() {
        let mood_after = |herald_gone: bool| {
            let mut realm = realm3();
            if herald_gone {
                crate::politics::realm_mut(&mut realm.world, LEA)
                    .council
                    .remove(&Office::Herald);
            }
            let (kestrel, base) = (
                realm.kestrel,
                mood(&realm.world, &realm.settings, GameMs(0), realm.kestrel),
            );
            order(
                &mut realm,
                0,
                Order::Measure {
                    world: kestrel,
                    measure: Measure::TaxGift,
                },
            )
            .unwrap();
            mood(&realm.world, &realm.settings, GameMs(0), kestrel) - base
        };
        let (full, weak) = (mood_after(false), mood_after(true));
        assert!(full > 0 && weak > 0 && weak < full, "{weak} against {full}");
    }

    #[test]
    fn a_weight_is_weakened_by_the_herald_and_rounded_to_the_nearest_point() {
        let mut realm = realm3();
        let weigh = |realm: &Realm3, weight| heralded(&realm.world, &realm.settings, GameMs(0), LEA, weight);
        assert_eq!(weigh(&realm, 14), 14);
        crate::politics::realm_mut(&mut realm.world, LEA)
            .council
            .remove(&Office::Herald);
        let kept = PER_MILLE - realm.settings.value(Param::PoliticsSabotageMalus, GameMs(0));
        assert_eq!(weigh(&realm, 14), (14 * kept + PER_MILLE / 2) / PER_MILLE);
        assert_eq!(weigh(&realm, 1), (kept + PER_MILLE / 2) / PER_MILLE);
        assert_eq!(weigh(&realm, 0), 0);
    }

    #[test]
    fn a_herald_who_works_less_weakens_a_feast_too() {
        let moods = |herald_gone: bool| {
            let mut realm = realm3();
            if herald_gone {
                crate::politics::realm_mut(&mut realm.world, LEA)
                    .council
                    .remove(&Office::Herald);
            }
            let (kestrel, capital) = (realm.kestrel, realm.aurelia);
            let price = Measure::Feast.price(&realm.settings, GameMs(0));
            realm
                .world
                .universe
                .planets
                .get_mut(&capital)
                .unwrap()
                .stock
                .insert(Good::Psikristall, price.psikristall);
            order(
                &mut realm,
                0,
                Order::Measure {
                    world: kestrel,
                    measure: Measure::Feast,
                },
            )
            .unwrap();
            mood(&realm.world, &realm.settings, GameMs(0), kestrel)
        };
        assert!(moods(true) < moods(false));
    }

    #[test]
    fn an_ambitious_advisor_defects_under_tyranny_instead_of_rebelling() {
        let mut realm = realm3();
        let aurelia = realm.aurelia;
        realm.world.politics.make_mut().worlds.entry(aurelia).or_default().form = Form::Tyranny;
        let council = &mut crate::politics::realm_mut(&mut realm.world, LEA).council;
        let advisor = council.get_mut(&Office::Spymaster).unwrap();
        advisor.traits = vec![Trait::Ambitious];
        advisor.loyalty = 5;
        let events = order(
            &mut realm,
            0,
            Order::Silence {
                office: Office::Marshal,
            },
        )
        .unwrap();
        assert!(deeds(&events).iter().any(|deed| matches!(
            deed,
            Deed::Left {
                office: Office::Spymaster,
                rebelled: false,
                defected: true,
                ..
            }
        )));
    }

    #[test]
    fn an_advisor_who_does_not_rebel_goes_over_to_the_enemy_but_the_treasurer_only_leaves() {
        let mut realm = realm3();
        let council = &mut crate::politics::realm_mut(&mut realm.world, LEA).council;
        for office in [Office::Marshal, Office::Treasurer] {
            let advisor = council.get_mut(&office).unwrap();
            advisor.traits = vec![Trait::Pragmatic];
            advisor.loyalty = 10;
        }
        let events = order(
            &mut realm,
            0,
            Order::Silence {
                office: Office::Spymaster,
            },
        )
        .unwrap();
        let left: Vec<(Office, bool)> = deeds(&events)
            .iter()
            .filter_map(|deed| match deed {
                Deed::Left { office, defected, .. } => Some((*office, *defected)),
                _ => None,
            })
            .collect();
        assert!(left.contains(&(Office::Marshal, true)), "{left:?}");
        assert!(left.contains(&(Office::Treasurer, false)), "{left:?}");
    }

    #[test]
    fn a_vacant_treasurer_seat_keeps_the_share_of_the_malus() {
        let mut realm = realm3();
        let full = output_share_of(&realm, realm.aurelia);
        crate::politics::realm_mut(&mut realm.world, LEA)
            .council
            .remove(&Office::Treasurer);
        let malus = realm.settings.value(Param::PoliticsEmptySeatMalus, GameMs(0));
        assert_eq!(output_share_of(&realm, realm.aurelia), full - malus);
    }

    #[test]
    fn how_often_the_world_is_advanced_does_not_change_the_yield() {
        let vault = 100_000;
        let make = || {
            let mut realm = realm3();
            let treasurer = crate::politics::realm_mut(&mut realm.world, LEA)
                .council
                .get_mut(&Office::Treasurer)
                .unwrap();
            let block = realm.settings.value(Param::PoliticsLoyaltyBlock, GameMs(0));
            treasurer.loyalty = block - 1;
            // The seat grows loyal again after three weeks: the share changes twice.
            realm
                .settings
                .change(Param::PoliticsLoyaltyOutput, block + 5, GameMs(0), false)
                .unwrap();
            let drilled = realm.world.universe.planets.get_mut(&realm.aurelia).unwrap();
            drilled.stock.insert(Good::Adamant, 0);
            drilled.facilities.insert(Facility::AdamantDrill, 1);
            drilled.facilities.insert(Facility::SunCathedral, 40);
            drilled.facilities.insert(Facility::Vault, vault);
            realm
        };
        let weeks = 6;
        let end = GameMs(week(&make()) * weeks);
        let (mut once, mut often) = (make(), make());
        once.world.advance(&once.settings, end);
        let step = week(&often) / 3 + 1;
        let mut moment = 0;
        while moment < end.0 {
            moment = (moment + step).min(end.0);
            often.world.advance(&often.settings, GameMs(moment));
        }
        let stock = |realm: &Realm3| realm.world.universe.planets[&realm.aurelia].stock[&Good::Adamant];
        assert_eq!(stock(&once), stock(&often));
        // Each week of the clock yields by the share its first moment has.
        let reference = make();
        let tick = reference.settings.value(Param::ClockTickMs, GameMs(0));
        let valid = crate::universe::Rates::valid_at(&reference.settings, GameMs(0));
        let planet = &reference.world.universe.planets[&reference.aurelia];
        let expected: i64 = (0..weeks)
            .map(|nth| {
                let share = crate::politics::output_share(
                    &reference.world,
                    &reference.settings,
                    GameMs(nth * week(&reference)),
                    reference.aurelia,
                );
                planet.output(Good::Adamant, &valid.kept(share)) * (week(&reference) / tick)
            })
            .sum();
        assert_eq!(stock(&once), expected);
    }

    #[test]
    fn a_new_realm_has_a_full_council() {
        let realm = realm3();
        let stored = super::realm(&realm.world, LEA);
        assert_eq!(stored.council.len(), Office::ALL.len());
        assert!(stored.council.values().all(|advisor| advisor.loyalty == 60));
        assert_eq!(polity(&realm.world, realm.aurelia).people, 1_000_000);
    }

    #[test]
    fn a_law_moves_the_mood_and_the_third_costs_the_council() {
        let mut realm = realm3();
        let before = mood(&realm.world, &realm.settings, GameMs(0), realm.nox);
        let events = order(
            &mut realm,
            0,
            Order::Enact {
                statute: Law::Taxes,
                option: 2,
            },
        )
        .unwrap();
        assert_eq!(
            deeds(&events),
            vec![Deed::Enacted {
                statute: Law::Taxes,
                option: 2,
                cost: 0
            }]
        );
        assert_eq!(mood(&realm.world, &realm.settings, GameMs(0), realm.nox), before - 4);
        order(
            &mut realm,
            0,
            Order::Enact {
                statute: Law::QuietSalvage,
                option: 1,
            },
        )
        .unwrap();
        let (_, count, next) = flood(&realm.world, &realm.settings, GameMs(0), LEA);
        assert_eq!((count, next), (2, 3), "an administrative statute counts in full");
        let third = order(
            &mut realm,
            0,
            Order::Enact {
                statute: Law::Trade,
                option: 1,
            },
        )
        .unwrap();
        assert!(matches!(deeds(&third)[0], Deed::Enacted { cost: 3, .. }));
        let council = super::realm(&realm.world, LEA).council;
        assert!(council.values().all(|advisor| advisor.loyalty < 60));
        assert_eq!(
            order(
                &mut realm,
                0,
                Order::Enact {
                    statute: Law::Trade,
                    option: 1
                }
            ),
            Err(Refusal::Politics("Handel: Schutzzoll gilt schon".to_owned()))
        );
        let later = 8 * week(&realm);
        let (_, count, _) = flood(&realm.world, &realm.settings, GameMs(later), LEA);
        assert_eq!(count, 0, "after the window nothing counts");
    }

    #[test]
    fn a_disloyal_treasurer_blocks_taxes_but_not_under_tyranny() {
        let mut realm = realm3();
        let treasurer = crate::politics::realm_mut(&mut realm.world, LEA)
            .council
            .get_mut(&Office::Treasurer)
            .unwrap();
        treasurer.loyalty = 20;
        treasurer.base = 20;
        let taxes = Order::Enact {
            statute: Law::Taxes,
            option: 0,
        };
        assert!(
            matches!(order(&mut realm, 0, taxes.clone()), Err(Refusal::Politics(text)) if text.contains("blockiert"))
        );
        realm
            .world
            .politics
            .make_mut()
            .worlds
            .entry(realm.aurelia)
            .or_default()
            .form = Form::Tyranny;
        assert!(order(&mut realm, 0, taxes).is_ok());
    }

    #[test]
    fn the_seat_moves_for_a_price_and_is_locked() {
        let mut realm = realm3();
        let move_to = |target| Order::MoveSeat { target };
        let (nox, kestrel) = (realm.nox, realm.kestrel);
        let capital = realm.world.universe.planets.get_mut(&realm.aurelia).unwrap();
        capital.stock.insert(Good::Adamant, 500_000);
        capital.stock.insert(Good::Psikristall, 500_000);
        let events = order(&mut realm, 0, move_to(nox)).unwrap();
        assert_eq!(
            deeds(&events),
            vec![Deed::SeatMoved {
                from: realm.aurelia,
                target: realm.nox
            }]
        );
        assert_eq!(seat(&realm.world, LEA), Some(realm.nox));
        assert_eq!(
            realm.world.universe.planets[&realm.aurelia].stock_of(Good::Adamant),
            380_000,
            "paid from the old seat"
        );
        let later = week(&realm);
        let locked = order(&mut realm, later, move_to(kestrel));
        assert_eq!(
            locked,
            Err(Refusal::Politics("Der Herrschersitz ist noch gesperrt".to_owned()))
        );
    }

    #[test]
    fn an_occupied_seat_turns_the_bonus_and_does_not_move() {
        let mut realm = realm3();
        let nox = realm.nox;
        realm
            .world
            .politics
            .make_mut()
            .worlds
            .entry(realm.aurelia)
            .or_default()
            .occupier = Some(PlayerId(9));
        assert_eq!(mood(&realm.world, &realm.settings, GameMs(0), realm.aurelia), 72 - 8);
        assert!(matches!(
            order(&mut realm, 0, Order::MoveSeat { target: nox }),
            Err(Refusal::Politics(text)) if text.contains("Besatzer")
        ));
    }

    #[test]
    fn an_unanswered_demand_becomes_an_uprising_that_loots_and_spreads() {
        let mut realm = realm3();
        let nox = realm.nox;
        remember(&mut realm.world, &realm.settings, nox, Cause::PutDown, -60, GameMs(0));
        let events = order(
            &mut realm,
            0,
            Order::Silence {
                office: Office::Spymaster,
            },
        )
        .unwrap();
        assert!(deeds(&events).contains(&Deed::DemandRaised { world: nox }));
        let week = week(&realm);
        realm
            .world
            .universe
            .planets
            .get_mut(&nox)
            .unwrap()
            .stock
            .insert(Good::Adamant, 1000);
        realm.world.advance(&realm.settings, GameMs(2 * week));
        let Some(Situation::Uprising { strength, deadline, .. }) = polity(&realm.world, nox).situation else {
            panic!("no uprising");
        };
        assert_eq!(deadline, GameMs(4 * week));
        assert!(strength > 1000);
        realm.world.advance(&realm.settings, GameMs(4 * week));
        assert_eq!(realm.world.universe.planets[&nox].stock_of(Good::Adamant), 600, "−40 %");
        let next = neighbour(&realm.world, LEA, nox).unwrap();
        assert!(
            polity(&realm.world, next)
                .memories
                .iter()
                .any(|memory| memory.cause == Cause::Heard)
        );
    }

    #[test]
    fn the_same_history_gives_the_same_politics_seen_early_or_late() {
        let mut realm = realm3();
        remember(
            &mut realm.world,
            &realm.settings,
            realm.nox,
            Cause::PutDown,
            -60,
            GameMs(0),
        );
        order(
            &mut realm,
            0,
            Order::Silence {
                office: Office::Spymaster,
            },
        )
        .unwrap();
        let week = week(&realm);
        let direct = realm.world.as_of(&realm.settings, GameMs(9 * week));
        let mut stepped = realm.world.as_of(&realm.settings, GameMs(3 * week));
        stepped.advance(&realm.settings, GameMs(9 * week));
        assert_eq!(direct.politics, stepped.politics);
    }

    #[test]
    fn an_uprising_is_put_down_alone_only_with_a_strong_garrison() {
        let mut realm = realm3();
        let nox = realm.nox;
        realm.world.politics.make_mut().worlds.insert(
            nox,
            Polity {
                situation: Some(Situation::Uprising {
                    since: GameMs(0),
                    deadline: GameMs(1_000_000),
                    strength: 2000,
                }),
                traits: vec![Trait::Defiant],
                ..Polity::default()
            },
        );
        let alone = || Order::Answer {
            world: nox,
            answer: Answer::Alone,
        };
        let failed = order(&mut realm, 0, alone()).unwrap();
        assert!(matches!(deeds(&failed)[0], Deed::Answered { settled: false, .. }));
        order(
            &mut realm,
            0,
            Order::Measure {
                world: nox,
                measure: Measure::Garrison,
            },
        )
        .unwrap_err();
        let guild = order(
            &mut realm,
            0,
            Order::Answer {
                world: nox,
                answer: Answer::AskGuild,
            },
        );
        assert!(guild.is_err(), "Aurelia has too little Psikristall? {guild:?}");
        realm
            .world
            .universe
            .planets
            .get_mut(&realm.aurelia)
            .unwrap()
            .stock
            .insert(Good::Adamant, 1_000_000);
        for _ in 0..2 {
            order(
                &mut realm,
                0,
                Order::Measure {
                    world: nox,
                    measure: Measure::Garrison,
                },
            )
            .unwrap();
        }
        let won = order(&mut realm, 0, alone()).unwrap();
        assert!(matches!(deeds(&won)[0], Deed::Answered { settled: true, .. }));
        assert_eq!(polity(&realm.world, nox).situation, None);
    }

    #[test]
    fn a_demand_granted_changes_the_form() {
        let mut realm = realm3();
        let kestrel = realm.kestrel;
        realm
            .world
            .politics
            .make_mut()
            .worlds
            .entry(kestrel)
            .or_default()
            .situation = Some(Situation::Demand {
            since: GameMs(0),
            deadline: GameMs(5),
        });
        assert_eq!(
            order(
                &mut realm,
                0,
                Order::Answer {
                    world: kestrel,
                    answer: Answer::AskGuild
                }
            ),
            Err(Refusal::Politics(
                "Diese Antwort passt nicht zu dem, was die Welt tut".to_owned()
            ))
        );
        order(
            &mut realm,
            0,
            Order::Answer {
                world: kestrel,
                answer: Answer::AllowPeople,
            },
        )
        .unwrap();
        assert_eq!(polity(&realm.world, kestrel).form, Form::People);
        assert_eq!(polity(&realm.world, kestrel).situation, None);
    }

    #[test]
    fn the_herald_proposes_and_offence_grows_when_ignored() {
        let mut realm = realm3();
        let kestrel = realm.kestrel;
        realm
            .world
            .politics
            .make_mut()
            .worlds
            .entry(kestrel)
            .or_default()
            .situation = Some(Situation::Demand {
            since: GameMs(0),
            deadline: GameMs(1_000_000),
        });
        let proposed = proposal(&realm.world, &realm.settings, GameMs(0), LEA, Office::Herald).unwrap();
        assert_eq!((proposed.kind, proposed.world), (Proposed::Estates, kestrel));
        for _ in 0..2 {
            order(&mut realm, 0, Order::Defer { office: Office::Herald }).unwrap();
        }
        let third = order(&mut realm, 0, Order::Defer { office: Office::Herald }).unwrap();
        assert!(matches!(deeds(&third)[0], Deed::Deferred { offended: true, .. }));
        let followed = order(&mut realm, 0, Order::Follow { office: Office::Herald }).unwrap();
        assert!(deeds(&followed).contains(&Deed::Followed { office: Office::Herald }));
        assert_eq!(polity(&realm.world, kestrel).form, Form::Estates);
        assert_eq!(
            proposal(&realm.world, &realm.settings, GameMs(0), LEA, Office::Herald),
            None
        );
        order(
            &mut realm,
            0,
            Order::Silence {
                office: Office::Treasurer,
            },
        )
        .unwrap();
        assert_eq!(
            proposal(&realm.world, &realm.settings, GameMs(0), LEA, Office::Treasurer),
            None
        );
    }

    #[test]
    fn a_sector_has_a_governor_and_an_overload_costs() {
        let mut realm = realm3();
        let worlds = vec![realm.kestrel, realm.nox];
        let events = order(
            &mut realm,
            0,
            Order::CutSector {
                name: "Randmark".to_owned(),
                worlds: worlds.clone(),
            },
        )
        .unwrap();
        assert!(matches!(&deeds(&events)[0], Deed::SectorCut { worlds: 2, .. }));
        assert_eq!(output_share_of(&realm, realm.nox), 1000);
        let overloaded = |realm: &Realm3| {
            crate::politics::reasons(&realm.world, &realm.settings, GameMs(0), realm.nox)
                .iter()
                .any(|reason| reason.label == Cause::Overload.label())
        };
        assert!(!overloaded(&realm), "a sector within its load shows no overload");
        realm
            .world
            .politics
            .make_mut()
            .worlds
            .entry(realm.nox)
            .or_default()
            .form = Form::Tyranny;
        realm
            .world
            .politics
            .make_mut()
            .worlds
            .entry(realm.kestrel)
            .or_default()
            .form = Form::Tyranny;
        assert_eq!(output_share_of(&realm, realm.nox), 850);
        assert!(overloaded(&realm));
        let lower = mood(&realm.world, &realm.settings, GameMs(0), realm.nox);
        crate::politics::realm_mut(&mut realm.world, LEA).sectors[0].governor = None;
        assert_eq!(output_share_of(&realm, realm.nox), 500);
        assert!(mood(&realm.world, &realm.settings, GameMs(0), realm.nox) > lower);
        order(&mut realm, 0, Order::FreeHand { sector: 0, free: true }).unwrap();
        assert!(
            order(
                &mut realm,
                0,
                Order::SetFocus {
                    sector: 3,
                    focus: Focus::Trade
                }
            )
            .is_err()
        );
    }

    fn output_share_of(realm: &Realm3, place: Place) -> i64 {
        crate::politics::output_share(&realm.world, &realm.settings, GameMs(0), place)
    }

    #[test]
    fn an_advisor_below_the_line_leaves_and_an_ambitious_one_rebels() {
        let mut realm = realm3();
        let council = &mut crate::politics::realm_mut(&mut realm.world, LEA).council;
        let marshal = council.get_mut(&Office::Marshal).unwrap();
        marshal.traits = vec![Trait::Ambitious];
        marshal.loyalty = 10;
        let events = order(
            &mut realm,
            0,
            Order::Silence {
                office: Office::Spymaster,
            },
        )
        .unwrap();
        assert!(
            deeds(&events)
                .iter()
                .any(|deed| matches!(deed, Deed::Left { rebelled: true, .. }))
        );
        assert!(!super::realm(&realm.world, LEA).council.contains_key(&Office::Marshal));
        let appointed = order(
            &mut realm,
            0,
            Order::Appoint {
                office: Office::Marshal,
            },
        )
        .unwrap();
        assert!(matches!(&deeds(&appointed)[0], Deed::Appointed { .. }));
        assert!(
            order(
                &mut realm,
                0,
                Order::Appoint {
                    office: Office::Marshal
                }
            )
            .is_err()
        );
    }

    fn set_mood(realm: &mut Realm3, place: Place, target: i64) {
        let now = mood(&realm.world, &realm.settings, GameMs(0), place);
        let standard = realm.settings.value(Param::PoliticsBaseMood, GameMs(0));
        let entry = realm.world.politics.make_mut().worlds.entry(place).or_default();
        entry.base = Some(entry.base.unwrap_or(standard) + target - now);
        assert_eq!(mood(&realm.world, &realm.settings, GameMs(0), place), target);
    }

    fn memories_of(realm: &Realm3, place: Place, cause: Cause) -> Vec<i64> {
        polity(&realm.world, place)
            .memories
            .iter()
            .filter(|memory| memory.cause == cause)
            .map(|memory| memory.weight)
            .collect()
    }

    fn value(realm: &Realm3, param: Param) -> i64 {
        realm.settings.value(param, GameMs(0))
    }

    fn stock_up(realm: &mut Realm3, place: Place) {
        let planet = realm.world.universe.planets.get_mut(&place).unwrap();
        for good in Good::RAW {
            planet.stock.insert(*good, 500_000);
        }
    }

    #[test]
    fn two_realms_draw_different_councils_and_a_seat_is_restaffed_by_its_seed() {
        let mut realm = realm3();
        let (aurelia, _, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        realm
            .world
            .apply(&realm.settings, GameMs(0), &Command::Join { name: "Bo".to_owned() })
            .unwrap();
        let first = super::realm(&realm.world, LEA).council;
        let second = super::realm(&realm.world, PlayerId(2)).council;
        assert_ne!(first, second);
        for (index, office) in Office::ALL.iter().enumerate() {
            let stream = u64::try_from(index).unwrap();
            let expected = Advisor::drawn(*office, seed_of(LEA, stream, GameMs(0)), 60, GameMs(0));
            assert_eq!(first[office], expected);
        }
        assert_ne!(seed_of(LEA, 0, GameMs(0)), seed_of(PlayerId(2), 0, GameMs(0)));
        assert_ne!(seed_of(LEA, 0, GameMs(0)), seed_of(LEA, 0, GameMs(5)));
        assert_ne!(seed_of(LEA, 2, GameMs(0)), seed_of(LEA, 1, GameMs(0)));
        stock_up(&mut realm, aurelia);
        order(
            &mut realm,
            0,
            Order::Enact {
                statute: Law::Trade,
                option: 1,
            },
        )
        .unwrap();
        order(
            &mut realm,
            0,
            Order::CutSector {
                name: "Rand".to_owned(),
                worlds: vec![nox],
            },
        )
        .unwrap();
        crate::politics::realm_mut(&mut realm.world, LEA)
            .council
            .remove(&Office::Herald);
        let week = week(&realm);
        order(&mut realm, week, Order::Appoint { office: Office::Herald }).unwrap();
        let restaff = value(&realm, Param::PoliticsLoyaltyRestaff);
        let drawn = |stream| {
            Advisor::drawn(
                Office::Herald,
                seed_of(LEA, stream, GameMs(week)),
                restaff,
                GameMs(week),
            )
        };
        let appointed = super::realm(&realm.world, LEA).council[&Office::Herald].clone();
        assert_eq!(appointed, drawn(2));
        assert!(appointed != drawn(0) || appointed != drawn(1));
        assert!(order(&mut realm, week, Order::Appoint { office: Office::Herald }).is_err());
    }

    #[test]
    fn foreign_worlds_and_unchanged_forms_are_refused() {
        let mut realm = realm3();
        let (aurelia, _, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        stock_up(&mut realm, aurelia);
        let foreign = *realm
            .world
            .universe
            .planets
            .iter()
            .find(|(_, planet)| planet.owner.is_none())
            .unwrap()
            .0;
        assert_eq!(
            order(
                &mut realm,
                0,
                Order::Measure {
                    world: foreign,
                    measure: Measure::Feast
                }
            ),
            Err(Refusal::NotYours)
        );
        assert!(
            order(
                &mut realm,
                0,
                Order::ChangeForm {
                    world: nox,
                    form: Form::Governor
                }
            )
            .is_err()
        );
        order(
            &mut realm,
            0,
            Order::ChangeForm {
                world: nox,
                form: Form::People,
            },
        )
        .unwrap();
        assert_eq!(polity(&realm.world, nox).form, Form::People);
    }

    #[test]
    fn deferring_offends_exactly_at_the_limit_and_silence_is_kept_once() {
        let mut realm = realm3();
        let limit = value(&realm, Param::PoliticsIgnoredLimit);
        let before = super::realm(&realm.world, LEA).council[&Office::Herald].loyalty;
        for round in 1..=limit {
            let events = order(&mut realm, 0, Order::Defer { office: Office::Herald }).unwrap();
            let offended = matches!(deeds(&events)[0], Deed::Deferred { offended: true, .. });
            assert_eq!(offended, round == limit, "deferral {round}");
        }
        let after = super::realm(&realm.world, LEA).council[&Office::Herald].clone();
        assert!(after.loyalty < before, "{} !< {before}", after.loyalty);
        assert_eq!(after.ignored, 0);
        order(&mut realm, 0, Order::Silence { office: Office::Herald }).unwrap();
        order(&mut realm, 0, Order::Silence { office: Office::Herald }).unwrap();
        assert_eq!(super::realm(&realm.world, LEA).silenced, [Office::Herald]);
        let nox = realm.nox;
        demand(&mut realm, nox);
        assert_eq!(
            proposal(&realm.world, &realm.settings, GameMs(0), LEA, Office::Herald),
            None
        );
    }

    #[test]
    fn estates_block_their_rights_only_below_the_line() {
        let mut realm = realm3();
        let (_, _, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        let line = value(&realm, Param::PoliticsEstatesBlockMood);
        let harsher = 1 - Law::Taxes.start();
        let blocked_now =
            |realm: &Realm3| blocked(&realm.world, &realm.settings, GameMs(0), LEA, Law::Taxes, harsher).is_some();
        set_mood(&mut realm, nox, line - 1);
        assert!(!blocked_now(&realm), "a governor world does not block");
        realm.world.politics.make_mut().worlds.entry(nox).or_default().form = Form::Estates;
        set_mood(&mut realm, nox, line - 1);
        assert!(blocked_now(&realm));
        let repeal = Law::Taxes.start();
        assert!(
            blocked(&realm.world, &realm.settings, GameMs(0), LEA, Law::Taxes, repeal).is_none(),
            "a repeal is never blocked by the houses"
        );
        assert!(blocked(&realm.world, &realm.settings, GameMs(0), LEA, Law::Peoples, 1).is_none());
        set_mood(&mut realm, nox, line);
        assert!(!blocked_now(&realm));
        set_mood(&mut realm, nox, line + 1);
        assert!(!blocked_now(&realm));
    }

    fn enact_cost(realm: &mut Realm3, statute: Law, option: usize) -> i64 {
        let events = order(realm, 0, Order::Enact { statute, option }).unwrap();
        match deeds(&events)[0] {
            Deed::Enacted { cost, .. } => cost,
            _ => panic!("not enacted"),
        }
    }

    #[test]
    fn a_repeal_is_free_only_where_the_form_forgives_it() {
        for (form, repeal_free) in [(Form::People, true), (Form::Governor, false)] {
            let mut realm = realm3();
            let seat_world = realm.aurelia;
            realm
                .world
                .politics
                .make_mut()
                .worlds
                .entry(seat_world)
                .or_default()
                .form = form;
            enact_cost(&mut realm, Law::QuietSalvage, 1);
            enact_cost(&mut realm, Law::WakeOnAttack, 0);
            enact_cost(&mut realm, Law::BuildByFocus, 0);
            assert!(enact_cost(&mut realm, Law::PromethiumToShipyards, 0) > 0, "{form:?}");
            let repeal = enact_cost(&mut realm, Law::QuietSalvage, 0);
            assert_eq!(repeal == 0, repeal_free, "{form:?} repeal costs {repeal}");
        }
        let mut realm = realm3();
        realm
            .settings
            .change(Param::PoliticsFloodGovernorRepealWeight, 0, GameMs(0), false)
            .unwrap();
        for statute in [Law::QuietSalvage, Law::WakeOnAttack, Law::BuildByFocus] {
            enact_cost(&mut realm, statute, usize::from(statute.start() == 0));
        }
        assert!(
            enact_cost(&mut realm, Law::QuietSalvage, 0) > 0,
            "a repeal that does not count still costs"
        );
    }

    #[test]
    fn the_cost_of_a_law_hurts_estates_worlds_and_a_free_law_touches_no_advisor() {
        let mut realm = realm3();
        let (_, kestrel, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        realm.world.politics.make_mut().worlds.entry(nox).or_default().form = Form::Estates;
        assert_eq!(enact_cost(&mut realm, Law::QuietSalvage, 1), 0);
        assert_eq!(memories_of(&realm, nox, Cause::Law), Vec::<i64>::new());
        let council = super::realm(&realm.world, LEA).council;
        assert!(council.values().all(|advisor| advisor.since == GameMs(0)));
        let later = week(&realm);
        realm.world.politics.make_mut().worlds.entry(nox).or_default().form = Form::Governor;
        let events = order(
            &mut realm,
            later,
            Order::Enact {
                statute: Law::WakeOnAttack,
                option: 0,
            },
        )
        .unwrap();
        assert!(matches!(deeds(&events)[0], Deed::Enacted { cost: 0, .. }));
        let council = super::realm(&realm.world, LEA).council;
        assert!(
            council.values().all(|advisor| advisor.since == GameMs(0)),
            "no shift without cost"
        );
        realm.world.politics.make_mut().worlds.entry(nox).or_default().form = Form::Estates;
        let cost = enact_cost(&mut realm, Law::BuildByFocus, 0);
        assert!(cost > 0);
        assert_eq!(memories_of(&realm, nox, Cause::Law), [-cost]);
        assert_eq!(memories_of(&realm, kestrel, Cause::Law), Vec::<i64>::new());
    }

    #[test]
    fn the_seat_is_free_again_exactly_when_the_lock_ends() {
        let mut realm = realm3();
        crate::politics::realm_mut(&mut realm.world, LEA).seat_moved = Some(GameMs(0));
        let lock = value(&realm, Param::PoliticsSeatLockWeeks) * week(&realm);
        let locked = |moment| seat_locked_until(&realm.world, &realm.settings, GameMs(moment), LEA);
        assert_eq!(locked(lock - 1), Some(GameMs(lock)));
        assert_eq!(locked(lock), None);
    }

    #[test]
    fn a_tax_gift_makes_only_other_envious_worlds_envious() {
        let mut realm = realm3();
        let (aurelia, kestrel, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        stock_up(&mut realm, aurelia);
        for place in [nox, kestrel] {
            realm.world.politics.make_mut().worlds.entry(place).or_default().traits = vec![Trait::Envious];
        }
        order(
            &mut realm,
            0,
            Order::Measure {
                world: nox,
                measure: Measure::TaxGift,
            },
        )
        .unwrap();
        let envy = value(&realm, Param::PoliticsTaxgiftEnvy);
        let gift = value(&realm, Param::PoliticsTaxgiftMood);
        assert_eq!(memories_of(&realm, nox, Cause::TaxGift), [gift]);
        assert_eq!(memories_of(&realm, kestrel, Cause::TaxGift), [envy]);
        assert_eq!(memories_of(&realm, aurelia, Cause::TaxGift), Vec::<i64>::new());
    }

    fn demand(realm: &mut Realm3, place: Place) {
        realm
            .world
            .politics
            .make_mut()
            .worlds
            .entry(place)
            .or_default()
            .situation = Some(Situation::Demand {
            since: GameMs(0),
            deadline: GameMs(week(realm)),
        });
    }

    #[test]
    fn putting_down_is_heard_by_other_freedom_loving_worlds_only() {
        let mut realm = realm3();
        let (aurelia, kestrel, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        for place in [nox, kestrel] {
            realm.world.politics.make_mut().worlds.entry(place).or_default().traits = vec![Trait::FreedomLoving];
        }
        demand(&mut realm, nox);
        let events = order(
            &mut realm,
            0,
            Order::Answer {
                world: nox,
                answer: Answer::PutDown,
            },
        )
        .unwrap();
        assert!(matches!(deeds(&events)[0], Deed::Answered { settled: true, .. }));
        assert_eq!(
            memories_of(&realm, nox, Cause::PutDown),
            [value(&realm, Param::PoliticsPutdownMood)]
        );
        assert_eq!(memories_of(&realm, nox, Cause::Heard), Vec::<i64>::new());
        assert_eq!(
            memories_of(&realm, kestrel, Cause::Heard),
            [value(&realm, Param::PoliticsPutdownHeard)]
        );
        assert_eq!(memories_of(&realm, aurelia, Cause::Heard), Vec::<i64>::new());
    }

    #[test]
    fn estates_granted_set_the_estates() {
        let mut realm = realm3();
        let (_, _, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        demand(&mut realm, nox);
        order(
            &mut realm,
            0,
            Order::Answer {
                world: nox,
                answer: Answer::Estates,
            },
        )
        .unwrap();
        assert_eq!(polity(&realm.world, nox).form, Form::Estates);
    }

    fn rising(realm: &mut Realm3, place: Place, strength: i64) {
        realm
            .world
            .politics
            .make_mut()
            .worlds
            .entry(place)
            .or_default()
            .situation = Some(Situation::Uprising {
            since: GameMs(0),
            deadline: GameMs(week(realm)),
            strength,
        });
    }

    #[test]
    fn troops_add_a_garrison_and_a_failed_attempt_feeds_the_uprising() {
        let mut realm = realm3();
        let (_, _, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        let garrison = value(&realm, Param::PoliticsGarrisonStrength);
        let growth = value(&realm, Param::PoliticsUprisingGrowth);
        rising(&mut realm, nox, garrison * 3);
        let events = order(
            &mut realm,
            0,
            Order::Answer {
                world: nox,
                answer: Answer::Troops,
            },
        )
        .unwrap();
        assert!(matches!(deeds(&events)[0], Deed::Answered { settled: false, .. }));
        let entry = polity(&realm.world, nox);
        assert_eq!(entry.garrison, garrison);
        assert!(
            matches!(entry.situation, Some(Situation::Uprising { strength, .. }) if strength == garrison * 3 + growth)
        );
    }

    #[test]
    fn deliveries_move_what_is_wanted_and_need_stock() {
        let mut realm = realm3();
        let (aurelia, _, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        let amount = value(&realm, Param::PoliticsDelivery);
        let good = Good::RAW[0];
        for planet in realm.world.universe.planets.values_mut() {
            planet.stock.clear();
        }
        realm
            .world
            .universe
            .planets
            .get_mut(&nox)
            .unwrap()
            .wants
            .insert(good, 1);
        let answer = Order::Answer {
            world: nox,
            answer: Answer::Deliver,
        };
        assert!(order(&mut realm, 0, answer.clone()).is_err(), "nothing to deliver");
        realm
            .world
            .universe
            .planets
            .get_mut(&aurelia)
            .unwrap()
            .stock
            .insert(good, amount * 3);
        order(&mut realm, 0, answer).unwrap();
        let stock = |place| realm.world.universe.planets[&place].stock_of(good);
        assert_eq!(stock(aurelia), amount * 2);
        assert_eq!(stock(nox), amount);
    }

    #[test]
    fn a_sector_needs_worlds_a_limit_and_takes_worlds_from_older_sectors() {
        let mut realm = realm3();
        let (aurelia, kestrel, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        let cut = |name: &str, worlds: Vec<Place>| Order::CutSector {
            name: name.to_owned(),
            worlds,
        };
        assert!(order(&mut realm, 0, cut("Leer", Vec::new())).is_err());
        assert!(order(&mut realm, 0, cut(" ", vec![nox])).is_err());
        realm
            .settings
            .change(Param::PoliticsSectorMaxWorlds, 2, GameMs(0), false)
            .unwrap();
        assert!(order(&mut realm, 0, cut("Drei", vec![nox, kestrel, aurelia])).is_err());
        order(&mut realm, 0, cut("Zwei", vec![nox, kestrel])).unwrap();
        order(&mut realm, 0, cut("Eins", vec![nox])).unwrap();
        let sectors = super::realm(&realm.world, LEA).sectors;
        assert_eq!(sectors[0].worlds, [kestrel]);
        assert_eq!(sectors[1].worlds, [nox]);
    }

    #[test]
    fn a_loyal_minded_advisor_leaves_quietly() {
        let mut realm = realm3();
        let council = &mut crate::politics::realm_mut(&mut realm.world, LEA).council;
        let marshal = council.get_mut(&Office::Marshal).unwrap();
        marshal.traits = vec![Trait::Loyal];
        marshal.loyalty = 1;
        marshal.base = 1;
        let events = order(&mut realm, 0, Order::Silence { office: Office::Herald }).unwrap();
        assert!(
            deeds(&events)
                .iter()
                .any(|deed| matches!(deed, Deed::Left { rebelled: false, .. }))
        );
    }

    #[test]
    fn a_free_hand_needs_a_governor() {
        let mut realm = realm3();
        let (_, kestrel, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        order(
            &mut realm,
            0,
            Order::CutSector {
                name: "Rand".to_owned(),
                worlds: vec![nox],
            },
        )
        .unwrap();
        assert!(!free_hand(&realm.world, LEA, nox));
        order(&mut realm, 0, Order::FreeHand { sector: 0, free: true }).unwrap();
        assert!(free_hand(&realm.world, LEA, nox));
        assert!(!free_hand(&realm.world, LEA, kestrel));
        crate::politics::realm_mut(&mut realm.world, LEA).sectors[0].governor = None;
        assert!(!free_hand(&realm.world, LEA, nox));
    }

    fn cut_rand(realm: &mut Realm3, worlds: Vec<Place>) {
        order(
            realm,
            0,
            Order::CutSector {
                name: "Rand".to_owned(),
                worlds,
            },
        )
        .unwrap();
    }

    #[test]
    fn a_free_hand_settles_the_open_demands_of_its_sector_only() {
        let mut realm = realm3();
        let (aurelia, kestrel, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        cut_rand(&mut realm, vec![nox]);
        demand(&mut realm, nox);
        demand(&mut realm, kestrel);
        demand(&mut realm, aurelia);
        let weight = value(&realm, Param::PoliticsGovernorSettleMood);
        order(&mut realm, 0, Order::FreeHand { sector: 0, free: false }).unwrap();
        assert!(matches!(
            polity(&realm.world, nox).situation,
            Some(Situation::Demand { .. })
        ));
        order(&mut realm, 0, Order::FreeHand { sector: 0, free: true }).unwrap();
        assert!(polity(&realm.world, nox).situation.is_none());
        assert!(polity(&realm.world, nox).calm_until.is_some());
        assert_eq!(memories_of(&realm, nox, Cause::Granted), [weight]);
        assert!(matches!(
            polity(&realm.world, kestrel).situation,
            Some(Situation::Demand { .. })
        ));
        assert!(matches!(
            polity(&realm.world, aurelia).situation,
            Some(Situation::Demand { .. })
        ));
        assert_eq!(memories_of(&realm, kestrel, Cause::Granted), Vec::<i64>::new());
    }

    #[test]
    fn a_free_hand_settles_nothing_in_another_sector() {
        let mut realm = realm3();
        let (kestrel, nox) = (realm.kestrel, realm.nox);
        cut_rand(&mut realm, vec![nox]);
        order(
            &mut realm,
            0,
            Order::CutSector {
                name: "Mark".to_owned(),
                worlds: vec![kestrel],
            },
        )
        .unwrap();
        order(&mut realm, 0, Order::FreeHand { sector: 1, free: true }).unwrap();
        demand(&mut realm, kestrel);
        order(&mut realm, 0, Order::FreeHand { sector: 0, free: true }).unwrap();
        assert!(matches!(
            polity(&realm.world, kestrel).situation,
            Some(Situation::Demand { .. })
        ));
        assert_eq!(memories_of(&realm, kestrel, Cause::Granted), Vec::<i64>::new());
    }

    #[test]
    fn a_free_hand_leaves_an_uprising_to_the_ruler() {
        let mut realm = realm3();
        let nox = realm.nox;
        cut_rand(&mut realm, vec![nox]);
        let uprising = Situation::Uprising {
            since: GameMs(0),
            deadline: GameMs(week(&realm)),
            strength: 5,
        };
        realm.world.politics.make_mut().worlds.entry(nox).or_default().situation = Some(uprising);
        order(&mut realm, 0, Order::FreeHand { sector: 0, free: true }).unwrap();
        assert_eq!(polity(&realm.world, nox).situation, Some(uprising));
    }

    #[test]
    fn a_demand_that_passes_its_deadline_in_a_free_hand_sector_is_settled_not_risen() {
        let line = {
            let realm = realm3();
            value(&realm, Param::PoliticsUprisingMood)
        };
        for free in [true, false] {
            let mut realm = realm3();
            let nox = realm.nox;
            cut_rand(&mut realm, vec![nox]);
            order(&mut realm, 0, Order::FreeHand { sector: 0, free }).unwrap();
            set_mood(&mut realm, nox, line - 3);
            demand(&mut realm, nox);
            let weight = value(&realm, Param::PoliticsGovernorSettleMood);
            pass_deadline(&mut realm.world, &realm.settings, GameMs(0), nox);
            let situation = polity(&realm.world, nox).situation;
            if free {
                assert!(situation.is_none());
                assert_eq!(memories_of(&realm, nox, Cause::Granted), [weight]);
                assert_eq!(memories_of(&realm, nox, Cause::Refused), Vec::<i64>::new());
            } else {
                assert!(matches!(situation, Some(Situation::Uprising { .. })));
            }
        }
    }

    #[test]
    fn a_demand_rises_only_below_the_line_and_after_the_calm() {
        let mut realm = realm3();
        let (_, _, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        let line = value(&realm, Param::PoliticsDemandMood);
        set_mood(&mut realm, nox, line);
        order(
            &mut realm,
            0,
            Order::Silence {
                office: Office::Spymaster,
            },
        )
        .unwrap();
        assert!(polity(&realm.world, nox).situation.is_none());
        set_mood(&mut realm, nox, line - 1);
        realm
            .world
            .politics
            .make_mut()
            .worlds
            .entry(nox)
            .or_default()
            .calm_until = Some(GameMs(0));
        order(
            &mut realm,
            0,
            Order::Silence {
                office: Office::Spymaster,
            },
        )
        .unwrap();
        assert!(matches!(
            polity(&realm.world, nox).situation,
            Some(Situation::Demand { .. })
        ));
    }

    #[test]
    fn a_demand_at_the_uprising_line_is_refused_below_it_rises_with_strength() {
        let mut realm = realm3();
        let (_, _, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        let line = value(&realm, Param::PoliticsUprisingMood);
        set_mood(&mut realm, nox, line);
        demand(&mut realm, nox);
        pass_deadline(&mut realm.world, &realm.settings, GameMs(0), nox);
        assert!(polity(&realm.world, nox).situation.is_none());
        let mut realm = realm3();
        let (_, _, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        set_mood(&mut realm, nox, line - 3);
        demand(&mut realm, nox);
        pass_deadline(&mut realm.world, &realm.settings, GameMs(0), nox);
        let expected = value(&realm, Param::PoliticsUprisingBase) + 3 * value(&realm, Param::PoliticsUprisingPerPoint);
        assert!(matches!(
            polity(&realm.world, nox).situation,
            Some(Situation::Uprising { strength, .. }) if strength == expected
        ));
    }

    #[test]
    fn the_neighbour_goes_round_the_realm() {
        let realm = realm3();
        let places = worlds_of(&realm.world, LEA);
        assert_eq!(places.len(), 3);
        assert_eq!(neighbour(&realm.world, LEA, places[0]), Some(places[1]));
        assert_eq!(neighbour(&realm.world, LEA, places[1]), Some(places[2]));
        assert_eq!(neighbour(&realm.world, LEA, places[2]), Some(places[0]));
    }

    #[test]
    fn the_treasurer_proposes_a_vault_when_full_and_a_feast_when_low() {
        let mut realm = realm3();
        let (_, kestrel, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        for planet in realm.world.universe.planets.values_mut() {
            planet.stock.clear();
        }
        let ask = |realm: &Realm3| proposal(&realm.world, &realm.settings, GameMs(0), LEA, Office::Treasurer);
        assert_eq!(ask(&realm), None, "the test needs worlds without short energy");
        let line = value(&realm, Param::PoliticsDemandMood);
        set_mood(&mut realm, nox, line);
        assert_eq!(ask(&realm), None);
        set_mood(&mut realm, nox, line - 1);
        assert!(ask(&realm).is_some_and(|found| found.kind == Proposed::Feast && found.world == nox));
        demand(&mut realm, nox);
        assert_eq!(ask(&realm), None);
        let rates = crate::universe::Rates::valid_at(&realm.settings, GameMs(0));
        let planet = realm.world.universe.planets.get_mut(&kestrel).unwrap();
        let good = Good::RAW[0];
        let full = planet.store(good, &rates);
        planet.stock.insert(good, full);
        assert!(ask(&realm).is_some_and(|found| found.kind == Proposed::Vault && found.world == kestrel));
    }

    #[test]
    fn polity_ref_reads_only_stored_worlds() {
        let mut realm = realm3();
        let (_, _, nox) = (realm.aurelia, realm.kestrel, realm.nox);
        let unknown = *realm
            .world
            .universe
            .planets
            .iter()
            .find(|(_, planet)| planet.owner.is_none())
            .unwrap()
            .0;
        assert_eq!(polity_ref(&realm.world, unknown), None);
        realm.world.politics.make_mut().worlds.entry(nox).or_default().garrison = 7;
        assert_eq!(polity_ref(&realm.world, nox).map(|entry| entry.garrison), Some(7));
    }

    #[test]
    fn the_council_belongs_to_the_court() {
        assert_eq!(Order::Follow { office: Office::Herald }.system(), crate::System::Court);
        assert_eq!(Order::Appoint { office: Office::Herald }.system(), crate::System::Court);
        let law = Order::Enact {
            statute: Law::Taxes,
            option: 0,
        };
        assert_eq!(law.system(), crate::System::MoodPolitics);
        assert_eq!(
            Command::Politics {
                player: LEA,
                order: law
            }
            .system(),
            Some(crate::System::MoodPolitics)
        );
    }
}
