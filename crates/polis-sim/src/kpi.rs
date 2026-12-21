//! The KPIs of a run, with their limits from `kpis.toml`. A KPI whose facts do
//! not exist yet fails with the reason, so it stays red until they do.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};
use polis_core::ground::{GroundEvent, Tactic};
use polis_core::{EventKind, PlayerId, System};

use crate::bots::Strategy;
use crate::round::{RoundLog, RunSpec, play, play_seated, play_with};

/// The file `kpis.toml`.
#[derive(Debug, serde::Deserialize)]
pub struct KpiFile {
    /// How the rounds are played.
    pub run: RunSpec,
    /// The KPIs by id.
    pub kpi: BTreeMap<String, KpiSpec>,
}

/// One KPI of `kpis.toml`.
#[derive(Debug, serde::Deserialize)]
pub struct KpiSpec {
    /// What it says, in German.
    pub title: String,
    /// Its limits by name.
    #[serde(flatten)]
    pub limits: BTreeMap<String, i64>,
}

/// The result of one KPI.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct KpiResult {
    /// The id, `sim:<name>` on the red list.
    pub id: String,
    /// What it says.
    pub title: String,
    /// Whether the run meets it.
    pub passed: bool,
    /// What was measured, or why nothing could be.
    pub detail: String,
}

/// Why a KPI could not be judged.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum KpiError {
    /// The file names no such limit.
    #[error("Grenze „{0}“ fehlt in kpis.toml")]
    MissingLimit(String),
    /// The facts behind the KPI do not exist yet.
    #[error("nicht messbar: {0}")]
    NotMeasurable(&'static str),
}

const PER_MILLE: i64 = 1000;
const PER_MILLE_COUNT: usize = 1000;
/// A median sits after half of the sorted values (the upper middle of an
/// even count).
pub(crate) const HALVES: usize = 1 + 1;

impl KpiSpec {
    fn limit(&self, name: &str) -> Result<i64, KpiError> {
        self.limits
            .get(name)
            .copied()
            .ok_or_else(|| KpiError::MissingLimit(name.to_owned()))
    }
}

/// Plays every round of a run; round `n` uses the seed `seed + n`.
#[must_use]
pub fn play_all(plan: &RunSpec) -> Vec<RoundLog> {
    (0..plan.rounds)
        .map(|round| play(plan, plan.seed + u64::from(round)))
        .collect()
}

/// Plays every round of a run with the loop bot at the table as well
/// (`sim:trade-loop-sink`); the seats of the other bots are the same.
#[must_use]
pub fn play_all_with_loopers(plan: &RunSpec) -> Vec<RoundLog> {
    (0..plan.rounds)
        .map(|round| play_seated(plan, plan.seed + u64::from(round), Strategy::WITH_LOOPER))
        .collect()
}

/// Plays the rounds of `file.run` and judges every KPI of the file.
#[must_use]
pub fn evaluate(file: &KpiFile) -> Vec<KpiResult> {
    let logs = play_all(&file.run);
    file.kpi
        .iter()
        .map(|(name, spec)| {
            let outcome = judge(name, spec, &file.run, &logs);
            let (passed, detail) = match outcome {
                Ok((passed, detail)) => (passed, detail),
                Err(error) => (false, error.to_string()),
            };
            KpiResult {
                id: format!("sim:{name}"),
                title: spec.title.clone(),
                passed,
                detail,
            }
        })
        .collect()
}

fn judge(name: &str, spec: &KpiSpec, plan: &RunSpec, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    match name {
        "determinism" => Ok(determinism(plan)),
        "systems-built" => Ok(systems_built(logs)),
        "no-runaway" => no_runaway(spec, logs),
        "catch-up" => catch_up(spec, logs),
        "no-dead-strategy" => no_dead_strategy(spec, logs),
        "ground-conquests" => ground_conquests(spec, logs),
        "ground-tactics" => ground_tactics(spec, logs),
        "uprisings" => uprisings(spec, logs),
        "intel-intercepts" => intel_intercepts(spec, logs),
        "belt-claims" => belt_claims(spec, logs),
        "trade-loop-sink" => trade_loop_sink(spec, &play_all_with_loopers(plan)),
        "richtquarz-concentration" => richtquarz_concentration(spec, &runs_of(spec, plan, logs)?),
        "sector-tick" => sector_tick(spec, plan),
        "sector-exceptions" => sector_exceptions(spec, plan),
        "standing-prices" => standing_prices(spec, logs),
        _ => Err(KpiError::NotMeasurable("unbekannte Kennzahl")),
    }
}

/// The uprisings of each round: Ordal's and those of the politics.
fn uprisings(spec: &KpiSpec, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    let per_round_min = spec.limit("per_round_min")?;
    let per_round_max = spec.limit("per_round_max")?;
    let zero_rounds_max = spec.limit("zero_rounds_max")?;
    let counts: Vec<i64> = logs.iter().map(|round| i64::from(round.uprisings)).collect();
    let zero = share(counts.iter().filter(|count| **count == 0).count(), counts.len());
    let total: i64 = counts.iter().sum();
    let rounds = i64::try_from(counts.len()).unwrap_or(i64::MAX).max(1);
    let mean = total * PER_MILLE / rounds;
    let passed = mean >= per_round_min * PER_MILLE && mean <= per_round_max * PER_MILLE && zero <= zero_rounds_max;
    Ok((
        passed,
        format!("{mean} ‰ Aufstände je Runde, {zero} ‰ der Runden ohne Aufstand"),
    ))
}

fn count_limit(spec: &KpiSpec, name: &str) -> Result<usize, KpiError> {
    usize::try_from(spec.limit(name)?).map_err(|_| KpiError::MissingLimit(name.to_owned()))
}

/// Kat/L-16: a game day of a realm of `worlds` worlds, nearly all in sectors
/// with a free hand, costs per world at most `per_world_ratio_max` ‰ of a
/// game day of a realm of `worlds_small` worlds, and at most `day_ms_max` ms
/// (the limit of `load:tick`), the median of `repeats` days each. Real time,
/// as in the load run: the repo has no count of work inside the rules.
fn sector_tick(spec: &KpiSpec, plan: &RunSpec) -> Result<(bool, String), KpiError> {
    let worlds = count_limit(spec, "worlds")?;
    let small = count_limit(spec, "worlds_small")?;
    let loose = count_limit(spec, "loose")?;
    let repeats = count_limit(spec, "repeats")?;
    let ratio_max = spec.limit("per_world_ratio_max")?;
    let day_ms_max = spec.limit("day_ms_max")?;
    let steps = i64::from(plan.steps_per_day);
    let unbuilt = KpiError::NotMeasurable("das Reich mit Sektoren ließ sich nicht gründen");
    let large_time = crate::realm_load::median_day_time(worlds, loose, steps, repeats).ok_or(unbuilt)?;
    let small_time = crate::realm_load::median_day_time(small, loose, steps, repeats)
        .ok_or(KpiError::NotMeasurable("das kleine Reich ließ sich nicht gründen"))?;
    let (passed, ratio) = tick_verdict(
        TickTimes {
            large: large_time,
            worlds,
            small: small_time,
            worlds_small: small,
        },
        ratio_max,
        day_ms_max,
    );
    Ok((
        passed,
        format!(
            "ein Spieltag: {worlds} Welten {} µs, {small} Welten {} µs; je Welt {ratio} ‰ des kleinen Reichs",
            micros(large_time),
            micros(small_time)
        ),
    ))
}

/// The measured game days of `sim:sector-tick`.
#[derive(Clone, Copy, Debug)]
struct TickTimes {
    /// The game day of the large realm.
    large: std::time::Duration,
    /// The worlds of the large realm.
    worlds: usize,
    /// The game day of the small realm.
    small: std::time::Duration,
    /// The worlds of the small realm.
    worlds_small: usize,
}

fn micros(time: std::time::Duration) -> i64 {
    i64::try_from(time.as_micros()).unwrap_or(i64::MAX)
}

/// The verdict of `sim:sector-tick` on measured times, without a clock:
/// whether the cost per world of the large realm stays within `ratio_max` ‰
/// of the small one and its day within `day_ms_max` ms, and that ratio.
fn tick_verdict(times: TickTimes, ratio_max: i64, day_ms_max: i64) -> (bool, i64) {
    let to_count = |count: usize| i64::try_from(count).unwrap_or(i64::MAX).max(1);
    let per_world_large = micros(times.large).saturating_mul(PER_MILLE) / to_count(times.worlds);
    let per_world_small = (micros(times.small).saturating_mul(PER_MILLE) / to_count(times.worlds_small)).max(1);
    let ratio = per_world_large.saturating_mul(PER_MILLE) / per_world_small;
    let day_ms = micros(times.large) / PER_MILLE;
    (ratio <= ratio_max && day_ms <= day_ms_max, ratio)
}

/// The verdict of `sim:sector-exceptions`: no world of a sector with a free
/// hand asks, and at most the `outside` worlds outside the sectors do.
fn exceptions_passed(in_free: usize, asking: usize, outside: usize) -> bool {
    in_free == 0 && asking <= outside
}

/// Kat/L-16: in a realm of `worlds` worlds whose worlds all fell under the
/// line of uprisings and raised their demands, the governors with a free hand
/// settle the demands of their sectors; after `days` game days no world of
/// such a sector asks the ruler, and the worlds that do are at most those
/// outside the sectors (`loose` and the seat): the exceptions.
fn sector_exceptions(spec: &KpiSpec, plan: &RunSpec) -> Result<(bool, String), KpiError> {
    let worlds = count_limit(spec, "worlds")?;
    let loose = count_limit(spec, "loose")?;
    let days = spec.limit("days")?;
    let unbuilt = KpiError::NotMeasurable("das Reich mit Sektoren ließ sich nicht gründen");
    let mut realm = crate::realm_load::found(worlds, loose).ok_or(unbuilt)?;
    let start = polis_config::GameMs::default();
    let line = realm.settings.value(polis_config::Param::PoliticsUprisingMood, start);
    realm.sink(start, line - 1);
    let refused = |_| KpiError::NotMeasurable("die Regeln verweigerten einen Befehl des Herrschers");
    realm.command(start, 0).map_err(refused)?;
    let raised = realm.asking();
    realm.free_hands(start).map_err(refused)?;
    realm
        .play_days(start, days, i64::from(plan.steps_per_day))
        .map_err(refused)?;
    let (in_free, all) = realm.asking();
    let outside = realm.loose.len() + 1;
    Ok((
        exceptions_passed(in_free, all, outside),
        format!(
            "{} Welten forderten vor der freien Hand; nach {days} Tagen fragen {all} Welten, davon {in_free} in Sektoren mit freier Hand (Ausnahmen höchstens {outside})",
            raised.1
        ),
    ))
}

/// Plays the further runs a KPI asks for with its limit `seeds`: run `k`
/// starts at `seed + k × rounds`, so no two runs share a round. The first run
/// is `logs`.
fn runs_of(spec: &KpiSpec, plan: &RunSpec, logs: &[RoundLog]) -> Result<Vec<Vec<RoundLog>>, KpiError> {
    let seeds = u64::try_from(spec.limit("seeds")?.max(1)).unwrap_or(1);
    let mut runs = vec![logs.to_vec()];
    for further in 1..seeds {
        runs.push(play_all(&RunSpec {
            seed: plan.seed + further * u64::from(plan.rounds),
            ..*plan
        }));
    }
    Ok(runs)
}

/// The longest run of days on which one holder had more than `share_max` of
/// all Richtquarz, over every round of one run; `None` without Richtquarz.
fn longest_reign(share_max: i64, logs: &[RoundLog]) -> Option<(i64, String)> {
    let mut longest: (i64, String) = (0, String::new());
    let mut measured = false;
    for round in logs {
        let mut runs: BTreeMap<&str, i64> = BTreeMap::new();
        for shares in &round.daily_quartz {
            measured |= !shares.is_empty();
            runs.retain(|holder, _| shares.get(*holder).is_some_and(|held| *held > share_max));
            for (holder, held) in shares {
                if *held > share_max {
                    let length = runs.entry(holder.as_str()).or_default();
                    *length += 1;
                    if *length > longest.0 {
                        longest = (*length, holder.clone());
                    }
                }
            }
        }
    }
    measured.then_some(longest)
}

/// The median over the runs of the longest reign above `share_max`. One run
/// alone swung between 1 and 7 days with the seed (O61, 2026-12-13): its
/// longest reign is one extreme round out of a hundred.
fn richtquarz_concentration(spec: &KpiSpec, runs: &[Vec<RoundLog>]) -> Result<(bool, String), KpiError> {
    let share_max = spec.limit("share_max")?;
    let days_max = spec.limit("days_max")?;
    let reigns: Vec<(i64, String)> = runs.iter().filter_map(|logs| longest_reign(share_max, logs)).collect();
    let mut sorted = reigns.clone();
    sorted.sort_by_key(|reign| reign.0);
    let Some(median) = sorted.get(sorted.len() / HALVES) else {
        return Err(KpiError::NotMeasurable("in keiner Runde gab es Richtquarz"));
    };
    let each: Vec<String> = reigns.iter().map(|reign| reign.0.to_string()).collect();
    Ok((
        median.0 <= days_max,
        format!(
            "längste Vorherrschaft im Median {} Tage ({}), je Lauf: {}",
            median.0,
            median.1,
            each.join(", ")
        ),
    ))
}

/// The longest reign of one run with the effect of the star kinds off and on
/// (`sky.stars_effect`), per seed.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct StarsRun {
    /// The seed of the run's first round.
    pub seed: u64,
    /// Days of the longest reign with the stars off, `None` without Richtquarz.
    pub stars_off: Option<i64>,
    /// The same with the stars on.
    pub stars_on: Option<i64>,
}

/// Plays `seeds` runs of `plan` (run `k` starts at `seed + k × rounds`) once
/// with the stars off and once on, over `threads` threads; the Richtquarz
/// KPI of the merge queue stays at its 5 runs, this is the wide measurement
/// of the daily run (#793).
///
/// # Errors
/// The switch refuses its value, or a thread of a run panicked.
pub fn stars_comparison(plan: &RunSpec, seeds: u64, share_max: i64, threads: usize) -> Result<Vec<StarsRun>, String> {
    let mut stars_on = Settings::defaults();
    stars_on
        .change(Param::SkyStarsEffect, 1, GameMs(0), false)
        .map_err(|error| format!("Schalter der Sterne: {error:?}"))?;
    let stars_off = Settings::defaults();
    let next = std::sync::atomic::AtomicU64::new(0);
    let runs: Result<Vec<Vec<StarsRun>>, String> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads.max(1))
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if index >= seeds {
                            return done;
                        }
                        let start = plan.seed + index * u64::from(plan.rounds);
                        let reign = |settings: &Settings| {
                            let logs: Vec<RoundLog> = (0..plan.rounds)
                                .map(|round| play_with(plan, start + u64::from(round), Strategy::ALL, settings))
                                .collect();
                            longest_reign(share_max, &logs).map(|(days, _)| days)
                        };
                        done.push(StarsRun {
                            seed: start,
                            stars_off: reign(&stars_off),
                            stars_on: reign(&stars_on),
                        });
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().map_err(|_| "ein Lauf ist abgestürzt".to_owned()))
            .collect()
    });
    let mut runs: Vec<StarsRun> = runs?.into_iter().flatten().collect();
    runs.sort_by_key(|result| result.seed);
    Ok(runs)
}

/// The median of the days of one side; `None` when no run had Richtquarz.
#[must_use]
pub fn median_days(days: &[Option<i64>]) -> Option<i64> {
    let mut sorted: Vec<i64> = days.iter().flatten().copied().collect();
    sorted.sort_unstable();
    sorted.get(sorted.len() / HALVES).copied()
}

fn determinism(plan: &RunSpec) -> (bool, String) {
    let same = play(plan, plan.seed) == play(plan, plan.seed);
    (
        same,
        if same {
            "zwei Läufe gleich".to_owned()
        } else {
            "zwei Läufe verschieden".to_owned()
        },
    )
}

fn systems_built(logs: &[RoundLog]) -> (bool, String) {
    let missing: Vec<&System> = System::ALL
        .iter()
        .filter(|system| {
            logs.iter()
                .all(|round| round.accepted.get(system).copied().unwrap_or_default() == 0)
        })
        .collect();
    (missing.is_empty(), format!("ohne angenommenen Befehl: {missing:?}"))
}

fn intel_intercepts(spec: &KpiSpec, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    let (share_min, share_max) = (spec.limit("share_min")?, spec.limit("share_max")?);
    let caught: u64 = logs.iter().map(|round| round.intel_caught).sum();
    let through: u64 = logs.iter().map(|round| round.intel_through_guard).sum();
    if caught + through == 0 {
        return Err(KpiError::NotMeasurable("kein Späher erreichte eine bewachte Welt"));
    }
    let measured = share(
        usize::try_from(caught).unwrap_or(usize::MAX),
        usize::try_from(caught + through).unwrap_or(usize::MAX),
    );
    Ok((
        (share_min..=share_max).contains(&measured),
        format!("{measured} ‰ abgefangen ({caught} von {})", caught + through),
    ))
}

/// The rounds in which every loop bot got back less than it put into its
/// round trips (G14): a loop of trade must not pay.
fn trade_loop_sink(spec: &KpiSpec, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    let rounds_min = spec.limit("rounds_min")?;
    let played: Vec<&RoundLog> = logs
        .iter()
        .filter(|round| round.loop_ledgers.values().any(|ledger| ledger.staked > 0))
        .collect();
    if played.is_empty() {
        return Err(KpiError::NotMeasurable("kein Schleifenhändler spielte eine Runde"));
    }
    let sunk = played
        .iter()
        .filter(|round| {
            round
                .loop_ledgers
                .values()
                .filter(|ledger| ledger.staked > 0)
                .all(|ledger| ledger.returned < ledger.staked && ledger.unseen == 0)
        })
        .count();
    let staked: i64 = played
        .iter()
        .flat_map(|round| round.loop_ledgers.values())
        .map(|ledger| ledger.staked)
        .sum();
    let returned: i64 = played
        .iter()
        .flat_map(|round| round.loop_ledgers.values())
        .map(|ledger| ledger.returned)
        .sum();
    let measured = share(sunk, played.len());
    Ok((
        measured >= rounds_min,
        format!("{measured} ‰ der Runden mit Verlust der Schleifen ({returned} von {staked} Adamant zurück)"),
    ))
}

/// A standing mechanic keeps its weight: what an Abwehr costs against the
/// Adamant in store on the last day, against the first day, the median of
/// the rounds (#167).
fn standing_prices(spec: &KpiSpec, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    let (keep_min, keep_max) = (spec.limit("keep_min")?, spec.limit("keep_max")?);
    let mut kept: Vec<i64> = logs
        .iter()
        .filter_map(|round| {
            let first = *round.daily_guard_weight.first()?;
            let last = *round.daily_guard_weight.last()?;
            (first > 0).then(|| last.saturating_mul(PER_MILLE) / first)
        })
        .collect();
    if kept.is_empty() {
        return Err(KpiError::NotMeasurable("kein Reich mit Adamant im Lager"));
    }
    kept.sort_unstable();
    let median = kept[kept.len() / HALVES];
    Ok((
        (keep_min..=keep_max).contains(&median),
        format!("die Abwehr wiegt am Ende {median} ‰ ihres Gewichts vom ersten Tag (Median der Runden)"),
    ))
}

fn final_scores(logs: &[RoundLog]) -> Result<Vec<&BTreeMap<PlayerId, i64>>, KpiError> {
    logs.iter()
        .map(|round| {
            round
                .daily_scores
                .last()
                .ok_or(KpiError::NotMeasurable("die Regeln kennen noch keine Punkte"))
        })
        .collect()
}

fn ranked(scores: &BTreeMap<PlayerId, i64>) -> Vec<(PlayerId, i64)> {
    let mut list: Vec<(PlayerId, i64)> = scores.iter().map(|(player, score)| (*player, *score)).collect();
    list.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    list
}

fn share(count: usize, total: usize) -> i64 {
    let count = i64::try_from(count).unwrap_or(i64::MAX);
    let total = i64::try_from(total).unwrap_or(i64::MAX).max(1);
    count * PER_MILLE / total
}

fn no_runaway(spec: &KpiSpec, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    let ratio_max = spec.limit("leader_ratio_max")?;
    let rounds_min = spec.limit("rounds_min")?;
    let finals = final_scores(logs)?;
    let fair = finals
        .iter()
        .filter(|scores| match ranked(scores).as_slice() {
            [first, second, ..] => first.1 * PER_MILLE <= second.1 * ratio_max,
            _ => true,
        })
        .count();
    let measured = share(fair, finals.len());
    Ok((
        measured >= rounds_min,
        format!("{measured} ‰ der Runden ohne Durchmarsch"),
    ))
}

fn catch_up(spec: &KpiSpec, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    let day_index = usize::try_from(spec.limit("day")?).unwrap_or_default();
    let rounds_min = spec.limit("rounds_min")?;
    let bottom_share = usize::try_from(spec.limit("bottom_share")?).unwrap_or_default();
    let top_share = usize::try_from(spec.limit("top_share")?).unwrap_or_default();
    let mut caught = 0;
    for round in logs {
        let (Some(early), Some(last)) = (round.daily_scores.get(day_index), round.daily_scores.last()) else {
            return Err(KpiError::NotMeasurable("die Regeln kennen noch keine Punkte"));
        };
        let early = ranked(early);
        let last = ranked(last);
        let bottom_count = early.len() * bottom_share / PER_MILLE_COUNT;
        let bottom: Vec<PlayerId> = early.iter().rev().take(bottom_count).map(|entry| entry.0).collect();
        let upper: Vec<PlayerId> = last
            .iter()
            .take(last.len() * top_share / PER_MILLE_COUNT)
            .map(|entry| entry.0)
            .collect();
        if bottom.iter().any(|player| upper.contains(player)) {
            caught += 1;
        }
    }
    let measured = share(caught, logs.len());
    Ok((measured >= rounds_min, format!("{measured} ‰ der Runden mit Aufholer")))
}

fn no_dead_strategy(spec: &KpiSpec, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    let wins_min = spec.limit("wins_min")?;
    let finals = final_scores(logs)?;
    let mut wins: BTreeMap<Strategy, usize> = BTreeMap::new();
    for (round, scores) in logs.iter().zip(&finals) {
        if let Some((winner, _)) = ranked(scores).first()
            && let Some(strategy) = round.strategies.get(winner)
        {
            *wins.entry(*strategy).or_default() += 1;
        }
    }
    let weakest = Strategy::ALL
        .iter()
        .map(|strategy| {
            (
                *strategy,
                share(wins.get(strategy).copied().unwrap_or_default(), finals.len()),
            )
        })
        .min_by_key(|entry| entry.1);
    Ok(match weakest {
        Some((strategy, measured)) => (
            measured >= wins_min,
            format!("schwächste: {strategy:?} mit {measured} ‰"),
        ),
        None => (false, "keine Strategie".to_owned()),
    })
}

fn ground_conquests(spec: &KpiSpec, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    let rounds_min = spec.limit("rounds_min")?;
    let taken = logs
        .iter()
        .filter(|round| {
            round
                .events
                .iter()
                .any(|event| matches!(event.kind, EventKind::Ground(GroundEvent::WorldTaken { .. })))
        })
        .count();
    let measured = share(taken, logs.len());
    Ok((measured >= rounds_min, format!("{measured} ‰ der Runden mit Eroberung")))
}

/// The rounds in which a bot claimed an asteroid belt with its
/// Bergungsschiff (belts part 2, §12, E/v3-politics/6).
fn belt_claims(spec: &KpiSpec, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    let rounds_min = spec.limit("rounds_min")?;
    let claimed = logs
        .iter()
        .filter(|round| {
            round
                .events
                .iter()
                .any(|event| matches!(event.kind, EventKind::BeltClaimed { .. }))
        })
        .count();
    let measured = share(claimed, logs.len());
    Ok((
        measured >= rounds_min,
        format!("{measured} ‰ der Runden mit Gürtelanspruch"),
    ))
}

fn ground_tactics(spec: &KpiSpec, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    let (wins_min, wins_max) = (spec.limit("wins_min")?, spec.limit("wins_max")?);
    let battles_min = usize::try_from(spec.limit("battles_min")?).unwrap_or(usize::MAX);
    let mut tally: BTreeMap<Tactic, (usize, usize)> = BTreeMap::new();
    for event in logs.iter().flat_map(|round| &round.events) {
        if let EventKind::Ground(GroundEvent::BattleFought {
            tactic, attacker_won, ..
        }) = &event.kind
        {
            let entry = tally.entry(*tactic).or_default();
            entry.0 += 1;
            entry.1 += usize::from(*attacker_won);
        }
    }
    let mut parts = Vec::new();
    let mut passed = true;
    for tactic in Tactic::ALL {
        let (battles, wins) = tally.get(tactic).copied().unwrap_or_default();
        let measured = share(wins, battles);
        passed &= battles >= battles_min && (wins_min..=wins_max).contains(&measured);
        parts.push(format!("{}: {measured} ‰ von {battles}", tactic.label()));
    }
    Ok((passed, parts.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(rounds: u32) -> KpiFile {
        toml::from_str(&format!(
            "[run]\nrounds = {rounds}\nplayers = 5\nsteps_per_day = 1\nseed = 1\n{}",
            "[kpi.determinism]\ntitle = \"D\"\n[kpi.systems-built]\ntitle = \"S\"\n[kpi.no-runaway]\ntitle = \"R\"\nleader_ratio_max = 1500\nrounds_min = 800\n[kpi.uprisings]\ntitle = \"U\"\n[kpi.catch-up]\ntitle = \"C\"\n[kpi.no-dead-strategy]\ntitle = \"N\"\n"
        ))
        .unwrap()
    }

    fn result<'a>(results: &'a [KpiResult], id: &str) -> &'a KpiResult {
        results.iter().find(|result| result.id == id).unwrap()
    }

    #[test]
    fn the_shipped_file_reads() {
        let file: KpiFile = toml::from_str(include_str!("../kpis.toml")).unwrap();
        assert!(file.run.rounds > 0);
        assert!(file.kpi.contains_key("no-runaway"));
    }

    #[test]
    fn intercepts_are_measured_against_their_limits() {
        let spec: KpiSpec = toml::from_str("title = \"I\"\nshare_min = 200\nshare_max = 500").unwrap();
        let round = |caught, through| RoundLog {
            intel_caught: caught,
            intel_through_guard: through,
            ..RoundLog::default()
        };
        assert_eq!(
            intel_intercepts(&spec, &[round(1, 2)]).unwrap(),
            (true, "333 ‰ abgefangen (1 von 3)".to_owned())
        );
        assert!(!intel_intercepts(&spec, &[round(0, 5)]).unwrap().0);
        assert!(!intel_intercepts(&spec, &[round(3, 1)]).unwrap().0);
        assert!(intel_intercepts(&spec, &[round(0, 0)]).is_err());
        let partial: KpiSpec = toml::from_str("title = \"I\"").unwrap();
        assert!(intel_intercepts(&partial, &[round(1, 1)]).is_err());
    }

    #[test]
    fn today_only_determinism_holds() {
        let results = evaluate(&file(2));
        assert!(result(&results, "sim:determinism").passed);
        let built = result(&results, "sim:systems-built");
        assert!(!built.passed);
        assert!(built.detail.contains("Energy"));
        assert!(!built.detail.contains("Fleets"));
        assert!(!built.detail.contains("Trade"));
        let runaway = result(&results, "sim:no-runaway");
        assert!(!runaway.passed);
        assert_eq!(runaway.detail, "nicht messbar: die Regeln kennen noch keine Punkte");
        assert!(!result(&results, "sim:uprisings").passed);
        assert!(!result(&results, "sim:catch-up").passed);
        assert!(!result(&results, "sim:no-dead-strategy").passed);
    }

    #[test]
    fn every_round_has_its_own_seed() {
        let plan = file(3).run;
        let logs = play_all(&plan);
        assert_eq!(logs.len(), 3);
        for (round, log) in logs.iter().enumerate() {
            assert_eq!(*log, play(&plan, plan.seed + u64::try_from(round).unwrap()));
        }
        assert_ne!(logs[1], logs[2]);
    }

    #[test]
    fn every_kpi_of_the_shipped_file_says_why_it_is_red() {
        let mut shipped: KpiFile = toml::from_str(include_str!("../kpis.toml")).unwrap();
        shipped.run.rounds = 2;
        shipped.run.players = 5;
        shipped.run.steps_per_day = 1;
        let results = evaluate(&shipped);
        // real time: only its form is fixed
        let tick = result(&results, "sim:sector-tick");
        assert!(tick.detail.starts_with("ein Spieltag: 300 Welten "), "{}", tick.detail);
        let details: Vec<(String, bool, String)> = results
            .into_iter()
            .filter(|result| result.id != "sim:sector-tick")
            .map(|result| (result.id, result.passed, result.detail))
            .collect();
        let points = "nicht messbar: die Regeln kennen noch keine Punkte";
        let expected = [
            ("sim:belt-claims", true, "1000 ‰ der Runden mit Gürtelanspruch"),
            ("sim:catch-up", false, points),
            ("sim:determinism", true, "zwei Läufe gleich"),
            ("sim:ground-conquests", false, "0 ‰ der Runden mit Eroberung"),
            (
                "sim:ground-tactics",
                false,
                "Sturmangriff: 0 ‰ von 0, Flankieren: 0 ‰ von 0, Defensiv halten: 0 ‰ von 0, Auf Reichweite: 0 ‰ von 0",
            ),
            (
                "sim:intel-intercepts",
                false,
                "nicht messbar: kein Späher erreichte eine bewachte Welt",
            ),
            ("sim:no-dead-strategy", false, points),
            ("sim:no-runaway", false, points),
            (
                "sim:richtquarz-concentration",
                false,
                "längste Vorherrschaft im Median 23 Tage (Reich 5), je Lauf: 11, 18, 25, 24, 23",
            ),
            (
                "sim:sector-exceptions",
                true,
                "299 Welten forderten vor der freien Hand; nach 3 Tagen fragen 3 Welten, davon 0 in Sektoren mit freier Hand (Ausnahmen höchstens 4)",
            ),
            (
                "sim:standing-prices",
                false,
                "die Abwehr wiegt am Ende 560 ‰ ihres Gewichts vom ersten Tag (Median der Runden)",
            ),
            ("sim:systems-built", false, "ohne angenommenen Befehl: [Energy]"),
            (
                "sim:trade-loop-sink",
                false,
                "nicht messbar: kein Schleifenhändler spielte eine Runde",
            ),
            (
                "sim:uprisings",
                false,
                "0 ‰ Aufstände je Runde, 1000 ‰ der Runden ohne Aufstand",
            ),
        ];
        let expected: Vec<(String, bool, String)> = expected
            .iter()
            .map(|(id, passed, detail)| ((*id).to_owned(), *passed, (*detail).to_owned()))
            .collect();
        assert_eq!(details, expected);
    }

    /// Red (belts part 2): the bots of a short run claim asteroid belts with
    /// a Bergungsschiff, so the KPI `belt-claims` has something to count.
    #[test]
    fn bots_with_a_salvage_ship_claim_belts() {
        let mut shipped: KpiFile = toml::from_str(include_str!("../kpis.toml")).unwrap();
        shipped.run.rounds = 2;
        shipped.run.players = 5;
        shipped.run.steps_per_day = 1;
        let logs = play_all(&shipped.run);
        let claims = logs
            .iter()
            .flat_map(|round| &round.events)
            .filter(|event| matches!(event.kind, EventKind::BeltClaimed { .. }))
            .count();
        assert!(claims > 0, "no bot claimed a belt in {} rounds", logs.len());
        let spec = &shipped.kpi["belt-claims"];
        assert!(belt_claims(spec, &logs).is_ok());
    }

    #[test]
    fn belt_claims_count_the_rounds_with_a_claim() {
        let spec: KpiSpec = toml::from_str("title = \"B\"\nrounds_min = 500").unwrap();
        let claimed = polis_core::Event {
            seq: 1,
            happened: polis_core::GameMs(0),
            settings_version: 0,
            kind: EventKind::BeltClaimed {
                player: PlayerId(1),
                system: polis_core::SystemRef { galaxy: 1, system: 1 },
            },
        };
        let with = RoundLog {
            events: vec![claimed],
            ..RoundLog::default()
        };
        assert_eq!(
            belt_claims(&spec, &[with.clone(), RoundLog::default()]).unwrap(),
            (true, "500 ‰ der Runden mit Gürtelanspruch".to_owned())
        );
        assert!(
            !belt_claims(&spec, &[with, RoundLog::default(), RoundLog::default()])
                .unwrap()
                .0
        );
        let partial: KpiSpec = toml::from_str("title = \"B\"").unwrap();
        assert!(belt_claims(&partial, &[]).is_err());
    }

    #[test]
    fn a_loop_must_lose_in_every_round() {
        use crate::round::LoopLedger;
        let limits = spec(&[("rounds_min", 1000)]);
        let round = |ledgers: &[(i64, i64)]| RoundLog {
            loop_ledgers: ledgers
                .iter()
                .enumerate()
                .map(|(index, (staked, returned))| {
                    (
                        PlayerId(u32::try_from(index).unwrap() + 1),
                        LoopLedger {
                            staked: *staked,
                            returned: *returned,
                            unseen: 0,
                        },
                    )
                })
                .collect(),
            ..RoundLog::default()
        };
        assert_eq!(
            trade_loop_sink(&limits, &[round(&[(3000, 2474)]), round(&[(3000, 2999), (100, 90)])]),
            Ok((
                true,
                "1000 ‰ der Runden mit Verlust der Schleifen (5563 von 6100 Adamant zurück)".to_owned()
            ))
        );
        assert!(
            !trade_loop_sink(&limits, &[round(&[(3000, 2474)]), round(&[(3000, 3000)])])
                .unwrap()
                .0,
            "breaking even is no loss"
        );
        assert!(
            !trade_loop_sink(&limits, &[round(&[(3000, 2474), (3000, 3042)])])
                .unwrap()
                .0,
            "one winning loop bot spoils the round"
        );
        assert!(
            trade_loop_sink(&limits, &[round(&[(3000, 2474), (0, 0)])]).unwrap().0,
            "a loop bot that never staked does not spoil the round"
        );
        let mut unseen = round(&[(3000, 2474)]);
        unseen.loop_ledgers.values_mut().for_each(|ledger| ledger.unseen = 1);
        assert!(
            !trade_loop_sink(&limits, &[unseen]).unwrap().0,
            "a homecoming the bot did not see proves no loss"
        );
        let half = spec(&[("rounds_min", 500)]);
        assert!(
            trade_loop_sink(&half, &[round(&[(10, 9)]), round(&[(10, 11)]), round(&[])])
                .unwrap()
                .0
        );
        assert_eq!(
            trade_loop_sink(&limits, &[round(&[]), round(&[(0, 0)])]),
            Err(KpiError::NotMeasurable("kein Schleifenhändler spielte eine Runde"))
        );
        assert_eq!(
            trade_loop_sink(&spec(&[]), &[round(&[(10, 9)])]),
            Err(KpiError::MissingLimit("rounds_min".to_owned()))
        );
    }

    #[test]
    fn an_unknown_kpi_is_red() {
        let spec = KpiSpec {
            title: "x".to_owned(),
            limits: BTreeMap::new(),
        };
        let plan = file(1).run;
        assert_eq!(
            judge("no-such-kpi", &spec, &plan, &[]),
            Err(KpiError::NotMeasurable("unbekannte Kennzahl"))
        );
    }

    #[test]
    fn a_missing_limit_fails_by_name() {
        let spec = KpiSpec {
            title: "x".to_owned(),
            limits: BTreeMap::new(),
        };
        assert_eq!(spec.limit("day"), Err(KpiError::MissingLimit("day".to_owned())));
    }

    fn scores(values: &[i64]) -> BTreeMap<PlayerId, i64> {
        values
            .iter()
            .enumerate()
            .map(|(index, score)| (PlayerId(u32::try_from(index).unwrap() + 1), *score))
            .collect()
    }

    fn log_with(days: Vec<BTreeMap<PlayerId, i64>>) -> RoundLog {
        let strategies = days[0]
            .keys()
            .zip(Strategy::ALL.iter().cycle())
            .map(|(player, strategy)| (*player, *strategy))
            .collect();
        RoundLog {
            daily_scores: days,
            strategies,
            ..RoundLog::default()
        }
    }

    fn spec(limits: &[(&str, i64)]) -> KpiSpec {
        KpiSpec {
            title: "x".to_owned(),
            limits: limits
                .iter()
                .map(|(name, value)| ((*name).to_owned(), *value))
                .collect(),
        }
    }

    fn times(large_us: u64, worlds: usize, small_us: u64, worlds_small: usize) -> TickTimes {
        TickTimes {
            large: std::time::Duration::from_micros(large_us),
            worlds,
            small: std::time::Duration::from_micros(small_us),
            worlds_small,
        }
    }

    #[test]
    fn the_tick_compares_the_cost_per_world() {
        // 3500 µs for 350 worlds and 300 µs for 30 worlds: 10 µs a world each.
        let even = times(3500, 350, 300, 30);
        assert_eq!(tick_verdict(even, 1000, 3), (true, 1000));
        assert_eq!(tick_verdict(even, 999, 3), (false, 1000));
        assert_eq!(tick_verdict(even, 1000, 2), (false, 1000));
        assert_eq!(tick_verdict(even, 999, 2), (false, 1000));
        // twice the cost a world in the large realm
        assert_eq!(tick_verdict(times(7000, 350, 300, 30), 2000, 7), (true, 2000));
        // the small realm cheaper a world: 5 µs
        assert_eq!(tick_verdict(times(3500, 350, 150, 30), 2000, 3), (true, 2000));
        // the day counts whole ms of the large realm
        assert!(tick_verdict(times(3999, 350, 300, 30), 2000, 3).0);
        assert!(!tick_verdict(times(4000, 350, 300, 30), 2000, 3).0);
    }

    #[test]
    fn a_tick_too_short_to_measure_divides_by_one() {
        assert_eq!(tick_verdict(times(1, 1, 0, 1), i64::MAX, 0), (true, 1_000_000));
        assert_eq!(tick_verdict(times(1, 0, 0, 0), i64::MAX, 0), (true, 1_000_000));
    }

    #[test]
    fn only_the_worlds_outside_the_sectors_may_ask() {
        assert!(exceptions_passed(0, 4, 4));
        assert!(exceptions_passed(0, 0, 4));
        assert!(!exceptions_passed(0, 5, 4));
        assert!(!exceptions_passed(1, 1, 4));
    }

    #[test]
    fn runaway_compares_the_first_two() {
        let limits = spec(&[("leader_ratio_max", 1500), ("rounds_min", 500)]);
        let fair = log_with(vec![scores(&[150, 100, 1])]);
        let runaway = log_with(vec![scores(&[151, 100, 1])]);
        assert_eq!(
            no_runaway(&limits, std::slice::from_ref(&fair)).unwrap(),
            (true, "1000 ‰ der Runden ohne Durchmarsch".to_owned())
        );
        assert!(!no_runaway(&limits, std::slice::from_ref(&runaway)).unwrap().0);
        assert_eq!(
            no_runaway(&limits, &[fair, runaway]).unwrap(),
            (true, "500 ‰ der Runden ohne Durchmarsch".to_owned())
        );
    }

    #[test]
    fn catch_up_finds_a_climber() {
        let limits = spec(&[
            ("day", 0),
            ("rounds_min", 1000),
            ("bottom_share", 250),
            ("top_share", 500),
        ]);
        let climber = log_with(vec![scores(&[4, 3, 2, 1]), scores(&[1, 2, 3, 9])]);
        let stuck = log_with(vec![scores(&[4, 3, 2, 1]), scores(&[4, 3, 2, 1])]);
        assert!(catch_up(&limits, &[climber]).unwrap().0);
        assert!(!catch_up(&limits, &[stuck]).unwrap().0);
    }

    fn battle(tactic: Tactic, attacker_won: bool) -> polis_core::Event {
        polis_core::Event {
            seq: 1,
            happened: polis_config::GameMs(0),
            settings_version: 0,
            kind: EventKind::Ground(GroundEvent::BattleFought {
                world: "1:1:1".parse().unwrap(),
                attacker: polis_core::ground::ArmyId(1),
                defender: polis_core::ground::ArmyId(2),
                tactic,
                answer: Tactic::Hold,
                support: None,
                attacker_won,
                rounds: 1,
                attacker_lost: 0,
                defender_lost: 0,
            }),
        }
    }

    #[test]
    fn every_tactic_must_win_sometimes_and_lose_sometimes() {
        let limits = spec(&[("wins_min", 400), ("wins_max", 600), ("battles_min", 2)]);
        let mut events = Vec::new();
        for tactic in Tactic::ALL {
            events.push(battle(*tactic, true));
            events.push(battle(*tactic, false));
        }
        let even = RoundLog {
            events: events.clone(),
            ..RoundLog::default()
        };
        let (passed, detail) = ground_tactics(&limits, std::slice::from_ref(&even)).unwrap();
        assert!(passed, "{detail}");
        assert!(detail.starts_with("Sturmangriff: 500 ‰ von 2, "));
        events.push(battle(Tactic::Range, true));
        let lopsided = RoundLog {
            events,
            ..RoundLog::default()
        };
        assert!(!ground_tactics(&limits, &[lopsided]).unwrap().0, "range wins 667 ‰");
        let few = spec(&[("wins_min", 400), ("wins_max", 600), ("battles_min", 3)]);
        assert!(!ground_tactics(&few, &[even]).unwrap().0, "too few battles say nothing");
        let low = spec(&[("wins_min", 501), ("wins_max", 600), ("battles_min", 1)]);
        let mut events = Vec::new();
        for tactic in Tactic::ALL {
            events.push(battle(*tactic, true));
            events.push(battle(*tactic, false));
        }
        assert!(
            !ground_tactics(
                &low,
                &[RoundLog {
                    events,
                    ..RoundLog::default()
                }]
            )
            .unwrap()
            .0
        );
    }

    #[test]
    fn a_round_with_a_conquest_counts() {
        let limits = spec(&[("rounds_min", 500)]);
        let taken = polis_core::Event {
            seq: 1,
            happened: polis_config::GameMs(0),
            settings_version: 0,
            kind: EventKind::Ground(GroundEvent::WorldTaken {
                player: PlayerId(1),
                world: "1:1:1".parse().unwrap(),
                from: None,
            }),
        };
        let war = RoundLog {
            events: vec![battle(Tactic::Hold, true), taken],
            ..RoundLog::default()
        };
        let peace = RoundLog {
            events: vec![battle(Tactic::Hold, true)],
            ..RoundLog::default()
        };
        assert_eq!(
            ground_conquests(&limits, &[war.clone(), peace.clone()]).unwrap(),
            (true, "500 ‰ der Runden mit Eroberung".to_owned())
        );
        assert!(!ground_conquests(&limits, &[war, peace.clone(), peace]).unwrap().0);
    }

    #[test]
    fn a_strategy_without_wins_is_dead() {
        let limits = spec(&[("wins_min", 1)]);
        let rounds: Vec<RoundLog> = (0..5).map(|_| log_with(vec![scores(&[9, 1, 1, 1, 1])])).collect();
        let (passed, detail) = no_dead_strategy(&limits, &rounds).unwrap();
        assert!(!passed);
        assert_eq!(detail, "schwächste: Trader mit 0 ‰");
    }

    fn quartz_round(days: &[&[(&str, i64)]]) -> RoundLog {
        RoundLog {
            daily_quartz: days
                .iter()
                .map(|day| day.iter().map(|(holder, held)| ((*holder).to_owned(), *held)).collect())
                .collect(),
            ..RoundLog::default()
        }
    }

    #[test]
    fn richtquarz_concentration_counts_the_longest_run_above_the_share() {
        let limits = spec(&[("share_max", 400), ("days_max", 2)]);
        let round = quartz_round(&[
            &[("A", 500), ("B", 500)],
            &[("A", 401), ("B", 599)],
            &[("A", 400), ("B", 600)],
            &[("A", 900)],
            &[("A", 900)],
        ]);
        let once = |round: RoundLog| vec![vec![round]];
        assert_eq!(
            richtquarz_concentration(&limits, &once(round.clone())),
            Ok((
                false,
                "längste Vorherrschaft im Median 3 Tage (B), je Lauf: 3".to_owned()
            ))
        );
        let tie = quartz_round(&[&[("A", 500)], &[("A", 500)], &[("B", 500)], &[("B", 500)]]);
        assert_eq!(
            richtquarz_concentration(&limits, &once(tie)),
            Ok((
                true,
                "längste Vorherrschaft im Median 2 Tage (A), je Lauf: 2".to_owned()
            )),
            "the first of equal runs is named"
        );
        let level = quartz_round(&[&[("A", 400)], &[("A", 400)], &[("A", 400)], &[("A", 401)]]);
        assert_eq!(
            richtquarz_concentration(&limits, &once(level)),
            Ok((
                true,
                "längste Vorherrschaft im Median 1 Tage (A), je Lauf: 1".to_owned()
            )),
            "exactly the share is not above it"
        );
        let short = quartz_round(&[&[("A", 900)], &[("A", 900)], &[("B", 900)]]);
        assert_eq!(
            richtquarz_concentration(&limits, &once(short)),
            Ok((
                true,
                "längste Vorherrschaft im Median 2 Tage (A), je Lauf: 2".to_owned()
            ))
        );
        assert_eq!(
            richtquarz_concentration(&limits, &once(quartz_round(&[&[]]))),
            Err(KpiError::NotMeasurable("in keiner Runde gab es Richtquarz"))
        );
        assert_eq!(
            richtquarz_concentration(&spec(&[("share_max", 400)]), &once(round)),
            Err(KpiError::MissingLimit("days_max".to_owned()))
        );
    }

    #[test]
    fn richtquarz_concentration_takes_the_median_of_the_runs() {
        let limits = spec(&[("share_max", 400), ("days_max", 2)]);
        let reign = |holder: &str, days: usize| {
            let day: &[(&str, i64)] = &[(holder, 900)];
            vec![quartz_round(&vec![day; days])]
        };
        let runs = vec![
            reign("A", 7),
            reign("B", 1),
            reign("C", 2),
            reign("D", 3),
            reign("E", 2),
        ];
        assert_eq!(
            richtquarz_concentration(&limits, &runs),
            Ok((
                true,
                "längste Vorherrschaft im Median 2 Tage (E), je Lauf: 7, 1, 2, 3, 2".to_owned()
            ))
        );
        let worse = vec![reign("A", 7), reign("B", 3), reign("C", 3), reign("D", 1)];
        assert_eq!(
            richtquarz_concentration(&limits, &worse),
            Ok((
                false,
                "längste Vorherrschaft im Median 3 Tage (C), je Lauf: 7, 3, 3, 1".to_owned()
            )),
            "an even count takes the upper middle"
        );
        let quiet = vec![vec![quartz_round(&[&[]])], reign("A", 1)];
        assert_eq!(
            richtquarz_concentration(&limits, &quiet),
            Ok((
                true,
                "längste Vorherrschaft im Median 1 Tage (A), je Lauf: 1".to_owned()
            )),
            "a run without Richtquarz does not count"
        );
    }

    #[test]
    fn further_runs_share_no_round() {
        let plan = RunSpec {
            rounds: 2,
            players: 5,
            steps_per_day: 1,
            seed: 7,
        };
        let first = play_all(&plan);
        let runs = runs_of(&spec(&[("seeds", 2)]), &plan, &first).unwrap();
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0], first);
        assert_eq!(runs[1], play_all(&RunSpec { seed: 9, ..plan }));
        assert_eq!(runs_of(&spec(&[("seeds", 0)]), &plan, &first).unwrap().len(), 1);
        assert_eq!(
            runs_of(&spec(&[]), &plan, &first),
            Err(KpiError::MissingLimit("seeds".to_owned()))
        );
    }

    #[test]
    fn uprisings_need_one_to_three_per_round_and_few_quiet_rounds() {
        let limits = spec(&[("per_round_min", 1), ("per_round_max", 3), ("zero_rounds_max", 100)]);
        let rounds = |counts: &[u32]| -> Vec<RoundLog> {
            counts
                .iter()
                .map(|count| RoundLog {
                    uprisings: *count,
                    ..RoundLog::default()
                })
                .collect()
        };
        let quiet_share = "1000 ‰ Aufstände je Runde, 0 ‰ der Runden ohne Aufstand";
        assert_eq!(uprisings(&limits, &rounds(&[1, 1])), Ok((true, quiet_share.to_owned())));
        assert_eq!(
            uprisings(&limits, &rounds(&[3, 3])),
            Ok((
                true,
                "3000 ‰ Aufstände je Runde, 0 ‰ der Runden ohne Aufstand".to_owned()
            ))
        );
        assert_eq!(uprisings(&limits, &rounds(&[4, 4])).map(|outcome| outcome.0), Ok(false));
        assert_eq!(
            uprisings(&limits, &rounds(&[2, 0])),
            Ok((
                false,
                "1000 ‰ Aufstände je Runde, 500 ‰ der Runden ohne Aufstand".to_owned()
            ))
        );
        assert_eq!(uprisings(&limits, &rounds(&[0, 0])).map(|outcome| outcome.0), Ok(false));
        let two = spec(&[("per_round_min", 2), ("per_round_max", 3), ("zero_rounds_max", 100)]);
        assert_eq!(uprisings(&two, &rounds(&[1, 1])).map(|outcome| outcome.0), Ok(false));
        assert_eq!(
            uprisings(&spec(&[]), &rounds(&[1])),
            Err(KpiError::MissingLimit("per_round_min".to_owned()))
        );
    }

    #[test]
    fn the_rounds_with_loopers_take_the_seeds_in_turn() {
        let plan = RunSpec {
            rounds: 2,
            players: 6,
            steps_per_day: 1,
            seed: 5,
        };
        let logs = play_all_with_loopers(&plan);
        assert_eq!(logs.len(), 2);
        assert_eq!(logs[0], play_seated(&plan, 5, Strategy::WITH_LOOPER));
        assert_eq!(logs[1], play_seated(&plan, 6, Strategy::WITH_LOOPER));
        assert!(
            logs[0]
                .strategies
                .values()
                .any(|strategy| *strategy == Strategy::Looper)
        );
        assert_ne!(logs[0], logs[1]);
    }

    #[test]
    fn the_star_comparison_plays_each_seed_with_the_stars_off_and_on() {
        let plan = RunSpec {
            rounds: 3,
            players: 8,
            steps_per_day: 1,
            seed: 7,
        };
        let one = stars_comparison(&plan, 3, 150, 1).unwrap();
        let seeds: Vec<u64> = one.iter().map(|result| result.seed).collect();
        assert_eq!(seeds, vec![7, 10, 13]);
        // The threads change nothing about the result, none is one.
        assert_eq!(stars_comparison(&plan, 3, 150, 2).unwrap(), one);
        assert_eq!(stars_comparison(&plan, 3, 150, 0).unwrap(), one);
        let mut with_stars = Settings::defaults();
        with_stars.change(Param::SkyStarsEffect, 1, GameMs(0), false).unwrap();
        let by_hand = |settings: &Settings, start: u64| {
            let logs: Vec<RoundLog> = (0..3)
                .map(|round| play_with(&plan, start + round, Strategy::ALL, settings))
                .collect();
            longest_reign(150, &logs).map(|(days, _)| days)
        };
        assert_eq!(one[1].stars_off, by_hand(&Settings::defaults(), 10));
        assert_eq!(one[1].stars_on, by_hand(&with_stars, 10));
        let off: Vec<Option<i64>> = one.iter().map(|result| result.stars_off).collect();
        let on: Vec<Option<i64>> = one.iter().map(|result| result.stars_on).collect();
        assert_eq!(off, vec![Some(28), Some(25), Some(28)]);
        assert_eq!(on, off);
        assert_eq!(stars_comparison(&plan, 0, 150, 2).unwrap().len(), 0);
    }

    #[test]
    fn the_median_of_the_days_skips_the_runs_without_quartz() {
        assert_eq!(median_days(&[Some(5), None, Some(1), Some(3)]), Some(3));
        assert_eq!(median_days(&[Some(4), Some(2)]), Some(4));
        assert_eq!(median_days(&[None]), None);
    }

    #[test]
    fn standing_prices_take_the_median_of_last_against_first_day() {
        let spec = spec(&[("keep_min", 750), ("keep_max", 1500)]);
        let round = |days: &[i64]| RoundLog {
            daily_guard_weight: days.to_vec(),
            ..RoundLog::default()
        };
        let logs = [
            round(&[100, 50]),
            round(&[100, 120]),
            round(&[200, 400]),
            round(&[0, 9]),
        ];
        assert_eq!(
            standing_prices(&spec, &logs).unwrap(),
            (
                true,
                "die Abwehr wiegt am Ende 1200 ‰ ihres Gewichts vom ersten Tag (Median der Runden)".to_owned()
            )
        );
        assert!(!standing_prices(&spec, &[round(&[100, 50])]).unwrap().0);
        assert!(!standing_prices(&spec, &[round(&[100, 151])]).unwrap().0);
        assert!(standing_prices(&spec, &[round(&[100, 75])]).unwrap().0);
        assert!(standing_prices(&spec, &[round(&[100, 150])]).unwrap().0);
        assert!(matches!(
            standing_prices(&spec, &[round(&[0, 5]), round(&[])]),
            Err(KpiError::NotMeasurable(_))
        ));
    }
}
