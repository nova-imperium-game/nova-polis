//! One round played by bots from start to end.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};
use polis_core::rng::Rng;
use polis_core::{Building, Command, Event, PlayerId, Refusal, System, World};

use crate::bots::Strategy;

/// How a round is played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct RunSpec {
    /// The rounds of a run.
    pub rounds: u32,
    /// The players of a round.
    pub players: u32,
    /// The steps of a game day; each bot acts once per step.
    pub steps_per_day: u32,
    /// The seed of the first round; round `n` uses `seed + n`.
    pub seed: u64,
}

/// What a round left behind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoundLog {
    /// Every event, in order.
    pub events: Vec<Event>,
    /// The strategy of each seat.
    pub strategies: BTreeMap<PlayerId, Strategy>,
    /// The score of each seat at the end of each day; empty while no score exists.
    pub daily_scores: Vec<BTreeMap<PlayerId, i64>>,
    /// The commands each system accepted.
    pub accepted: BTreeMap<System, u64>,
    /// The game time of the last step.
    pub last_moment: GameMs,
    /// The commands each system refused as not built.
    pub not_built: BTreeMap<System, u64>,
    /// The mines the bots built.
    pub mines_built: u64,
}

const DAY_MS: i64 = 86_400_000;

/// Plays one round with `spec.players` bots and the seed `seed`.
#[must_use]
pub fn play(spec: &RunSpec, seed: u64) -> RoundLog {
    let settings = Settings::defaults();
    let mut world = World::default();
    let mut random = Rng::new(seed);
    let mut record = RoundLog::default();
    let start = GameMs::default();
    for index in 0..spec.players {
        let strategy = Strategy::ALL[index as usize % Strategy::ALL.len()];
        let name = format!("Bot {}", index + 1);
        if let Ok(events) = world.apply(&settings, start, &Command::Join { name }) {
            for event in &events {
                if let polis_core::EventKind::Joined { player, .. } = event.kind {
                    record.strategies.insert(player, strategy);
                }
            }
            record.events.extend(events);
        }
    }
    let days = settings.value(Param::RoundLengthDays, start);
    let step_ms = DAY_MS / i64::from(spec.steps_per_day.max(1));
    for day_index in 0..days {
        for step in 0..i64::from(spec.steps_per_day) {
            let moment = GameMs(day_index * DAY_MS + step * step_ms);
            record.last_moment = moment;
            for (player, strategy) in record.strategies.clone() {
                let mine = Command::Build {
                    player,
                    building: Building::Mine,
                };
                if let Ok(events) = world.apply(&settings, moment, &mine) {
                    record.mines_built += 1;
                    record.events.extend(events);
                }
                let Some(command) = strategy.decide(&mut random, &world, &settings, moment, player) else {
                    continue;
                };
                let Some(system) = command.system() else { continue };
                match world.apply(&settings, moment, &command) {
                    Ok(events) => {
                        *record.accepted.entry(system).or_default() += 1;
                        record.events.extend(events);
                    }
                    Err(Refusal::NotBuilt(system)) => *record.not_built.entry(system).or_default() += 1,
                    Err(_) => {}
                }
            }
        }
        let scores: Option<BTreeMap<_, _>> = record
            .strategies
            .keys()
            .map(|player| world.score(*player).map(|score| (*player, score)))
            .collect();
        if let Some(scores) = scores {
            record.daily_scores.push(scores);
        }
    }
    record
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: RunSpec = RunSpec {
        rounds: 1,
        players: 10,
        steps_per_day: 2,
        seed: 1,
    };

    #[test]
    fn every_bot_takes_a_seat_with_a_strategy() {
        let log = play(&SPEC, 1);
        assert_eq!(log.strategies.len(), 10);
        assert_eq!(log.strategies[&PlayerId(1)], Strategy::Builder);
        assert_eq!(log.strategies[&PlayerId(6)], Strategy::Builder);
        assert_eq!(log.strategies[&PlayerId(5)], Strategy::Miner);
    }

    #[test]
    fn every_command_is_counted() {
        let log = play(&SPEC, 1);
        let total: u64 = log.accepted.values().chain(log.not_built.values()).sum();
        // a built system may offer a bot nothing to do in a step
        assert!(total <= 10 * 2 * 30 && total > 10 * 30, "{total}");
        assert!(log.daily_scores.is_empty(), "no score exists yet");
        assert_eq!(log.last_moment, GameMs(29 * 86_400_000 + 43_200_000));
        assert_eq!(
            log.accepted.keys().copied().collect::<Vec<_>>(),
            vec![System::Missions, System::Guilds]
        );
        assert!(log.accepted.values().all(|count| *count > 1));
        assert!(!log.not_built.contains_key(&System::Missions) && !log.not_built.contains_key(&System::Guilds));
        let guild_events = log
            .events
            .iter()
            .filter(|event| matches!(event.kind, polis_core::EventKind::Guild(_)))
            .count();
        assert_eq!(u64::try_from(guild_events).unwrap(), log.accepted[&System::Guilds]);
    }

    #[test]
    fn the_bots_build_mines_from_their_ore() {
        let log = play(&SPEC, 1);
        // every slot of every bot fills up within the round
        assert_eq!(log.mines_built, 10 * 10);
        let built = log
            .events
            .iter()
            .filter(|event| matches!(event.kind, polis_core::EventKind::Built { .. }))
            .count();
        assert_eq!(built, 100);
    }

    #[test]
    fn the_same_seed_plays_the_same_round() {
        assert_eq!(play(&SPEC, 9), play(&SPEC, 9));
    }
}
