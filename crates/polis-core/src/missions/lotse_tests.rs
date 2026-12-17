// Choices of „Der Lotse ohne Gilde“ that hang on the standing with the
// Raumfahrergilde (L05) and on a shortage of food (L06) of
// studie-v3/metrik/zusammenspiel.js (study values in
// studie-v3/quellen/jsZ56.txt, `Z55.lotse`), decided in issue #331
// („Geklärt“, points 2 to 4). Written first: the conditions and effects are
// not built yet, so this module does not compile until they are.
//
// The API these tests expect:
// * the condition of a choice is data, `Choice.needs: Option<Condition>` with
//   `catalog::Condition` (re-exported from `missions`):
//   - `Condition::Flag(flag, reason)`: the flags of today;
//   - `Condition::GuildStanding(Param)`: open from this standing with the
//     main guild of the gates (`gates::guild::MAIN`, the Raumfahrergilde);
//     closed with „Erst ab Ansehen {need} bei der Raumfahrergilde. Jetzt:
//     {standing}.“;
//   - `Condition::Hunger(reason)`: open while an own world hungers
//     (`politics::hunger::hungry` is not empty);
// * `missions::closed(world, settings, moment, player, choice) ->
//   Option<String>`: why a choice is closed (`None` when it is open);
//   `possible` stays and is false for a closed choice; `Order::Choose` on a
//   closed choice is refused with a `Refusal` whose text is that reason;
// * new effects in `catalog::Effect`:
//   - `Effect::GuildStanding(Param)`: the standing with the Raumfahrergilde
//     rises by the number (clamped by `gates.full`);
//   - `Effect::Feed { mood: Param, weeks: Param }`: the hungriest own world
//     loses its Hunger memory, remembers `Cause::Fed` with the weight `mood`
//     and does not hunger at the next `weeks` weekly steps;
// * `politics::Cause::Fed` (a memory of food brought to the world);
// * the numbers (params.toml, group `missions`):
//   - `missions.lotse_ask_standing` (`Param::MissionsLotseAskStanding`, 60);
//   - `missions.lotse_ask_gain` (`Param::MissionsLotseAskGain`, 3);
//   - `missions.lotse_food_mood` (`Param::MissionsLotseFoodMood`, 5);
//   - `missions.lotse_food_weeks` (`Param::MissionsLotseFoodWeeks`, 4);
// * step „a“ of „lotse“ gets two choices, neither safe, both ending the
//   mission: „Die Raumfahrergilde vorher fragen“ (GuildStanding, effects
//   GuildStanding + Mark „Gesegnete Route“, end „Die Gilde segnet die
//   Route.“) and „Ihn Nahrung fliegen lassen“ (Hunger with the reason „Keine
//   deiner Welten hungert gerade. …“, effect Feed, end „Der Lotse bringt
//   Nahrung.“). The SHAPE table in catalog.rs follows.

#[cfg(test)]
use polis_config::{GameMs, Param, Settings};

use super::catalog::Condition;
use super::{Choice, Effect, Happened, Next, Order, closed, mission, possible};
use crate::gates::guild::{self, MAIN};
use crate::politics::{self, Cause};
use crate::universe::{Good, PER_MILLE, Place};
use crate::world::{Command, EventKind, PlayerId, Refusal, World};

const LEA: PlayerId = PlayerId(1);
const NOW: GameMs = GameMs(0);
const ASK: &str = "Die Raumfahrergilde vorher fragen";
const FOOD: &str = "Ihn Nahrung fliegen lassen";
/// The food a test world wants per tick.
const WANT: i64 = 10;

struct Realm {
    world: World,
    settings: Settings,
    aurelia: Place,
    kestrel: Place,
}

/// Lea with the guilds of the gates, two worlds that want food (no
/// traits, no workshops) and the Lotse open at step „a“.
fn realm_with(settings: Settings) -> Realm {
    let mut world = World::default();
    world
        .apply(&settings, NOW, &Command::Join { name: "Lea".to_owned() })
        .unwrap();
    world.gates.guilds = guild::founding(&settings, NOW);
    let aurelia = world.players[&LEA].capital.unwrap();
    let kestrel = *world
        .universe
        .planets
        .iter()
        .find(|(place, planet)| planet.owner.is_none() && **place != aurelia)
        .unwrap()
        .0;
    world.universe.grant(kestrel, Some(LEA));
    for place in [aurelia, kestrel] {
        let planet = world.universe.planets.get_mut(&place).unwrap();
        planet.workshops.clear();
        planet.wants.clear();
        planet.wants.insert(Good::Food, WANT);
        world
            .politics
            .make_mut()
            .worlds
            .entry(place)
            .or_default()
            .traits
            .clear();
    }
    world.advance(&settings, NOW);
    assert_eq!(world.journals[&LEA].open["lotse"].step, "a");
    Realm {
        world,
        settings,
        aurelia,
        kestrel,
    }
}

fn realm() -> Realm {
    let mut settings = Settings::defaults();
    settings.change(Param::MissionsLotseOfferMs, 0, NOW, false).unwrap();
    realm_with(settings)
}

fn value(realm: &Realm, param: Param) -> i64 {
    realm.settings.value(param, NOW)
}

fn index_of(label: &str) -> usize {
    let step = mission("lotse").unwrap().step("a").unwrap();
    step.choices.iter().position(|choice| choice.label == label).unwrap()
}

fn choice_of(label: &str) -> &'static Choice {
    &mission("lotse").unwrap().step("a").unwrap().choices[index_of(label)]
}

fn standing(realm: &Realm) -> i64 {
    realm.world.gates.standing(&realm.settings, NOW, MAIN, LEA)
}

/// Sets the standing with the Raumfahrergilde to `target`.
fn set_standing(realm: &mut Realm, target: i64) {
    let change = target - standing(realm);
    realm
        .world
        .gates
        .shift_standing(&realm.settings, NOW, MAIN, LEA, change);
    assert_eq!(standing(realm), target);
}

fn choose(realm: &mut Realm, moment: GameMs, label: &str) -> Result<Vec<crate::Event>, Refusal> {
    realm.world.apply(
        &realm.settings,
        moment,
        &Command::Mission(Order::Choose {
            player: LEA,
            mission: "lotse".to_owned(),
            choice: index_of(label),
        }),
    )
}

fn why(realm: &Realm, moment: GameMs, label: &str) -> Option<String> {
    closed(&realm.world, &realm.settings, moment, LEA, choice_of(label))
}

fn open_now(realm: &Realm, moment: GameMs, label: &str) -> bool {
    possible(&realm.world, &realm.settings, moment, LEA, choice_of(label))
}

fn week(realm: &Realm) -> i64 {
    value(realm, Param::PoliticsWeekMs)
}

/// Lets week `number` pass with the worlds fed at the shares in ‰.
fn pass_week(realm: &mut Realm, number: i64, aurelia: i64, kestrel: i64) {
    let weekly = WANT * (week(realm) / value(realm, Param::ClockTickMs));
    for (place, share) in [(realm.aurelia, aurelia), (realm.kestrel, kestrel)] {
        realm
            .world
            .universe
            .planets
            .get_mut(&place)
            .unwrap()
            .stock
            .insert(Good::Food, weekly * share / PER_MILLE);
    }
    let until = GameMs(number * week(realm));
    realm.world.advance(&realm.settings, until);
}

fn memories(realm: &Realm, place: Place, cause: Cause) -> Vec<politics::Memory> {
    politics::polity(&realm.world, place)
        .memories
        .into_iter()
        .filter(|memory| memory.cause == cause)
        .collect()
}

fn ended(events: &[crate::Event]) -> bool {
    events
        .iter()
        .any(|event| matches!(&event.kind, EventKind::Mission(Happened::Ended { mission, .. }) if mission == "lotse"))
}

#[test]
fn the_numbers_of_the_lotse_are_admin_numbers() {
    let realm = realm();
    assert_eq!(value(&realm, Param::MissionsLotseAskStanding), 60);
    assert_eq!(value(&realm, Param::MissionsLotseAskGain), 3);
    assert_eq!(value(&realm, Param::MissionsLotseFoodMood), 5);
    assert_eq!(value(&realm, Param::MissionsLotseFoodWeeks), 4);
}

// L05: a choice hangs on the standing with the Raumfahrergilde.

#[test]
fn asking_the_guild_is_closed_below_the_standing_and_says_why() {
    let mut realm = realm();
    let need = value(&realm, Param::MissionsLotseAskStanding);
    set_standing(&mut realm, need - 1);
    let reason = format!("Erst ab Ansehen {need} bei der Raumfahrergilde. Jetzt: {}.", need - 1);
    assert_eq!(why(&realm, NOW, ASK), Some(reason.clone()));
    assert!(!open_now(&realm, NOW, ASK));
    let refusal = choose(&mut realm, NOW, ASK).unwrap_err();
    assert_eq!(refusal.to_string(), reason);
    assert!(
        realm.world.journals[&LEA].open.contains_key("lotse"),
        "nothing happened"
    );
    assert_eq!(standing(&realm), need - 1);
}

#[test]
fn asking_the_guild_names_the_standing_of_now() {
    let mut realm = realm();
    let start = value(&realm, Param::GatesStandingStart);
    let need = value(&realm, Param::MissionsLotseAskStanding);
    assert!(start < need, "a new realm cannot ask yet");
    assert_eq!(
        why(&realm, NOW, ASK),
        Some(format!(
            "Erst ab Ansehen {need} bei der Raumfahrergilde. Jetzt: {start}."
        ))
    );
    set_standing(&mut realm, start + 1);
    assert_eq!(
        why(&realm, NOW, ASK),
        Some(format!(
            "Erst ab Ansehen {need} bei der Raumfahrergilde. Jetzt: {}.",
            start + 1
        ))
    );
}

#[test]
fn asking_the_guild_opens_at_the_standing() {
    let mut realm = realm();
    let need = value(&realm, Param::MissionsLotseAskStanding);
    set_standing(&mut realm, need);
    assert_eq!(why(&realm, NOW, ASK), None);
    assert!(open_now(&realm, NOW, ASK));
}

#[test]
fn the_standing_line_is_read_from_the_settings() {
    let mut settings = Settings::defaults();
    settings.change(Param::MissionsLotseOfferMs, 0, NOW, false).unwrap();
    let start = settings.value(Param::GatesStandingStart, NOW);
    settings
        .change(Param::MissionsLotseAskStanding, start, NOW, false)
        .unwrap();
    let realm = realm_with(settings);
    assert_eq!(why(&realm, NOW, ASK), None, "open at the line the admin set");
}

#[test]
fn asking_the_guild_raises_the_standing_blesses_the_route_and_ends() {
    let mut realm = realm();
    let need = value(&realm, Param::MissionsLotseAskStanding);
    let gain = value(&realm, Param::MissionsLotseAskGain);
    set_standing(&mut realm, need);
    let events = choose(&mut realm, NOW, ASK).unwrap();
    assert_eq!(standing(&realm), need + gain);
    let journal = &realm.world.journals[&LEA];
    assert_eq!(journal.marks[0].title, "Gesegnete Route");
    assert_eq!(journal.marks[0].source, "Der Lotse ohne Gilde");
    assert!(!journal.marks[0].harmful);
    assert!(ended(&events), "{events:?}");
    assert!(!journal.open.contains_key("lotse"));
    assert!(journal.done.contains_key("lotse"));
}

// L06: a choice hangs on a shortage of food.

#[test]
fn flying_food_is_closed_while_no_world_hungers() {
    let mut realm = realm();
    pass_week(&mut realm, 1, PER_MILLE, PER_MILLE);
    let moment = realm.world.settled;
    let reason = why(&realm, moment, FOOD).expect("closed");
    assert!(reason.starts_with("Keine deiner Welten hungert gerade."), "{reason}");
    assert!(!open_now(&realm, moment, FOOD));
    let refusal = choose(&mut realm, moment, FOOD).unwrap_err();
    assert_eq!(refusal.to_string(), reason);
}

#[test]
fn flying_food_opens_while_a_world_hungers() {
    let mut realm = realm();
    let line = value(&realm, Param::PoliticsHungerFedPermille);
    pass_week(&mut realm, 1, line - 1, PER_MILLE);
    let moment = realm.world.settled;
    assert_eq!(why(&realm, moment, FOOD), None);
    assert!(open_now(&realm, moment, FOOD));
}

#[test]
fn flying_food_feeds_the_hungriest_world() {
    let mut realm = realm();
    let line = value(&realm, Param::PoliticsHungerFedPermille);
    let lift = value(&realm, Param::MissionsLotseFoodMood);
    pass_week(&mut realm, 1, 0, line - 1);
    let moment = realm.world.settled;
    let (first, second) = (realm.aurelia, realm.kestrel);
    let hunger = memories(&realm, first, Cause::Hunger)[0].weight;
    let before = politics::mood(&realm.world, &realm.settings, moment, first);
    let events = choose(&mut realm, moment, FOOD).unwrap();
    assert!(memories(&realm, first, Cause::Hunger).is_empty(), "the hungriest world");
    let fed = memories(&realm, first, Cause::Fed);
    assert_eq!(fed.len(), 1);
    assert_eq!(fed[0].weight, lift);
    let after = politics::mood(&realm.world, &realm.settings, moment, first);
    assert_eq!(after - before, lift - hunger, "Stimmung {before} auf {after}");
    assert_eq!(
        memories(&realm, second, Cause::Hunger).len(),
        1,
        "the other world still hungers"
    );
    assert!(memories(&realm, second, Cause::Fed).is_empty());
    assert!(ended(&events), "{events:?}");
}

#[test]
fn a_world_the_lotse_fed_does_not_hunger_for_its_weeks() {
    let mut realm = realm();
    let weeks = value(&realm, Param::MissionsLotseFoodWeeks);
    pass_week(&mut realm, 1, 0, PER_MILLE);
    let moment = realm.world.settled;
    choose(&mut realm, moment, FOOD).unwrap();
    let place = realm.aurelia;
    for number in 2..=1 + weeks {
        pass_week(&mut realm, number, 0, PER_MILLE);
        assert!(
            memories(&realm, place, Cause::Hunger).is_empty(),
            "week {number}: still fed by the Lotse"
        );
    }
    pass_week(&mut realm, 2 + weeks, 0, PER_MILLE);
    assert_eq!(
        memories(&realm, place, Cause::Hunger).len(),
        1,
        "the hunger comes back after the weeks of the Lotse"
    );
}

// Point 4: the conditions of a choice are data.

#[test]
fn every_condition_of_a_choice_is_data() {
    for found in super::MISSIONS {
        for step in found.steps {
            for choice in step.choices {
                match choice.needs {
                    None => {}
                    Some(Condition::Flag(flag, reason)) => {
                        assert!(
                            !flag.is_empty() && !reason.is_empty(),
                            "{}:{}",
                            found.code,
                            choice.label
                        );
                    }
                    Some(Condition::Hunger(reason)) => {
                        assert!(!reason.is_empty(), "{}:{}", found.code, choice.label);
                    }
                    Some(Condition::GuildStanding(param)) => {
                        assert!(
                            Settings::defaults().value(param, NOW) > 0,
                            "{}:{} needs a standing above 0",
                            found.code,
                            choice.label
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_lotse_offers_a_choice_by_standing_and_one_by_shortage() {
    let ask = choice_of(ASK);
    assert_eq!(
        ask.needs,
        Some(Condition::GuildStanding(Param::MissionsLotseAskStanding))
    );
    assert!(!ask.safe);
    assert!(
        ask.effects
            .contains(&Effect::GuildStanding(Param::MissionsLotseAskGain))
    );
    assert!(
        ask.effects
            .iter()
            .any(|effect| matches!(effect, Effect::Mark("Gesegnete Route", _, false)))
    );
    assert!(matches!(ask.next, Next::End(_)));
    let food = choice_of(FOOD);
    assert!(
        matches!(food.needs, Some(Condition::Hunger(reason)) if reason.starts_with("Keine deiner Welten hungert gerade.")),
        "{:?}",
        food.needs
    );
    assert!(!food.safe);
    assert!(food.effects.contains(&Effect::Feed {
        mood: Param::MissionsLotseFoodMood,
        weeks: Param::MissionsLotseFoodWeeks,
    }));
    assert!(matches!(food.next, Next::End(_)));
    let beyond_flags = mission("lotse")
        .unwrap()
        .steps
        .iter()
        .flat_map(|step| step.choices)
        .filter(|choice| !matches!(choice.needs, None | Some(Condition::Flag(..))))
        .count();
    assert_eq!(beyond_flags, 2, "two choices of the Lotse hang on more than a flag");
}
