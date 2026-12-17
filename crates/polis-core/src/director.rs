//! The event director (okf/features/v3-systemic-interplay.md, section 4):
//! once per game day it judges every realm and may strike with a major
//! event. The threat follows the state (the weakness of the realm and the
//! strength of its group), never the clock; the pace of the round sets the
//! chance and the rest after a bad event; everything is seeded and happens
//! on the day boundaries, so one jump or two give the same events. A strike
//! only lowers the mood of the capital and never takes an asset, so an absent
//! player loses nothing (okf/features/v3-gaps.md, L3).

use polis_config::{GameMs, Param, Settings};

use crate::ledger::{Actor, Cause, Draft, FactId, Inputs, Kind};
use crate::politics::{self, Cause as Memory};
use crate::rng::Rng;
use crate::universe::PER_MILLE;
use crate::world::{PlayerId, World};

/// The named rule of the director; the cause of its events.
pub const RULE: &str = "regie-bedraengnis";

/// The pace of the round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Pace {
    /// ruhig.
    Calm,
    /// stetig.
    Steady,
    /// hart.
    Harsh,
}

impl Pace {
    /// Every pace, calm first.
    pub const ALL: &'static [Pace] = &[Pace::Calm, Pace::Steady, Pace::Harsh];

    /// The value of `director.pace`.
    #[must_use]
    pub fn of_value(value: i64) -> Self {
        usize::try_from(value)
            .ok()
            .and_then(|index| Self::ALL.get(index))
            .copied()
            .unwrap_or(Pace::Harsh)
    }

    /// The code in the forms and in the logs.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Pace::Calm => "calm",
            Pace::Steady => "steady",
            Pace::Harsh => "harsh",
        }
    }

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Pace::Calm => "ruhig",
            Pace::Steady => "stetig",
            Pace::Harsh => "hart",
        }
    }

    /// The value of `director.pace` for this pace.
    #[must_use]
    pub fn value(self) -> i64 {
        let index = Self::ALL.iter().position(|pace| *pace == self).unwrap_or_default();
        i64::try_from(index).unwrap_or_default()
    }

    fn rest(self) -> Param {
        match self {
            Pace::Calm => Param::DirectorCalmRestMs,
            Pace::Steady => Param::DirectorSteadyRestMs,
            Pace::Harsh => Param::DirectorHarshRestMs,
        }
    }

    fn chance(self) -> Param {
        match self {
            Pace::Calm => Param::DirectorCalmChancePerDay,
            Pace::Steady => Param::DirectorSteadyChancePerDay,
            Pace::Harsh => Param::DirectorHarshChancePerDay,
        }
    }
}

/// The pace in force at `moment`.
#[must_use]
pub fn pace(settings: &Settings, moment: GameMs) -> Pace {
    Pace::of_value(settings.value(Param::DirectorPace, moment))
}

/// The rest after a bad event at the pace in force at `moment`.
#[must_use]
pub fn rest_ms(settings: &Settings, moment: GameMs) -> i64 {
    settings.value(pace(settings, moment).rest(), moment)
}

fn day_ms(settings: &Settings, moment: GameMs) -> i64 {
    settings.value(Param::DirectorDayMs, moment).max(1)
}

/// The next day boundary the director judges, once someone has joined.
#[must_use]
pub fn next_due(world: &World, settings: &Settings) -> Option<GameMs> {
    if world.players.is_empty() {
        return None;
    }
    Some(GameMs(first_day(world).saturating_mul(day_ms(settings, world.settled))))
}

/// The next game day to judge; day 0 is the start of the round and nothing
/// strikes in it.
fn first_day(world: &World) -> i64 {
    world.ledger.day.max(1)
}

/// Starts the ledger of a world that never judged (a new round, or one from
/// before the director) after the day the world has reached, so a realm that
/// joins late is not judged for the days before it existed.
pub fn start(world: &mut World, settings: &Settings) {
    if world.ledger.day == 0 && !world.players.is_empty() {
        let reached = world.settled.0 / day_ms(settings, world.settled);
        world.ledger.day = reached.saturating_add(1);
    }
}

/// The strength of a realm for the director: ore, mines and worlds, each
/// with its own weight.
#[must_use]
pub fn strength(world: &World, settings: &Settings, moment: GameMs, seat: PlayerId) -> i64 {
    let Some(realm) = world.players.get(&seat) else {
        return 0;
    };
    let worlds = i64::try_from(world.universe.worlds_of(seat).count()).unwrap_or(i64::MAX);
    realm
        .home
        .ore
        .saturating_add(
            realm
                .home
                .mines
                .saturating_mul(settings.value(Param::DirectorMineStrength, moment)),
        )
        .saturating_add(worlds.saturating_mul(settings.value(Param::DirectorWorldStrength, moment)))
}

/// The realm, its friends and its guild mates.
fn group_of(world: &World, seat: PlayerId) -> Vec<PlayerId> {
    let mates = crate::guilds::guild_of(world, seat)
        .and_then(|id| world.guilds.get(&id))
        .into_iter()
        .flat_map(|guild| guild.members.keys().copied());
    let mut group: Vec<PlayerId> = std::iter::once(seat)
        .chain(world.friends.friends_of(seat))
        .chain(mates)
        .collect();
    group.sort();
    group.dedup();
    group
}

/// What the director reads of `seat`: the weakness of the realm against the
/// mean of all realms (‰, 0 at or above the mean) and the strength of its
/// group, both from the smoothed strengths.
#[must_use]
pub fn read(world: &World, seat: PlayerId) -> Inputs {
    let smooth = |who: &PlayerId| world.ledger.smooth.get(who).copied().unwrap_or_default();
    let total = world.players.keys().map(smooth).fold(0, i64::saturating_add);
    let count = i64::try_from(world.players.len()).unwrap_or(1).max(1);
    let mean = total / count;
    let held = smooth(&seat);
    let deficit = mean.saturating_sub(held).max(0);
    let weakness = if mean > 0 {
        deficit.saturating_mul(PER_MILLE) / mean
    } else {
        0
    };
    let group = group_of(world, seat).iter().map(smooth).fold(0, i64::saturating_add);
    Inputs { weakness, group }
}

/// How hard an event strikes with these inputs: the base, more for a strong
/// group, less for a weak realm; at least one point and at most
/// `director.threat_max`. A weaker realm with a
/// weaker group never meets the harder threat.
#[must_use]
pub fn threat(settings: &Settings, moment: GameMs, inputs: Inputs) -> i64 {
    let value = |param| settings.value(param, moment);
    let more = inputs.group / value(Param::DirectorGroupUnit).max(1);
    let less = inputs.weakness.saturating_mul(value(Param::DirectorWeakRelief)) / PER_MILLE;
    value(Param::DirectorThreatBase)
        .saturating_add(more)
        .saturating_sub(less)
        .clamp(1, value(Param::DirectorThreatMax).max(1))
}

/// Lets the smoothed strengths follow the real ones by
/// `director.smoothing` ‰ of the gap; a new realm starts at its strength.
fn smooth(world: &mut World, settings: &Settings, moment: GameMs) {
    let share = settings.value(Param::DirectorSmoothing, moment);
    let seats: Vec<PlayerId> = world.players.keys().copied().collect();
    for seat in seats {
        let actual = strength(world, settings, moment, seat);
        let kept = world.ledger.smooth.get(&seat).copied();
        let next = match kept {
            Some(before) => before.saturating_add(actual.saturating_sub(before).saturating_mul(share) / PER_MILLE),
            None => actual,
        };
        world.ledger.smooth.insert(seat, next);
    }
}

fn rolls(seed: u64, index: i64, seat: PlayerId) -> i64 {
    let index = u64::try_from(index).unwrap_or_default();
    let mut day_rng = Rng::new(seed ^ index);
    let mixed = day_rng.next_u64() ^ u64::from(seat.0);
    let roll = Rng::new(mixed).below(u64::try_from(PER_MILLE).unwrap_or(1));
    i64::try_from(roll).unwrap_or_default()
}

/// Strikes the realm `seat` at `moment`: writes the major event with the inputs
/// it read, lowers the mood of the capital, and starts the rest. Returns the
/// fact.
pub fn strike(world: &mut World, settings: &Settings, seat: PlayerId, moment: GameMs) -> FactId {
    let inputs = read(world, seat);
    let weight = threat(settings, moment, inputs);
    let place = world.players.get(&seat).and_then(|realm| realm.capital);
    let id = world.ledger.record(
        settings,
        moment,
        Draft {
            subject: seat,
            actor: Actor::Director,
            kind: Kind::Crisis,
            weight: -weight,
            place,
            cause: Cause::Rule(RULE.to_owned()),
            note: "Die Regie lässt Unruhe über das Reich kommen".to_owned(),
        },
    );
    if let Some(fact) = world.ledger.get_mut(seat, id) {
        fact.major = true;
        fact.inputs = Some(inputs);
    }
    if let Some(place) = place {
        politics::remember(world, settings, place, Memory::Director, -weight, moment);
    }
    let rest = rest_ms(settings, moment);
    world.ledger.rest.insert(seat, GameMs(moment.0.saturating_add(rest)));
    id
}

/// Judges every day boundary that falls due by `moment`.
pub fn settle(world: &mut World, settings: &Settings, moment: GameMs) {
    while let Some(falls) = next_due(world, settings).filter(|falls| *falls <= moment) {
        let index = first_day(world);
        world.ledger.day = index.saturating_add(1);
        smooth(world, settings, falls);
        let chance = settings.value(pace(settings, falls).chance(), falls);
        let limit = settings.value(Param::DirectorMajorPerDay, falls);
        let seats: Vec<PlayerId> = world.players.keys().copied().collect();
        for seat in seats {
            let resting = world.ledger.rest.get(&seat).is_some_and(|until| *until > falls);
            let today = world
                .ledger
                .facts
                .get(&seat)
                .into_iter()
                .flatten()
                .filter(|fact| fact.major && fact.time.0 / day_ms(settings, falls) == index)
                .count();
            let crowded = i64::try_from(today).unwrap_or(i64::MAX) >= limit;
            if !resting && !crowded && rolls(world.ledger.seed, index, seat) < chance {
                strike(world, settings, seat, falls);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Command;

    const DAY: i64 = 86_400_000;

    fn realms(names: &[&str]) -> (World, Settings) {
        let mut world = World::default();
        let settings = Settings::defaults();
        for name in names {
            world
                .apply(
                    &settings,
                    GameMs(0),
                    &Command::Join {
                        name: (*name).to_owned(),
                    },
                )
                .unwrap();
        }
        (world, settings)
    }

    fn always(settings: &mut Settings, pace: Pace) {
        let chance = pace.chance();
        settings.change(chance, 1000, GameMs(0), false).unwrap();
        settings
            .change(Param::DirectorPace, pace.value(), GameMs(0), false)
            .unwrap();
    }

    fn majors(world: &World, seat: PlayerId) -> Vec<i64> {
        world
            .ledger
            .facts
            .get(&seat)
            .into_iter()
            .flatten()
            .filter(|fact| fact.major)
            .map(|fact| fact.time.0)
            .collect()
    }

    #[test]
    fn nothing_is_due_without_a_realm_and_the_first_judgement_is_after_day_one() {
        let settings = Settings::defaults();
        assert_eq!(next_due(&World::default(), &settings), None);
        let (world, settings) = realms(&["Lea"]);
        assert_eq!(next_due(&world, &settings), Some(GameMs(DAY)));
    }

    #[test]
    fn it_strikes_on_day_boundaries_and_rests_afterwards() {
        let (mut world, mut settings) = realms(&["Lea"]);
        always(&mut settings, Pace::Steady);
        world.advance(&settings, GameMs(DAY - 1));
        assert_eq!(majors(&world, PlayerId(1)), Vec::<i64>::new());
        world.advance(&settings, GameMs(DAY));
        assert_eq!(majors(&world, PlayerId(1)), [DAY]);
        // The rest is two days at the steady pace: day 2 and 3 are quiet, day 3 is the end.
        world.advance(&settings, GameMs(3 * DAY - 1));
        assert_eq!(majors(&world, PlayerId(1)), [DAY]);
        world.advance(&settings, GameMs(3 * DAY));
        assert_eq!(majors(&world, PlayerId(1)), [DAY, 3 * DAY]);
    }

    #[test]
    fn one_jump_or_two_give_the_same_events() {
        let (mut once, mut settings) = realms(&["Lea", "Tom"]);
        always(&mut settings, Pace::Steady);
        settings
            .change(Param::DirectorSteadyChancePerDay, 500, GameMs(0), false)
            .unwrap();
        let mut twice = once.clone();
        once.advance(&settings, GameMs(40 * DAY));
        twice.advance(&settings, GameMs(17 * DAY + 5));
        twice.advance(&settings, GameMs(40 * DAY));
        assert_eq!(once.ledger.facts, twice.ledger.facts);
        assert_ne!(majors(&once, PlayerId(1)), Vec::<i64>::new());
    }

    #[test]
    fn the_seed_and_the_realm_change_the_rolls() {
        let rolled: Vec<i64> = (0..8).map(|seed| rolls(seed, 3, PlayerId(1))).collect();
        assert!(rolled.windows(2).any(|pair| pair[0] != pair[1]));
        assert_eq!(rolls(5, 3, PlayerId(1)), rolls(5, 3, PlayerId(1)));
        let by_index: Vec<i64> = (1..9).map(|index| rolls(5, index, PlayerId(1))).collect();
        assert!(by_index.windows(2).any(|pair| pair[0] != pair[1]));
        let by_seat: Vec<i64> = (1..9).map(|seat| rolls(5, 3, PlayerId(seat))).collect();
        assert!(by_seat.windows(2).any(|pair| pair[0] != pair[1]));
        assert!(rolled.iter().all(|roll| (0..PER_MILLE).contains(roll)));
        assert_eq!(rolls(5, -4, PlayerId(1)), rolls(5, 0, PlayerId(1)));
    }

    #[test]
    fn the_pace_sets_chance_and_rest() {
        let settings = Settings::defaults();
        let calm = settings.value(Pace::Calm.rest(), GameMs(0));
        let steady = settings.value(Pace::Steady.rest(), GameMs(0));
        let harsh = settings.value(Pace::Harsh.rest(), GameMs(0));
        assert!(calm > steady && steady > harsh);
        let chance = |pace: Pace| settings.value(pace.chance(), GameMs(0));
        assert!(chance(Pace::Calm) < chance(Pace::Steady) && chance(Pace::Steady) < chance(Pace::Harsh));
        assert_eq!(pace(&settings, GameMs(0)), Pace::Steady);
        assert_eq!(rest_ms(&settings, GameMs(0)), steady);
        for pace in Pace::ALL {
            assert_eq!(Pace::of_value(pace.value()), *pace);
        }
        assert_eq!(Pace::of_value(7), Pace::Harsh);
        assert_eq!(Pace::Calm.code(), "calm");
        assert_eq!(Pace::Steady.code(), "steady");
        assert_eq!(Pace::Harsh.code(), "harsh");
        assert_eq!(
            [Pace::Calm.label(), Pace::Steady.label(), Pace::Harsh.label()],
            ["ruhig", "stetig", "hart"]
        );
    }

    #[test]
    fn a_harsher_pace_strikes_more_often() {
        let counts: Vec<usize> = Pace::ALL
            .iter()
            .map(|pace| {
                let (mut world, mut settings) = realms(&["Lea"]);
                settings
                    .change(Param::DirectorPace, pace.value(), GameMs(0), false)
                    .unwrap();
                world.advance(&settings, GameMs(200 * DAY));
                majors(&world, PlayerId(1)).len()
            })
            .collect();
        assert!(counts[0] < counts[1] && counts[1] < counts[2], "{counts:?}");
    }

    #[test]
    fn a_strike_lowers_mood_never_assets_and_names_its_inputs() {
        let (mut world, mut settings) = realms(&["Lea"]);
        always(&mut settings, Pace::Steady);
        let ore = world.players[&PlayerId(1)].home.ore;
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let id = strike(&mut world, &settings, PlayerId(1), GameMs(DAY));
        let fact = world.ledger.find(PlayerId(1), id).unwrap();
        assert_eq!(fact.actor, Actor::Director);
        assert_eq!(fact.cause, Cause::Rule(RULE.to_owned()));
        assert!(fact.major && fact.weight < 0 && fact.inputs.is_some());
        assert_eq!(world.players[&PlayerId(1)].home.ore, ore);
        let memories = &world.politics.worlds[&capital].memories;
        assert_eq!(memories.len(), 1);
        assert_eq!(memories[0].cause, Memory::Director);
        assert_eq!(memories[0].weight, fact.weight);
        assert_eq!(
            world.ledger.rest[&PlayerId(1)],
            GameMs(DAY + rest_ms(&settings, GameMs(DAY)))
        );
    }

    #[test]
    fn the_threat_rises_with_the_group_and_falls_with_weakness() {
        let settings = Settings::defaults();
        let moment = GameMs(0);
        let base = threat(&settings, moment, Inputs { weakness: 0, group: 0 });
        assert_eq!(base, settings.value(Param::DirectorThreatBase, moment));
        let strong = threat(
            &settings,
            moment,
            Inputs {
                weakness: 0,
                group: 4_000_000,
            },
        );
        assert!(strong > base);
        let weak = threat(
            &settings,
            moment,
            Inputs {
                weakness: 1000,
                group: 0,
            },
        );
        assert!(weak < base && weak >= 1);
        let unit = settings.value(Param::DirectorGroupUnit, moment);
        assert_eq!(
            threat(
                &settings,
                moment,
                Inputs {
                    weakness: 0,
                    group: unit
                }
            ),
            base + 1
        );
        assert_eq!(
            threat(
                &settings,
                moment,
                Inputs {
                    weakness: 0,
                    group: unit - 1
                }
            ),
            base
        );
        for weakness in [0, 300, 700, 1000] {
            for group in [0, 500_000, 9_000_000] {
                let milder = threat(
                    &settings,
                    moment,
                    Inputs {
                        weakness: weakness + 1,
                        group,
                    },
                );
                assert!(milder <= threat(&settings, moment, Inputs { weakness, group }));
            }
        }
    }

    #[test]
    fn weakness_is_read_against_the_mean_of_the_smoothed_strengths() {
        let (mut world, _) = realms(&["Lea", "Tom"]);
        world.ledger.smooth.insert(PlayerId(1), 100);
        world.ledger.smooth.insert(PlayerId(2), 300);
        let weak = read(&world, PlayerId(1));
        assert_eq!(weak.weakness, 500);
        assert_eq!(weak.group, 100);
        let strong = read(&world, PlayerId(2));
        assert_eq!(strong.weakness, 0);
        assert_eq!(strong.group, 300);
        world.ledger.smooth.insert(PlayerId(1), 200);
        assert_eq!(read(&world, PlayerId(1)).weakness, 200);
    }

    #[test]
    fn friends_and_guild_mates_make_the_group() {
        let (mut world, settings) = realms(&["Lea", "Tom", "Nox"]);
        for seat in 1..=3 {
            world.ledger.smooth.insert(PlayerId(seat), 100);
        }
        assert_eq!(group_of(&world, PlayerId(1)), [PlayerId(1)]);
        let name = |player, other| crate::friends::Order::Name { player, other };
        world
            .apply(&settings, GameMs(0), &Command::Friends(name(PlayerId(1), PlayerId(2))))
            .unwrap();
        world
            .apply(&settings, GameMs(0), &Command::Friends(name(PlayerId(2), PlayerId(1))))
            .unwrap();
        assert_eq!(group_of(&world, PlayerId(1)), [PlayerId(1), PlayerId(2)]);
        assert_eq!(read(&world, PlayerId(1)).group, 200);
        assert_eq!(read(&world, PlayerId(3)).group, 100);
    }

    #[test]
    fn strength_counts_ore_mines_and_worlds() {
        let (mut world, settings) = realms(&["Lea"]);
        let moment = GameMs(0);
        let home = &world.players[&PlayerId(1)].home;
        let worlds = i64::try_from(world.universe.worlds_of(PlayerId(1)).count()).unwrap();
        let expected = home.ore
            + home.mines * settings.value(Param::DirectorMineStrength, moment)
            + worlds * settings.value(Param::DirectorWorldStrength, moment);
        assert_eq!(strength(&world, &settings, moment, PlayerId(1)), expected);
        assert!(worlds >= 1);
        world.players.get_mut(&PlayerId(1)).unwrap().home.ore += 7;
        assert_eq!(strength(&world, &settings, moment, PlayerId(1)), expected + 7);
        assert_eq!(strength(&world, &settings, moment, PlayerId(9)), 0);
    }

    #[test]
    fn smoothing_follows_the_strength_by_a_share_of_the_gap() {
        let (mut world, settings) = realms(&["Lea"]);
        let moment = GameMs(DAY);
        world.ledger.smooth.insert(PlayerId(1), 0);
        let actual = strength(&world, &settings, moment, PlayerId(1));
        smooth(&mut world, &settings, moment);
        assert_eq!(
            world.ledger.smooth[&PlayerId(1)],
            actual * settings.value(Param::DirectorSmoothing, moment) / PER_MILLE
        );
        world.ledger.smooth.clear();
        smooth(&mut world, &settings, moment);
        assert_eq!(world.ledger.smooth[&PlayerId(1)], actual);
    }

    #[test]
    fn at_most_major_per_day_strike_a_realm() {
        let (mut world, mut settings) = realms(&["Lea"]);
        always(&mut settings, Pace::Harsh);
        settings
            .change(Param::DirectorHarshRestMs, 0, GameMs(0), false)
            .unwrap();
        settings
            .change(Param::DirectorMajorPerDay, 1, GameMs(0), false)
            .unwrap();
        strike(&mut world, &settings, PlayerId(1), GameMs(DAY));
        world.ledger.day = 1;
        settle(&mut world, &settings, GameMs(DAY));
        assert_eq!(majors(&world, PlayerId(1)).len(), 1, "the day is full");
        world.ledger.day = 1;
        settings
            .change(Param::DirectorMajorPerDay, 2, GameMs(0), false)
            .unwrap();
        settle(&mut world, &settings, GameMs(DAY));
        assert_eq!(majors(&world, PlayerId(1)).len(), 2);
    }

    #[test]
    fn a_realm_that_joins_late_is_not_judged_for_the_days_before_it() {
        let mut world = World::default();
        let settings = Settings::defaults();
        world.advance(&settings, GameMs(30 * DAY));
        world
            .apply(&settings, GameMs(30 * DAY), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        assert_eq!(next_due(&world, &settings), Some(GameMs(31 * DAY)));
        world.ledger.day = 5;
        assert_eq!(next_due(&world, &settings), Some(GameMs(5 * DAY)));
    }

    #[test]
    fn the_threat_has_a_ceiling() {
        let settings = Settings::defaults();
        let top = settings.value(Param::DirectorThreatMax, GameMs(0));
        let huge = Inputs {
            weakness: 0,
            group: i64::MAX,
        };
        assert_eq!(threat(&settings, GameMs(0), huge), top);
        assert_eq!(read(&World::default(), PlayerId(1)).group, 0);
    }

    #[test]
    fn lowering_the_signal_of_the_trace_map_live_stops_no_rule() {
        let (mut world, mut settings) = realms(&["Lea"]);
        world.advance(&settings, GameMs(10 * DAY));
        assert!(world.intel.traces.appeared.is_none());
        settings
            .change(Param::SpurenSignalAfterMs, 5 * DAY, GameMs(10 * DAY), true)
            .unwrap();
        world.advance(&settings, GameMs(40 * DAY));
        assert_eq!(world.settled, GameMs(40 * DAY));
        assert!(
            world.ledger.day > 39,
            "the director judged every day: {}",
            world.ledger.day
        );
    }

    #[test]
    fn start_places_a_new_ledger_after_the_reached_day_and_only_then() {
        let (mut world, settings) = realms(&["Lea"]);
        world.ledger.day = 0;
        world.settled = GameMs(30 * DAY + DAY / 2);
        start(&mut world, &settings);
        assert_eq!(world.ledger.day, 31);
        world.settled = GameMs(60 * DAY);
        start(&mut world, &settings);
        assert_eq!(world.ledger.day, 31, "a started ledger stays");
        let mut empty = World {
            settled: GameMs(30 * DAY),
            ..World::default()
        };
        start(&mut empty, &settings);
        assert_eq!(empty.ledger.day, 0, "no realm, no start");
    }

    #[test]
    fn a_mean_of_zero_or_below_reads_no_weakness() {
        let (mut world, _) = realms(&["Lea", "Tom"]);
        world.ledger.smooth.insert(PlayerId(1), -5);
        world.ledger.smooth.insert(PlayerId(2), 5);
        assert_eq!(read(&world, PlayerId(1)).weakness, 0);
        world.ledger.smooth.insert(PlayerId(1), 0);
        world.ledger.smooth.insert(PlayerId(2), 0);
        assert_eq!(read(&world, PlayerId(1)).weakness, 0);
    }

    #[test]
    fn weakness_lowers_the_threat_by_its_per_mille_share_of_the_relief() {
        let mut settings = Settings::defaults();
        settings
            .change(Param::DirectorWeakRelief, 20, GameMs(0), false)
            .unwrap();
        let base = settings.value(Param::DirectorThreatBase, GameMs(0));
        let inputs = Inputs {
            weakness: 100,
            group: 0,
        };
        assert_eq!(threat(&settings, GameMs(0), inputs), base - 2);
    }

    #[test]
    fn the_roll_mixes_seed_day_and_seat_by_exclusive_or() {
        for number in 1..=64_u32 {
            let (seed, index, seat) = (0b1100_u64, 0b0110_i64, PlayerId(number));
            let mixed = Rng::new(seed ^ 0b0110).next_u64() ^ u64::from(number);
            let expected = i64::try_from(Rng::new(mixed).below(1000)).unwrap();
            assert_eq!(rolls(seed, index, seat), expected);
        }
        let draws: std::collections::BTreeSet<i64> = (1..=64_u32).map(|number| rolls(7, 3, PlayerId(number))).collect();
        assert!(draws.len() > 32, "seats get different rolls");
    }

    #[test]
    fn a_roll_equal_to_the_chance_does_not_strike() {
        let (mut world, mut settings) = realms(&["Lea"]);
        always(&mut settings, Pace::Harsh);
        let roll = rolls(world.ledger.seed, 1, PlayerId(1));
        settings.change(Pace::Harsh.chance(), roll, GameMs(0), false).unwrap();
        world.ledger.day = 1;
        settle(&mut world, &settings, GameMs(DAY));
        assert_eq!(majors(&world, PlayerId(1)).len(), 0);
        settings
            .change(Pace::Harsh.chance(), roll + 1, GameMs(0), false)
            .unwrap();
        world.ledger.day = 1;
        settle(&mut world, &settings, GameMs(DAY));
        assert_eq!(majors(&world, PlayerId(1)).len(), 1);
    }
}
