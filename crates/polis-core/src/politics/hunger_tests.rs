// Hunger on the mood of a world: L01 of studie-v3/metrik/zusammenspiel.js
// (study values in studie-v3/quellen/jsZ56.txt, `Z55.hun`), decided in
// issue #331 („Geklärt“, point 1). Written first: the hunger of a world is
// not built yet, so this module does not compile until it is.
//
// The rule: the fed share of an own world is the food eaten ÷ the food
// wanted since the last week of politics (`politics.week_ms`, weeks counted
// from the start of the round). Under the line the world gets one memory
// `Cause::Hunger`; every week it deepens by a step (a bigger step under the
// bad line), down to the floor. A fed world halves it every week and loses
// it below 1. There is at most one Hunger memory per world, and it fades only
// so, not with `politics.memory_fade_weeks`. Worlds that want no food never
// hunger.
//
// The API these tests expect:
// * `Cause::Hunger`, label „Hunger“ (it shows in [`reasons`] as „Hunger“);
// * the numbers (params.toml, group `politics`):
//   - `politics.hunger_fed_permille` (`Param::PoliticsHungerFedPermille`,
//     default 900): a world fed under this share in ‰ hungers;
//   - `politics.hunger_bad_permille` (`Param::PoliticsHungerBadPermille`,
//     default 500): under this share the bigger step applies;
//   - `politics.hunger_step` (`Param::PoliticsHungerStep`, default 3);
//   - `politics.hunger_step_bad` (`Param::PoliticsHungerStepBad`, default 6);
//   - `politics.hunger_floor` (`Param::PoliticsHungerFloor`, default 20):
//     the memory weighs at most −20;
//   - `politics.hunger_recover_permille`
//     (`Param::PoliticsHungerRecoverPermille`, default 500): what a fed
//     world keeps of its hunger each week, truncated towards zero
//     (−3 → −1 → gone, as `Math.round` of the study);
// * `politics::hunger::hungry(world, settings, moment, player) ->
//   Vec<(Place, i64)>`: the own worlds that were fed under the line in the
//   last full week, with their fed share in ‰, the hungriest first (ties by
//   place). The Lotse (L06) reads it.
// * The weekly step happens when the world is advanced to the end of a week
//   (`World::advance` to `k × politics.week_ms`), at the latest with that
//   moment.

#[cfg(test)]
use polis_config::{GameMs, Param, Settings};

use super::{Cause, Memory, hunger, mood, polity, reasons};
use crate::universe::{Good, PER_MILLE, Place};
use crate::world::{Command, PlayerId, World};

const LEA: PlayerId = PlayerId(1);
/// The food a test world wants per tick.
const WANT: i64 = 10;

struct Realm {
    world: World,
    settings: Settings,
    /// Lea's capital.
    aurelia: Place,
    /// A second world of Lea.
    kestrel: Place,
}

/// Lea with two worlds that want food, without traits (so a memory weighs
/// what it says) and without workshops (so nothing makes food).
fn realm() -> Realm {
    let mut world = World::default();
    let settings = Settings::defaults();
    world
        .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
        .unwrap();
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
        planet.stock.insert(Good::Food, 0);
        world
            .politics
            .make_mut()
            .worlds
            .entry(place)
            .or_default()
            .traits
            .clear();
    }
    Realm {
        world,
        settings,
        aurelia,
        kestrel,
    }
}

fn value(realm: &Realm, param: Param) -> i64 {
    realm.settings.value(param, GameMs(0))
}

fn week(realm: &Realm) -> i64 {
    value(realm, Param::PoliticsWeekMs)
}

/// The food a test world wants in a week.
fn weekly_want(realm: &Realm) -> i64 {
    WANT * (week(realm) / value(realm, Param::ClockTickMs))
}

/// Stocks `place` with `permille` of the food it wants in a week.
fn stock(realm: &mut Realm, place: Place, permille: i64) {
    let amount = weekly_want(realm) * permille / PER_MILLE;
    realm
        .world
        .universe
        .planets
        .get_mut(&place)
        .unwrap()
        .stock
        .insert(Good::Food, amount);
}

/// Lets week `number` pass with `aurelia` and `kestrel` fed at the shares
/// given in ‰ (stocked at the start of the week).
fn pass_week(realm: &mut Realm, number: i64, aurelia: i64, kestrel: i64) {
    let (first, second) = (realm.aurelia, realm.kestrel);
    stock(realm, first, aurelia);
    stock(realm, second, kestrel);
    let until = GameMs(number * week(realm));
    realm.world.advance(&realm.settings, until);
}

fn hunger_of(realm: &Realm, place: Place) -> Vec<Memory> {
    polity(&realm.world, place)
        .memories
        .into_iter()
        .filter(|memory| memory.cause == Cause::Hunger)
        .collect()
}

/// The weight of the one Hunger memory of `place`, 0 without one.
fn hunger_weight(realm: &Realm, place: Place) -> i64 {
    let found = hunger_of(realm, place);
    assert!(found.len() <= 1, "at most one Hunger memory per world: {found:?}");
    found.first().map_or(0, |memory| memory.weight)
}

/// A share between the bad line and the fed line.
fn thin(realm: &Realm) -> i64 {
    i64::midpoint(
        value(realm, Param::PoliticsHungerBadPermille),
        value(realm, Param::PoliticsHungerFedPermille),
    )
}

#[test]
fn the_numbers_of_hunger_are_admin_numbers() {
    let realm = realm();
    assert_eq!(value(&realm, Param::PoliticsHungerFedPermille), 900);
    assert_eq!(value(&realm, Param::PoliticsHungerBadPermille), 500);
    assert_eq!(value(&realm, Param::PoliticsHungerStep), 3);
    assert_eq!(value(&realm, Param::PoliticsHungerStepBad), 6);
    assert_eq!(value(&realm, Param::PoliticsHungerFloor), 20);
    assert_eq!(value(&realm, Param::PoliticsHungerRecoverPermille), 500);
    assert_eq!(Cause::Hunger.label(), "Hunger");
}

#[test]
fn a_world_fed_under_the_line_gets_hunger_after_a_week() {
    let mut realm = realm();
    let share = thin(&realm);
    let (first, second) = (realm.aurelia, realm.kestrel);
    stock(&mut realm, first, share);
    stock(&mut realm, second, PER_MILLE);
    let almost = GameMs(week(&realm) - value(&realm, Param::ClockTickMs));
    realm.world.advance(&realm.settings, almost);
    assert_eq!(hunger_weight(&realm, first), 0, "not before the week is over");
    realm.world.advance(&realm.settings, GameMs(week(&realm)));
    assert_eq!(hunger_weight(&realm, first), -value(&realm, Param::PoliticsHungerStep));
    assert_eq!(hunger_weight(&realm, second), 0, "a fed world does not hunger");
}

#[test]
fn exactly_at_the_line_is_fed() {
    let mut realm = realm();
    let line = value(&realm, Param::PoliticsHungerFedPermille);
    pass_week(&mut realm, 1, line, line - 1);
    assert_eq!(hunger_weight(&realm, realm.aurelia), 0, "at 90 % a world is fed");
    assert_eq!(
        hunger_weight(&realm, realm.kestrel),
        -value(&realm, Param::PoliticsHungerStep),
        "just under 90 % it hungers"
    );
}

#[test]
fn hunger_deepens_every_week_faster_under_the_bad_line_down_to_the_floor() {
    let mut realm = realm();
    let step = value(&realm, Param::PoliticsHungerStep);
    let bad = value(&realm, Param::PoliticsHungerStepBad);
    let floor = value(&realm, Param::PoliticsHungerFloor);
    let share = thin(&realm);
    pass_week(&mut realm, 1, share, PER_MILLE);
    assert_eq!(hunger_weight(&realm, realm.aurelia), -step);
    pass_week(&mut realm, 2, share, PER_MILLE);
    assert_eq!(hunger_weight(&realm, realm.aurelia), -2 * step);
    let mut expected = -2 * step;
    for number in 3..8 {
        pass_week(&mut realm, number, 0, PER_MILLE);
        expected = (expected - bad).max(-floor);
        assert_eq!(hunger_weight(&realm, realm.aurelia), expected, "week {number}");
    }
    assert_eq!(expected, -floor, "the floor is reached");
    assert_eq!(hunger_of(&realm, realm.aurelia).len(), 1, "one Hunger memory per world");
    assert_eq!(hunger_weight(&realm, realm.kestrel), 0);
}

#[test]
fn a_fed_world_halves_its_hunger_every_week_until_it_is_gone() {
    let mut realm = realm();
    let bad = value(&realm, Param::PoliticsHungerStepBad);
    let keep = value(&realm, Param::PoliticsHungerRecoverPermille);
    pass_week(&mut realm, 1, 0, PER_MILLE);
    pass_week(&mut realm, 2, 0, PER_MILLE);
    let mut expected = -2 * bad;
    assert_eq!(hunger_weight(&realm, realm.aurelia), expected);
    let mut number = 3;
    while expected != 0 {
        pass_week(&mut realm, number, PER_MILLE, PER_MILLE);
        expected = expected * keep / PER_MILLE;
        assert_eq!(hunger_weight(&realm, realm.aurelia), expected, "week {number}");
        number += 1;
    }
    assert!(hunger_of(&realm, realm.aurelia).is_empty(), "forgotten below 1");
    assert_eq!(number, 7, "−12, −6, −3, −1, gone");
}

#[test]
fn a_world_without_food_wants_never_hungers() {
    let mut realm = realm();
    let (first, second) = (realm.aurelia, realm.kestrel);
    for place in [first, second] {
        realm.world.universe.planets.get_mut(&place).unwrap().wants.clear();
    }
    // Kestrel wants steel it does not have, but no food.
    realm
        .world
        .universe
        .planets
        .get_mut(&second)
        .unwrap()
        .wants
        .insert(Good::Steel, WANT);
    for number in 1..4 {
        pass_week(&mut realm, number, 0, 0);
    }
    assert_eq!(hunger_of(&realm, first), []);
    assert_eq!(hunger_of(&realm, second), []);
    let moment = realm.world.settled;
    assert_eq!(hunger::hungry(&realm.world, &realm.settings, moment, LEA), []);
}

#[test]
fn the_mood_falls_week_over_week_and_names_the_hunger() {
    // As the study's L01: mood a, then b < a, then c < b, and the world
    // remembers „Hunger“.
    let mut realm = realm();
    let place = realm.aurelia;
    let first = mood(&realm.world, &realm.settings, GameMs(0), place);
    pass_week(&mut realm, 1, 0, PER_MILLE);
    let second = mood(&realm.world, &realm.settings, realm.world.settled, place);
    pass_week(&mut realm, 2, 0, PER_MILLE);
    let third = mood(&realm.world, &realm.settings, realm.world.settled, place);
    assert!(
        second < first && third < second,
        "Stimmung {first} auf {second} auf {third}"
    );
    let lines = reasons(&realm.world, &realm.settings, realm.world.settled, place);
    let line = lines.iter().find(|reason| reason.label == "Hunger");
    assert_eq!(
        line.map(|reason| reason.value),
        Some(hunger_weight(&realm, place)),
        "{lines:?}"
    );
}

#[test]
fn hunger_does_not_fade_with_time_only_by_being_fed() {
    let mut realm = realm();
    let floor = value(&realm, Param::PoliticsHungerFloor);
    let fade = value(&realm, Param::PoliticsMemoryFadeWeeks);
    for number in 1..=fade + 2 {
        pass_week(&mut realm, number, 0, PER_MILLE);
    }
    let lines = reasons(&realm.world, &realm.settings, realm.world.settled, realm.aurelia);
    let line = lines.iter().find(|reason| reason.label == "Hunger");
    assert_eq!(line.map(|reason| reason.value), Some(-floor), "{lines:?}");
}

#[test]
fn the_hungriest_world_comes_first() {
    let mut realm = realm();
    let share = thin(&realm);
    pass_week(&mut realm, 1, share, 0);
    let moment = realm.world.settled;
    assert_eq!(
        hunger::hungry(&realm.world, &realm.settings, moment, LEA),
        vec![(realm.kestrel, 0), (realm.aurelia, share)]
    );
    pass_week(&mut realm, 2, PER_MILLE, PER_MILLE);
    let moment = realm.world.settled;
    assert!(
        hunger::hungry(&realm.world, &realm.settings, moment, LEA).is_empty(),
        "fed again: nobody hungers, even if a memory is left"
    );
    assert!(
        hunger_weight(&realm, realm.kestrel) < 0,
        "the memory fades only by halves"
    );
}

#[test]
fn a_longer_week_set_live_does_not_stall_the_hunger() {
    let mut realm = realm();
    let short = week(&realm);
    for number in 1..=3 {
        pass_week(&mut realm, number, 0, PER_MILLE);
    }
    let moment = realm.world.settled;
    realm
        .settings
        .change(Param::PoliticsWeekMs, short * 2, moment, false)
        .unwrap();
    let before = hunger_weight(&realm, realm.aurelia);
    let end = hunger::next_week(&realm.world, &realm.settings);
    assert!(
        end.0 <= moment.0 + 2 * short,
        "next week ends at {end:?}, settled {moment:?}"
    );
    let first = realm.aurelia;
    stock(&mut realm, first, 0);
    realm.world.advance(&realm.settings, GameMs(moment.0 + 2 * short));
    assert!(hunger_weight(&realm, realm.aurelia) < before, "the hunger goes on");
}

#[test]
fn a_tick_longer_than_the_week_does_not_hang() {
    let mut realm = realm();
    let week_ms = 1000;
    realm
        .settings
        .change(Param::PoliticsWeekMs, week_ms, GameMs(0), false)
        .unwrap();
    realm
        .settings
        .change(Param::ClockTickMs, week_ms * 3 / 2, GameMs(0), false)
        .unwrap();
    realm.world.advance(&realm.settings, GameMs(week_ms * 10));
    assert!(realm.world.politics.hunger_settled >= GameMs(week_ms * 9));
}

#[test]
fn the_weekly_step_does_not_hang_on_how_often_the_world_is_advanced() {
    let mut once = realm();
    let mut often = realm();
    let share = thin(&once);
    let weeks = 3;
    for realm in [&mut once, &mut often] {
        let (first, second) = (realm.aurelia, realm.kestrel);
        stock(realm, first, share * weeks);
        stock(realm, second, PER_MILLE * weeks);
    }
    let until = GameMs(weeks * week(&once) + week(&once) / 3);
    once.world.advance(&once.settings, until);
    // Steps that end off the weeks and off each other.
    let step = week(&often) / 5 + value(&often, Param::ClockTickMs) * 7;
    let mut moment = 0;
    while moment < until.0 {
        moment = (moment + step).min(until.0);
        often.world.advance(&often.settings, GameMs(moment));
    }
    for place in [once.aurelia, once.kestrel] {
        assert_eq!(hunger_of(&once, place), hunger_of(&often, place));
        assert_eq!(
            polity(&once.world, place).memories,
            polity(&often.world, place).memories
        );
    }
    assert_eq!(once.world.politics.hunger_settled, often.world.politics.hunger_settled);
    assert_eq!(
        once.world.universe.planets[&once.aurelia].meal,
        often.world.universe.planets[&often.aurelia].meal
    );
}

#[test]
fn a_stored_world_keeps_only_the_hunger_state_it_has() {
    let mut realm = realm();
    let aurelia = realm.aurelia;
    let json = |realm: &Realm| serde_json::to_value(&realm.world).unwrap().to_string();
    let quiet = json(&realm);
    assert!(!quiet.contains("fed_weeks"), "no wait is not stored");
    assert!(!quiet.contains("hunger_settled"), "an unsettled week is not stored");
    assert!(!quiet.contains("\"meal\""), "an empty meal is not stored");
    let share = thin(&realm);
    pass_week(&mut realm, 1, share, PER_MILLE);
    let hungry = json(&realm);
    assert!(hungry.contains("hunger_settled"), "a settled week is stored");
    realm
        .world
        .politics
        .make_mut()
        .worlds
        .entry(aurelia)
        .or_default()
        .fed_weeks = 1;
    assert!(json(&realm).contains("fed_weeks"), "a wait is stored");
    let planet = realm.world.universe.planets.get_mut(&aurelia).unwrap();
    planet.meal.wanted = 1;
    assert!(json(&realm).contains("\"meal\""), "a meal with a want is stored");
    let planet = realm.world.universe.planets.get_mut(&aurelia).unwrap();
    planet.meal.wanted = 0;
    planet.meal.eaten = 1;
    assert!(json(&realm).contains("\"meal\""), "a meal with food eaten is stored");
}

#[test]
fn a_world_the_politics_do_not_keep_yet_hungers_too_and_a_fed_one_stays_unkept() {
    let mut realm = realm();
    let (first, second) = (realm.aurelia, realm.kestrel);
    let worlds = &mut realm.world.politics.make_mut().worlds;
    worlds.remove(&first);
    worlds.remove(&second);
    let share = thin(&realm);
    pass_week(&mut realm, 1, share, PER_MILLE);
    assert_eq!(hunger_weight(&realm, first), -value(&realm, Param::PoliticsHungerStep));
    assert!(
        !realm.world.politics.worlds.contains_key(&second),
        "a fed world the politics do not keep is left alone"
    );
}
