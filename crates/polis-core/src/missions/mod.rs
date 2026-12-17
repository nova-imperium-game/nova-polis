//! Missions (ideas sections 4 and 55): chains of steps from the catalog, a
//! deadline per step after which the speaker takes the safe choice, waits
//! in game time, consequences that stay, items for the inventory, and the
//! offer of a mission to the guild (section 69).

pub mod catalog;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use polis_config::{GameMs, Param, Settings};

use crate::gates::guild::MAIN;
use crate::politics::hunger;
use crate::universe::Good;
use crate::world::{EventKind, PlayerId, Refusal, World};
pub use catalog::{Choice, Condition, Effect, ITEMS, Item, MISSIONS, Mission, Next, Step, item, mission};

/// What a player did in a mission.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Order {
    /// Takes the choice with this index of the current step.
    Choose {
        /// Who.
        player: PlayerId,
        /// The mission code.
        mission: String,
        /// The index of the choice.
        choice: usize,
    },
    /// Offers the mission to the own guild, or takes it back.
    Share {
        /// Who.
        player: PlayerId,
        /// The mission code.
        mission: String,
    },
}

/// What happened in a mission.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Happened {
    /// A choice was taken.
    Chose {
        /// Who.
        player: PlayerId,
        /// The mission code.
        mission: String,
        /// The label of the choice.
        choice: String,
    },
    /// The mission ended.
    Ended {
        /// Who.
        player: PlayerId,
        /// The mission code.
        mission: String,
        /// The outcome.
        outcome: String,
    },
    /// The mission was offered to the guild (or taken back).
    Shared {
        /// Who.
        player: PlayerId,
        /// The mission code.
        mission: String,
        /// Whether it is shared now.
        shared: bool,
    },
}

/// The missions of one player.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Journal {
    /// The open missions by code.
    pub open: BTreeMap<String, Open>,
    /// The finished missions by code.
    pub done: BTreeMap<String, Done>,
    /// What earlier choices left for later steps.
    pub flags: BTreeSet<String>,
    /// The consequences that stay, the newest first.
    pub marks: Vec<Mark>,
    /// The items of the inventory, by code.
    pub items: Vec<String>,
}

/// An open mission.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Open {
    /// The current step.
    pub step: String,
    /// When the step began; its deadline counts from here.
    pub since: GameMs,
    /// The labels chosen so far.
    pub history: Vec<String>,
    /// A wait before the step, if any.
    pub waiting: Option<Waiting>,
    /// Whether the guild carries it too.
    pub shared: bool,
}

/// A mission that waits for time.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Waiting {
    /// When it goes on.
    pub until: GameMs,
    /// The step it goes on with.
    pub step: String,
    /// What happens meanwhile.
    pub text: String,
}

/// A finished mission.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Done {
    /// How it ended.
    pub outcome: String,
    /// The labels chosen.
    pub history: Vec<String>,
    /// When.
    pub ended: GameMs,
}

/// A consequence that stays.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Mark {
    /// What.
    pub title: String,
    /// What it means.
    pub text: String,
    /// The mission it came from.
    pub source: String,
    /// Whether it is bad.
    pub harmful: bool,
}

impl Open {
    /// The deadline of the current step, if it is not waiting.
    #[must_use]
    pub fn deadline(&self, settings: &Settings) -> Option<GameMs> {
        self.waiting.is_none().then(|| {
            GameMs(
                self.since
                    .0
                    .saturating_add(settings.value(Param::MissionsDecideMs, self.since)),
            )
        })
    }

    /// The next moment something happens to this mission by itself.
    #[must_use]
    pub fn next_moment(&self, settings: &Settings) -> Option<GameMs> {
        self.waiting
            .as_ref()
            .map(|waiting| waiting.until)
            .or_else(|| self.deadline(settings))
    }
}

/// Whether the flag a choice needs, if it needs one, is among `flags`; the
/// other conditions are read from the world by [`closed`].
#[must_use]
pub fn allowed(choice: &Choice, flags: &BTreeSet<String>) -> bool {
    match choice.needs {
        Some(Condition::Flag(flag, _)) => flags.contains(flag),
        _ => true,
    }
}

/// Why `choice` is closed to `player` now, `None` when its condition holds.
#[must_use]
pub fn closed(world: &World, settings: &Settings, moment: GameMs, player: PlayerId, choice: &Choice) -> Option<String> {
    match choice.needs? {
        Condition::Flag(flag, reason) => {
            let held = world
                .journals
                .get(&player)
                .is_some_and(|journal| journal.flags.contains(flag));
            (!held).then(|| reason.to_owned())
        }
        Condition::GuildStanding(param) => {
            let need = settings.value(param, moment);
            let standing = world.gates.standing(settings, moment, MAIN, player);
            (standing < need).then(|| format!("Erst ab Ansehen {need} bei der Raumfahrergilde. Jetzt: {standing}."))
        }
        Condition::Hunger(reason) => hunger::hungry(world, settings, moment, player)
            .is_empty()
            .then(|| reason.to_owned()),
    }
}

/// The Adamant a choice costs.
#[must_use]
pub fn cost(choice: &Choice, settings: &Settings, moment: GameMs) -> i64 {
    choice
        .effects
        .iter()
        .map(|effect| match effect {
            Effect::Pay(param) => settings.value(*param, moment),
            _ => 0,
        })
        .sum()
}

/// The Adamant in the capital of `player`.
#[must_use]
pub fn capital_adamant(world: &World, player: PlayerId) -> i64 {
    world
        .players
        .get(&player)
        .and_then(|seat| seat.capital)
        .and_then(|capital| world.universe.planets.get(&capital))
        .map_or(0, |planet| planet.stock_of(Good::Adamant))
}

/// Takes Adamant from the capital of `player` (as much as there is).
pub fn take_adamant(world: &mut World, player: PlayerId, amount: i64) -> i64 {
    let Some(capital) = world.players.get(&player).and_then(|seat| seat.capital) else {
        return 0;
    };
    let Some(planet) = world.universe.planets.get_mut(&capital) else {
        return 0;
    };
    let taken = planet.stock_of(Good::Adamant).min(amount).max(0);
    planet
        .stock
        .insert(Good::Adamant, planet.stock_of(Good::Adamant) - taken);
    taken
}

/// Whether the player can take `choice` now.
#[must_use]
pub fn possible(world: &World, settings: &Settings, moment: GameMs, player: PlayerId, choice: &Choice) -> bool {
    world.journals.contains_key(&player)
        && closed(world, settings, moment, player, choice).is_none()
        && capital_adamant(world, player) >= cost(choice, settings, moment)
}

/// The next moment at which a mission of any player moves by itself.
#[must_use]
pub fn next_due(world: &World, settings: &Settings) -> Option<GameMs> {
    let offers = world.players.iter().flat_map(|(seat, player)| {
        let journal = world.journals.get(seat);
        MISSIONS.iter().filter_map(move |mission| {
            let known = journal.is_some_and(|journal| {
                journal.open.contains_key(mission.code) || journal.done.contains_key(mission.code)
            });
            if known {
                return None;
            }
            mission
                .offer_after
                .map(|param| GameMs(player.joined.0.saturating_add(settings.value(param, player.joined))))
        })
    });
    let open = world
        .journals
        .values()
        .flat_map(|journal| journal.open.values().filter_map(|open| open.next_moment(settings)));
    offers.chain(open).min()
}

/// The journal of `player`, created when missing and unshared before a
/// change: a journal is shared between copies of the world until one of them
/// changes it, so copying the world stays cheap (load run).
fn journal_mut(world: &mut World, player: PlayerId) -> &mut Journal {
    Arc::make_mut(world.journals.entry(player).or_default())
}

/// Whether `player` has no mission open and none falls due to be offered by
/// `until`: then nothing of the missions needs the world advanced to show.
#[must_use]
pub fn nothing_open(world: &World, settings: &Settings, player: PlayerId, until: GameMs) -> bool {
    let Some(seat) = world.players.get(&player) else {
        return true;
    };
    let journal = world.journals.get(&player);
    if journal.is_some_and(|journal| !journal.open.is_empty()) {
        return false;
    }
    !MISSIONS.iter().any(|mission| {
        let known = journal.is_some_and(|journal| journal.done.contains_key(mission.code));
        !known
            && mission
                .offer_after
                .is_some_and(|param| seat.joined.0.saturating_add(settings.value(param, seat.joined)) <= until.0)
    })
}

/// Lets everything due at `moment` happen: offers, ends of waits, and the
/// safe choice of every step whose deadline passed.
pub fn settle(world: &mut World, settings: &Settings, moment: GameMs) {
    let seats: Vec<(PlayerId, GameMs)> = world
        .players
        .iter()
        .map(|(seat, player)| (*seat, player.joined))
        .collect();
    for (seat, joined) in seats {
        for mission in MISSIONS {
            let Some(param) = mission.offer_after else {
                continue;
            };
            let offered = GameMs(joined.0.saturating_add(settings.value(param, joined)));
            if offered <= moment {
                offer(world, seat, mission, offered);
            }
        }
        let codes: Vec<String> = world
            .journals
            .get(&seat)
            .map_or_else(Vec::new, |journal| journal.open.keys().cloned().collect());
        for code in codes {
            let Some(open) = world
                .journals
                .get(&seat)
                .and_then(|journal| journal.open.get(&code))
                .cloned()
            else {
                continue;
            };
            if let Some(waiting) = open.waiting.clone().filter(|waiting| waiting.until <= moment) {
                if let Some(entry) = world
                    .journals
                    .get_mut(&seat)
                    .map(Arc::make_mut)
                    .and_then(|journal| journal.open.get_mut(&code))
                {
                    entry.step = waiting.step;
                    entry.since = waiting.until;
                    entry.waiting = None;
                }
                continue;
            }
            if open.deadline(settings).is_some_and(|deadline| deadline <= moment) {
                let deadline = open.deadline(settings).unwrap_or(moment);
                auto_choose(world, settings, deadline, seat, &code);
            }
        }
    }
}

fn offer(world: &mut World, player: PlayerId, mission: &Mission, moment: GameMs) {
    let journal = journal_mut(world, player);
    if journal.open.contains_key(mission.code) || journal.done.contains_key(mission.code) {
        return;
    }
    journal.open.insert(
        mission.code.to_owned(),
        Open {
            step: mission.start.to_owned(),
            since: moment,
            history: Vec::new(),
            waiting: None,
            shared: false,
        },
    );
}

fn auto_choose(world: &mut World, settings: &Settings, moment: GameMs, player: PlayerId, code: &str) {
    // every step has a safe choice that needs nothing and costs nothing
    // (catalog test `every_step_has_a_free_safe_choice`)
    let safe = current_step(world, player, code).and_then(|step| step.choices.iter().position(|choice| choice.safe));
    if let Some(index) = safe {
        take(world, settings, moment, player, code, index);
    }
}

/// The step a mission of `player` stands at.
#[must_use]
pub fn current_step(world: &World, player: PlayerId, code: &str) -> Option<&'static Step> {
    let open = world.journals.get(&player)?.open.get(code)?;
    mission(code)?.step(&open.step)
}

fn close(world: &mut World, moment: GameMs, player: PlayerId, code: &str, outcome: &str) {
    let Some(journal) = world.journals.get_mut(&player).map(Arc::make_mut) else {
        return;
    };
    if let Some(open) = journal.open.remove(code) {
        journal.done.insert(
            code.to_owned(),
            Done {
                outcome: outcome.to_owned(),
                history: open.history,
                ended: moment,
            },
        );
    }
}

/// Takes the choice `index` of the current step; returns what happened.
fn take(
    world: &mut World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    code: &str,
    index: usize,
) -> Vec<Happened> {
    let Some(choice) = current_step(world, player, code).and_then(|step| step.choices.get(index)) else {
        return Vec::new();
    };
    let title = mission(code).map_or("", |found| found.title);
    for effect in choice.effects {
        match effect {
            Effect::Pay(param) => {
                take_adamant(world, player, settings.value(*param, moment));
            }
            Effect::Flag(flag) => {
                journal_mut(world, player).flags.insert((*flag).to_owned());
            }
            Effect::Item(item) => journal_mut(world, player).items.push((*item).to_owned()),
            Effect::Standing(param) => {
                crate::guilds::raise_standing(world, settings, moment, player, settings.value(*param, moment));
            }
            Effect::GuildStanding(param) => {
                let gain = settings.value(*param, moment);
                world.gates.shift_standing(settings, moment, MAIN, player, gain);
            }
            Effect::Feed { mood, weeks } => {
                hunger::feed(
                    world,
                    settings,
                    moment,
                    player,
                    settings.value(*mood, moment),
                    settings.value(*weeks, moment),
                );
            }
            Effect::Wake(other) => {
                if let Some(woken) = mission(other) {
                    offer(world, player, woken, moment);
                }
            }
            Effect::Mark(head, text, harmful) => journal_mut(world, player).marks.insert(
                0,
                Mark {
                    title: (*head).to_owned(),
                    text: (*text).to_owned(),
                    source: title.to_owned(),
                    harmful: *harmful,
                },
            ),
        }
    }
    let mut happened = vec![Happened::Chose {
        player,
        mission: code.to_owned(),
        choice: choice.label.to_owned(),
    }];
    if let Some(open) = world
        .journals
        .get_mut(&player)
        .map(Arc::make_mut)
        .and_then(|journal| journal.open.get_mut(code))
    {
        open.history.push(choice.label.to_owned());
        match choice.next {
            Next::Step(next) => {
                next.clone_into(&mut open.step);
                open.since = moment;
            }
            Next::Wait(next, span, text) => {
                open.waiting = Some(Waiting {
                    until: GameMs(moment.0.saturating_add(settings.value(span, moment))),
                    step: next.to_owned(),
                    text: text.to_owned(),
                });
            }
            Next::End(outcome) => {
                close(world, moment, player, code, outcome);
                happened.push(Happened::Ended {
                    player,
                    mission: code.to_owned(),
                    outcome: outcome.to_owned(),
                });
            }
        }
    }
    happened
}

/// Carries out an order of a player.
///
/// # Errors
///
/// Refuses an order on a mission that is not open, a step that waits, a
/// closed choice, a price the capital cannot pay, and sharing a mission that
/// cannot be shared or without a guild.
pub fn apply(world: &mut World, settings: &Settings, moment: GameMs, order: &Order) -> Result<Vec<EventKind>, Refusal> {
    match order {
        Order::Choose {
            player,
            mission: code,
            choice,
        } => {
            let open = world
                .journals
                .get(player)
                .and_then(|journal| journal.open.get(code))
                .ok_or(Refusal::NotAllowed("Diese Mission ist nicht offen"))?;
            if open.waiting.is_some() {
                return Err(Refusal::NotAllowed("Die Mission wartet noch"));
            }
            let picked = current_step(world, *player, code)
                .and_then(|step| step.choices.get(*choice))
                .ok_or(Refusal::NotAllowed("Diese Wahl gibt es nicht"))?;
            if let Some(reason) = closed(world, settings, moment, *player, picked) {
                return Err(match picked.needs {
                    Some(Condition::Flag(_, why)) => Refusal::NotAllowed(why),
                    _ => Refusal::Closed(reason),
                });
            }
            if capital_adamant(world, *player) < cost(picked, settings, moment) {
                return Err(Refusal::NotAllowed("Zu wenig Adamant auf der Hauptwelt"));
            }
            Ok(take(world, settings, moment, *player, code, *choice)
                .into_iter()
                .map(EventKind::Mission)
                .collect())
        }
        Order::Share { player, mission: code } => {
            let shareable = mission(code).is_some_and(|found| found.shareable);
            if !shareable {
                return Err(Refusal::NotAllowed("Diese Mission bleibt bei dir"));
            }
            if crate::guilds::guild_of(world, *player).is_none() {
                return Err(Refusal::NotAllowed("Du bist in keiner Gilde"));
            }
            let open = world
                .journals
                .get_mut(player)
                .map(Arc::make_mut)
                .and_then(|journal| journal.open.get_mut(code))
                .ok_or(Refusal::NotAllowed("Diese Mission ist nicht offen"))?;
            open.shared = !open.shared;
            Ok(vec![EventKind::Mission(Happened::Shared {
                player: *player,
                mission: code.clone(),
                shared: open.shared,
            })])
        }
    }
}

#[cfg(test)]
mod tests {
    use polis_config::{GameMs, Param, Settings};

    use super::*;
    use crate::guilds::{Doctrine, Order as GuildOrder};
    use crate::world::Command;

    const HOUR: i64 = 3_600_000;
    const DAY: i64 = 24 * HOUR;

    /// A realm whose first mission is offered on joining.
    fn realm() -> (World, Settings) {
        let mut world = World::default();
        let mut settings = Settings::defaults();
        settings.change(Param::MissionsEisOfferMs, 0, GameMs(0), false).unwrap();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        (world, settings)
    }

    fn give_adamant(world: &mut World, amount: i64) {
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        world
            .universe
            .planets
            .get_mut(&capital)
            .unwrap()
            .stock
            .insert(Good::Adamant, amount);
    }

    fn choose(
        world: &mut World,
        settings: &Settings,
        moment: i64,
        code: &str,
        choice: usize,
    ) -> Result<Vec<crate::Event>, Refusal> {
        world.apply(
            settings,
            GameMs(moment),
            &Command::Mission(Order::Choose {
                player: PlayerId(1),
                mission: code.to_owned(),
                choice,
            }),
        )
    }

    fn open<'world>(world: &'world World, code: &str) -> &'world Open {
        &world.journals[&PlayerId(1)].open[code]
    }

    #[test]
    fn a_mission_is_offered_after_its_time_since_joining() {
        let (mut world, settings) = realm();
        world.advance(&settings, GameMs(0));
        assert_eq!(open(&world, "eis").step, "a");
        assert_eq!(open(&world, "eis").since, GameMs(0));
        assert!(!world.journals[&PlayerId(1)].open.contains_key("lotse"));
        assert!(!world.journals[&PlayerId(1)].open.contains_key("stimme"), "only woken");
        let lotse = settings.value(Param::MissionsLotseOfferMs, GameMs(0));
        world.advance(&settings, GameMs(lotse - 1));
        assert!(!world.journals[&PlayerId(1)].open.contains_key("lotse"));
        world.advance(&settings, GameMs(lotse));
        assert_eq!(open(&world, "lotse").since, GameMs(lotse));
    }

    #[test]
    fn a_choice_with_a_wait_goes_on_after_its_time() {
        let (mut world, settings) = realm();
        let events = choose(&mut world, &settings, HOUR, "eis", 0).unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Mission(Happened::Chose {
                player: PlayerId(1),
                mission: "eis".to_owned(),
                choice: "Auspex-Sonde schicken".to_owned(),
            })
        );
        let probe = settings.value(Param::MissionsEisProbeMs, GameMs(0));
        let waiting = open(&world, "eis").waiting.clone().unwrap();
        assert_eq!(waiting.until, GameMs(HOUR + probe));
        assert_eq!(waiting.step, "b");
        assert_eq!(open(&world, "eis").deadline(&settings), None);
        assert_eq!(open(&world, "eis").next_moment(&settings), Some(GameMs(HOUR + probe)));
        assert_eq!(
            choose(&mut world, &settings, HOUR * 2, "eis", 0),
            Err(Refusal::NotAllowed("Die Mission wartet noch"))
        );
        world.advance(&settings, GameMs(HOUR + probe - 1));
        assert!(open(&world, "eis").waiting.is_some());
        world.advance(&settings, GameMs(HOUR + probe));
        assert_eq!(open(&world, "eis").step, "b");
        assert_eq!(open(&world, "eis").since, GameMs(HOUR + probe));
        assert_eq!(open(&world, "eis").history, vec!["Auspex-Sonde schicken".to_owned()]);
    }

    #[test]
    fn a_choice_costs_its_price_and_opens_later_choices() {
        let (mut world, settings) = realm();
        let price = settings.value(Param::MissionsEisDrillAdamant, GameMs(0));
        give_adamant(&mut world, price - 1);
        assert_eq!(
            choose(&mut world, &settings, 0, "eis", 1),
            Err(Refusal::NotAllowed("Zu wenig Adamant auf der Hauptwelt"))
        );
        give_adamant(&mut world, price);
        choose(&mut world, &settings, 0, "eis", 1).unwrap();
        assert_eq!(capital_adamant(&world, PlayerId(1)), 0, "exactly enough is enough");
        assert!(world.journals[&PlayerId(1)].flags.contains("eis-bohr"));
        world.advance(&settings, GameMs(settings.value(Param::MissionsEisDrillMs, GameMs(0))));
        let events = choose(&mut world, &settings, DAY, "eis", 0).unwrap();
        assert_eq!(events.len(), 1);
        let journal = &world.journals[&PlayerId(1)];
        assert_eq!(journal.items, vec!["kern".to_owned()]);
        assert_eq!(journal.marks[0].title, "Vorläufer-Kern");
        assert_eq!(journal.marks[0].source, "Das Signal im Eis");
        assert!(!journal.marks[0].harmful);
        assert_eq!(open(&world, "eis").step, "c1");
        assert_eq!(open(&world, "eis").since, GameMs(DAY));
        let events = choose(&mut world, &settings, DAY, "eis", 0).unwrap();
        assert_eq!(
            events[1].kind,
            EventKind::Mission(Happened::Ended {
                player: PlayerId(1),
                mission: "eis".to_owned(),
                outcome: "Kern geborgen. Drei Signale sind verstummt.".to_owned(),
            })
        );
        let journal = &world.journals[&PlayerId(1)];
        assert!(!journal.open.contains_key("eis"));
        assert_eq!(journal.done["eis"].ended, GameMs(DAY));
        assert_eq!(journal.done["eis"].history.len(), 3);
        assert!(journal.marks[0].harmful, "Etwas hat es bemerkt");
        assert_eq!(open(&world, "stimme").since, GameMs(DAY), "woken");
        assert_eq!(open(&world, "stimme").step, "a");
    }

    #[test]
    fn a_closed_choice_says_why() {
        let (mut world, settings) = realm();
        choose(&mut world, &settings, 0, "eis", 0).unwrap();
        world.advance(&settings, GameMs(settings.value(Param::MissionsEisProbeMs, GameMs(0))));
        let step = current_step(&world, PlayerId(1), "eis").unwrap();
        assert!(!possible(&world, &settings, GameMs(0), PlayerId(1), &step.choices[0]));
        assert!(possible(&world, &settings, GameMs(0), PlayerId(1), &step.choices[1]));
        assert!(!allowed(&step.choices[0], &BTreeSet::new()));
        assert!(allowed(&step.choices[1], &BTreeSet::new()));
        assert_eq!(
            choose(&mut world, &settings, DAY * 4, "eis", 0),
            Err(Refusal::NotAllowed("Dafür brauchst du Leute vor Ort: den Bohrtrupp."))
        );
        assert_eq!(
            choose(&mut world, &settings, DAY * 4, "eis", 9),
            Err(Refusal::NotAllowed("Diese Wahl gibt es nicht"))
        );
        assert_eq!(
            choose(&mut world, &settings, DAY * 4, "lotse-x", 0),
            Err(Refusal::NotAllowed("Diese Mission ist nicht offen"))
        );
    }

    #[test]
    fn nothing_is_open_before_the_first_offer_and_while_none_is() {
        let mut world = World::default();
        let settings = Settings::defaults();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let offer = settings.value(Param::MissionsEisOfferMs, GameMs(0));
        assert!(nothing_open(&world, &settings, PlayerId(1), GameMs(offer - 1)));
        assert!(
            !nothing_open(&world, &settings, PlayerId(1), GameMs(offer)),
            "the offer is due"
        );
        assert!(
            nothing_open(&world, &settings, PlayerId(9), GameMs(offer)),
            "no such seat"
        );
        world.advance(&settings, GameMs(offer));
        assert!(
            !nothing_open(&world, &settings, PlayerId(1), GameMs(offer)),
            "eis is open"
        );
        let journal = world.journals.get_mut(&PlayerId(1)).map(Arc::make_mut).unwrap();
        let open = journal.open.remove("eis").unwrap();
        journal.done.insert(
            "eis".to_owned(),
            Done {
                outcome: "fertig".to_owned(),
                history: open.history,
                ended: GameMs(offer),
            },
        );
        let lotse = settings.value(Param::MissionsLotseOfferMs, GameMs(0));
        assert!(
            nothing_open(&world, &settings, PlayerId(1), GameMs(lotse - 1)),
            "eis is done"
        );
        assert!(!nothing_open(&world, &settings, PlayerId(1), GameMs(lotse)));
    }

    #[test]
    fn a_choice_that_costs_cannot_be_taken_without_adamant() {
        let (mut world, settings) = realm();
        give_adamant(&mut world, 0);
        let step = current_step(&world, PlayerId(1), "eis").unwrap();
        assert!(!possible(&world, &settings, GameMs(0), PlayerId(1), &step.choices[1]));
        assert_eq!(
            cost(&step.choices[1], &settings, GameMs(0)),
            settings.value(Param::MissionsEisDrillAdamant, GameMs(0))
        );
        assert_eq!(cost(&step.choices[0], &settings, GameMs(0)), 0);
        assert!(!possible(&world, &settings, GameMs(0), PlayerId(9), &step.choices[0]));
    }

    #[test]
    fn when_the_deadline_passes_the_speaker_takes_the_safe_choice() {
        let (mut world, settings) = realm();
        let decide = settings.value(Param::MissionsDecideMs, GameMs(0));
        assert_eq!(open(&world, "eis").deadline(&settings), Some(GameMs(decide)));
        world.advance(&settings, GameMs(decide - 1));
        assert!(open(&world, "eis").waiting.is_none());
        world.advance(&settings, GameMs(decide));
        let probe = settings.value(Param::MissionsEisProbeMs, GameMs(0));
        assert_eq!(
            open(&world, "eis").waiting.as_ref().unwrap().until,
            GameMs(decide + probe)
        );
        assert_eq!(open(&world, "eis").history, vec!["Auspex-Sonde schicken".to_owned()]);
        // the next deadline counts from the end of the wait; then the mission ends
        let listen = settings.value(Param::MissionsEisListenMs, GameMs(0));
        world.advance(&settings, GameMs(decide + probe + decide + listen + decide));
        let journal = &world.journals[&PlayerId(1)];
        assert_eq!(journal.done["eis"].outcome, "Erstes Bruchstück, geheim.");
        assert_eq!(
            journal.done["eis"].ended,
            GameMs(decide + probe + decide + listen + decide)
        );
        assert!(journal.flags.contains("eis-gehoert"));
        assert!(journal.open.contains_key("stimme"));
    }

    #[test]
    fn advancing_in_steps_or_at_once_gives_the_same_world() {
        let (mut once, settings) = realm();
        let mut steps = once.clone();
        let finish = GameMs(DAY * 30);
        once.advance(&settings, finish);
        for days in 1..=30 {
            steps.advance(&settings, GameMs(DAY * days));
        }
        assert_eq!(once, steps);
        assert!(once.journals[&PlayerId(1)].done.contains_key("lotse"));
    }

    #[test]
    fn a_mission_is_shared_with_the_guild_and_taken_back() {
        let (mut world, settings) = realm();
        crate::research::teach(&mut world, PlayerId(1), crate::research::Tech::Communication3);
        let share = Command::Mission(Order::Share {
            player: PlayerId(1),
            mission: "eis".to_owned(),
        });
        assert_eq!(
            world.apply(&settings, GameMs(0), &share),
            Err(Refusal::NotAllowed("Du bist in keiner Gilde"))
        );
        world
            .apply(
                &settings,
                GameMs(0),
                &Command::Guild(GuildOrder::Found {
                    player: PlayerId(1),
                    name: "Eisenbund".to_owned(),
                    sigil: "EIS".to_owned(),
                    doctrine: Doctrine::Schwurbund,
                }),
            )
            .unwrap();
        let events = world.apply(&settings, GameMs(0), &share).unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Mission(Happened::Shared {
                player: PlayerId(1),
                mission: "eis".to_owned(),
                shared: true,
            })
        );
        assert!(open(&world, "eis").shared);
        world.apply(&settings, GameMs(0), &share).unwrap();
        assert!(!open(&world, "eis").shared);
        let unknown = Command::Mission(Order::Share {
            player: PlayerId(1),
            mission: "gibt-es-nicht".to_owned(),
        });
        assert_eq!(
            world.apply(&settings, GameMs(0), &unknown),
            Err(Refusal::NotAllowed("Diese Mission bleibt bei dir"))
        );
        let closed = Command::Mission(Order::Share {
            player: PlayerId(1),
            mission: "lotse".to_owned(),
        });
        assert_eq!(
            world.apply(&settings, GameMs(0), &closed),
            Err(Refusal::NotAllowed("Diese Mission ist nicht offen"))
        );
    }

    #[test]
    fn reporting_to_the_guild_raises_the_standing() {
        let (mut world, settings) = realm();
        crate::research::teach(&mut world, PlayerId(1), crate::research::Tech::Communication3);
        world
            .apply(
                &settings,
                GameMs(0),
                &Command::Guild(GuildOrder::Found {
                    player: PlayerId(1),
                    name: "Eisenbund".to_owned(),
                    sigil: "EIS".to_owned(),
                    doctrine: Doctrine::Schwurbund,
                }),
            )
            .unwrap();
        choose(&mut world, &settings, 0, "eis", 0).unwrap();
        world.advance(&settings, GameMs(settings.value(Param::MissionsEisProbeMs, GameMs(0))));
        choose(&mut world, &settings, DAY * 3, "eis", 2).unwrap();
        let start = settings.value(Param::GuildsStandingStart, GameMs(0));
        let gain = settings.value(Param::MissionsEisGuildStanding, GameMs(0));
        let member = &world.guilds.values().next().unwrap().members[&PlayerId(1)];
        assert_eq!(member.standing, start + gain);
    }

    #[test]
    fn taking_adamant_takes_what_there_is() {
        let (mut world, _) = realm();
        give_adamant(&mut world, 30);
        assert_eq!(take_adamant(&mut world, PlayerId(1), 50), 30);
        assert_eq!(capital_adamant(&world, PlayerId(1)), 0);
        assert_eq!(take_adamant(&mut world, PlayerId(2), 50), 0);
        assert_eq!(capital_adamant(&world, PlayerId(2)), 0);
    }
}

#[cfg(test)]
#[allow(clippy::assert_is_empty, reason = "the red tests of #331 are kept as written")]
mod lotse_tests;
