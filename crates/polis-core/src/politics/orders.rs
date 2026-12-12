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

fn seed_of(player: PlayerId, salt: u64, moment: GameMs) -> u64 {
    u64::from(player.0)
        .rotate_left(u32::try_from(salt).unwrap_or(0))
        .wrapping_add(u64::try_from(moment.0).unwrap_or(0))
        .wrapping_add(salt)
}

/// Sets up the politics of a new realm: its capital's people and a full
/// council.
pub fn found(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId) {
    let loyalty = settings.value(Param::PoliticsLoyaltyStart, moment);
    if let Some(capital) = world.players.get(&player).and_then(|seat| seat.capital) {
        world.politics.worlds.entry(capital).or_default().people = settings.value(Param::PoliticsStartPeople, moment);
    }
    let realm = world.politics.realms.entry(player).or_default();
    for (index, office) in Office::ALL.iter().enumerate() {
        let salt = u64::try_from(index).unwrap_or(0);
        realm.council.insert(
            *office,
            Advisor::drawn(*office, seed_of(player, salt, moment), loyalty, moment),
        );
    }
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
    let mut events = Vec::new();
    let deeds = match order {
        Order::Enact { statute, option } => vec![enact(world, settings, moment, player, *statute, *option)?],
        Order::MoveSeat { target } => vec![move_seat(world, settings, moment, player, *target)?],
        Order::ChangeForm { world: place, form } => {
            owned_by(world, player, *place)?;
            let entry = world.politics.worlds.entry(*place).or_default();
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
            let entry = world.politics.realms.entry(player).or_default();
            if !entry.silenced.contains(office) {
                entry.silenced.push(*office);
            }
            vec![Deed::Silenced { office: *office }]
        }
        Order::Appoint { office } => {
            let loyalty = settings.value(Param::PoliticsLoyaltyRestaff, moment);
            let entry = world.politics.realms.entry(player).or_default();
            if entry.council.contains_key(office) {
                return Err(refuse(format!("Der Sitz {} ist besetzt", office.label())));
            }
            let salt = u64::try_from(entry.enacted.len() + entry.sectors.len()).unwrap_or(0);
            let advisor = Advisor::drawn(*office, seed_of(player, salt, moment), loyalty, moment);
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
        Order::FreeHand { sector, free } => {
            sector_of(world, player, *sector)?.free_hand = *free;
            vec![Deed::FreeHandSet {
                sector: *sector,
                free: *free,
            }]
        }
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
        .realms
        .get_mut(&player)
        .and_then(|entry| entry.council.get_mut(&office))
}

fn sector_of(world: &mut World, player: PlayerId, index: usize) -> Result<&mut Sector, Refusal> {
    world
        .politics
        .realms
        .get_mut(&player)
        .and_then(|entry| entry.sectors.get_mut(index))
        .ok_or_else(|| refuse("Diesen Sektor gibt es nicht"))
}

/// Why `law` cannot be set now, if it cannot.
#[must_use]
pub fn blocked(world: &World, settings: &Settings, moment: GameMs, player: PlayerId, statute: Law) -> Option<String> {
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
    if statute.touches_estates() {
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

/// The number of laws that count now and what the next one costs.
#[must_use]
pub fn flood(world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> (Temper, i64, i64) {
    let temper = Temper::under(seat_form(world, player), settings, moment);
    let stored = realm(world, player);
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
    if let Some(reason) = blocked(world, settings, moment, player, statute) {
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
        if cost > 0 && polity(world, *place).form == Form::Estates {
            remember(world, settings, *place, Cause::Law, -cost, moment);
        }
    }
    let entry = world.politics.realms.entry(player).or_default();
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
    let entry = world.politics.realms.entry(player).or_default();
    entry.seat = Some(target);
    entry.seat_moved = Some(moment);
    Ok(Deed::SeatMoved { from, target })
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
        Measure::Feast => remember(
            world,
            settings,
            place,
            Cause::Feast,
            value(Param::PoliticsFeastMood),
            moment,
        ),
        Measure::TaxGift => {
            remember(
                world,
                settings,
                place,
                Cause::TaxGift,
                value(Param::PoliticsTaxgiftMood),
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
            world.politics.worlds.entry(place).or_default().garrison += value(Param::PoliticsGarrisonStrength);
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
            world.politics.worlds.entry(place).or_default().form = form;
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
        world.politics.worlds.entry(place).or_default().garrison += value(Param::PoliticsGarrisonStrength);
    }
    if polity(world, place).garrison >= strength {
        put_down(world, settings, moment, player, place);
        return true;
    }
    if let Some(Situation::Uprising { strength, .. }) = &mut world.politics.worlds.entry(place).or_default().situation {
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
    let entry = world.politics.realms.entry(player).or_default();
    for sector in &mut entry.sectors {
        sector.worlds.retain(|place| !places.contains(place));
    }
    let salt = u64::try_from(entry.sectors.len()).unwrap_or(0);
    let governor = Advisor::governor(seed_of(player, salt, moment), loyalty, moment);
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
        if let Some(entry) = world.politics.realms.get_mut(&player) {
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
    let entry = world.politics.worlds.entry(place).or_default();
    entry.situation = None;
    entry.calm_until = Some(GameMs(moment.0.saturating_add(weeks(
        settings,
        moment,
        Param::PoliticsDemandWeeks,
    ))));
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
                let weight = settings.value(Param::PoliticsGovernorSettleMood, moment);
                remember(world, settings, place, Cause::Granted, weight, moment);
                calm(world, settings, moment, place);
                continue;
            }
            world.politics.worlds.entry(place).or_default().situation = Some(Situation::Demand {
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
        world.politics.worlds.entry(place).or_default().situation = None;
        return;
    };
    let current = polity(world, place).situation;
    let uprising_weeks = weeks(settings, moment, Param::PoliticsUprisingWeeks);
    match current {
        Some(Situation::Demand { .. }) => {
            let level = mood(world, settings, moment, place);
            let line = value(Param::PoliticsUprisingMood);
            if level < line {
                world.politics.worlds.entry(place).or_default().situation = Some(Situation::Uprising {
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
            world.politics.worlds.entry(place).or_default().situation = Some(Situation::Uprising {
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
        let treasurer = realm
            .world
            .politics
            .realms
            .get_mut(&LEA)
            .unwrap()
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
        realm.world.politics.worlds.entry(realm.aurelia).or_default().form = Form::Tyranny;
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
        realm.world.politics.worlds.entry(realm.aurelia).or_default().occupier = Some(PlayerId(9));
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
        realm.world.politics.worlds.insert(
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
        realm.world.politics.worlds.entry(kestrel).or_default().situation = Some(Situation::Demand {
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
        realm.world.politics.worlds.entry(kestrel).or_default().situation = Some(Situation::Demand {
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
        realm.world.politics.worlds.entry(realm.nox).or_default().form = Form::Tyranny;
        realm.world.politics.worlds.entry(realm.kestrel).or_default().form = Form::Tyranny;
        assert_eq!(output_share_of(&realm, realm.nox), 850);
        let lower = mood(&realm.world, &realm.settings, GameMs(0), realm.nox);
        realm.world.politics.realms.get_mut(&LEA).unwrap().sectors[0].governor = None;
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
        let council = &mut realm.world.politics.realms.get_mut(&LEA).unwrap().council;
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
}
