//! The KPIs of a run, with their limits from `kpis.toml`. A KPI whose facts do
//! not exist yet fails with the reason, so it stays red until they do.

use std::collections::{BTreeMap, BTreeSet};

use polis_config::{GameMs, Param, Settings};
use polis_core::ground::{GroundEvent, Tactic};
use polis_core::{EventKind, PlayerId, System};

use crate::bots::Strategy;
use crate::round::{DAY_MS, PACES, RoundLog, RunSpec, play, play_paced, play_seated, play_with};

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
const HALVES: usize = 1 + 1;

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
        "director-determinism" => director_determinism(&play(plan, plan.seed), logs),
        "director-pace" => director_pace(spec, logs, |rounds| paced_runs(plan, rounds)),
        "no-fact-spiral" => no_fact_spiral(spec, logs),
        "sector-tick" => sector_tick(spec, plan),
        "sector-exceptions" => sector_exceptions(spec, plan),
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

/// Why the director KPIs cannot be judged yet.
const NO_DIRECTOR: &str = "die Regie schreibt noch keine Ereignisse";

/// The director is seeded per round and reproducible: replaying the first
/// round gives the same events, and the rounds (other seeds) differ
/// (okf/features/v3-systemic-interplay.md, section 4).
fn director_determinism(replayed: &RoundLog, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    if logs.iter().all(|round| round.director.is_empty()) {
        return Err(KpiError::NotMeasurable(NO_DIRECTOR));
    }
    let same = logs.first().is_some_and(|first| first.director == replayed.director);
    let varied = logs
        .windows(HALVES)
        .any(|pair| matches!(pair, [left, right] if left.director != right.director));
    Ok((
        same && varied,
        format!(
            "Wiederholung {}, Runden {}",
            if same { "gleich" } else { "verschieden" },
            if varied { "verschieden" } else { "alle gleich" }
        ),
    ))
}

/// Plays `rounds` rounds at each pace of the director, calm first.
fn paced_runs(plan: &RunSpec, rounds: u32) -> Vec<Vec<RoundLog>> {
    PACES
        .iter()
        .map(|pace| {
            (0..rounds)
                .map(|round| play_paced(plan, plan.seed + u64::from(round), pace))
                .collect()
        })
        .collect()
}

/// The major events of a run.
fn majors(logs: &[RoundLog]) -> usize {
    logs.iter()
        .map(|round| round.director.iter().filter(|mark| mark.major).count())
        .sum()
}

/// The days on which a realm met more than `per_day_max` major events.
fn crowded_days(per_day_max: i64, logs: &[RoundLog]) -> usize {
    logs.iter()
        .map(|round| {
            let mut per_day: BTreeMap<(PlayerId, i64), i64> = BTreeMap::new();
            for mark in round.director.iter().filter(|mark| mark.major) {
                *per_day.entry((mark.realm, mark.moment.0 / DAY_MS)).or_default() += 1;
            }
            per_day.values().filter(|count| **count > per_day_max).count()
        })
        .sum()
}

/// The major events that struck a realm during the rest after a bad one.
fn rest_breaches(logs: &[RoundLog]) -> usize {
    logs.iter()
        .map(|round| {
            round
                .director
                .iter()
                .filter(|mark| {
                    mark.major
                        && round.director.iter().any(|blow| {
                            blow.realm == mark.realm
                                && blow
                                    .rest_until
                                    .is_some_and(|until| blow.moment < mark.moment && mark.moment < until)
                        })
                })
                .count()
        })
        .sum()
}

/// The threat follows the state, not the clock: of the pairs of events in a
/// round where one realm was at least as weak and its group at most as
/// strong as the other's (and not both equal), the pairs where it still met
/// the harder threat; and whether the threat ever differed.
fn scaling(logs: &[RoundLog]) -> (usize, usize, bool) {
    let (mut violating, mut compared) = (0, 0);
    let mut threats = BTreeSet::new();
    for round in logs {
        for milder in &round.director {
            threats.insert(milder.threat);
            for other in &round.director {
                let weaker = milder.weakness >= other.weakness && milder.group <= other.group;
                if weaker && (milder.weakness, milder.group) != (other.weakness, other.group) {
                    compared += 1;
                    violating += usize::from(milder.threat > other.threat);
                }
            }
        }
    }
    (violating, compared, threats.len() > 1)
}

/// The pace of the director (okf/features/v3-systemic-interplay.md,
/// section 4; okf/features/v3-gaps.md, G3 and A2): at most
/// `major_per_day_max` major events per realm and game day, none in the rest
/// after a bad one, the threat by weakness and group (at most
/// `scaling_violations_max` ‰ of the comparisons against it), and calm,
/// steady, harsh bring ever more major events over `pace_rounds` rounds.
fn director_pace(
    spec: &KpiSpec,
    logs: &[RoundLog],
    paced: impl Fn(u32) -> Vec<Vec<RoundLog>>,
) -> Result<(bool, String), KpiError> {
    let per_day_max = spec.limit("major_per_day_max")?;
    let violations_max = spec.limit("scaling_violations_max")?;
    let pace_rounds = u32::try_from(spec.limit("pace_rounds")?).unwrap_or_default();
    if logs.iter().all(|round| round.director.is_empty()) {
        return Err(KpiError::NotMeasurable(NO_DIRECTOR));
    }
    let crowded = crowded_days(per_day_max, logs);
    let restless = rest_breaches(logs);
    let (violating, compared, varies) = scaling(logs);
    let violations = share(violating, compared);
    let per_pace: Vec<usize> = paced(pace_rounds).iter().map(|logs| majors(logs)).collect();
    let ordered = per_pace.len() == PACES.len()
        && per_pace
            .windows(HALVES)
            .all(|pair| matches!(pair, [calmer, harsher] if calmer < harsher));
    let passed = crowded == 0 && restless == 0 && violations <= violations_max && varies && ordered;
    let counts: Vec<String> = per_pace.iter().map(ToString::to_string).collect();
    Ok((
        passed,
        format!(
            "{crowded} Tage mit zu vielen großen Ereignissen, {restless} in der Ruhe, {violations} ‰ gegen die Lage, Bedrohung {}, große Ereignisse ruhig/stetig/hart: {}",
            if varies { "wechselt" } else { "immer gleich" },
            counts.join("/")
        ),
    ))
}

/// Whether the facts of the second half of a round exceed `growth_max` ‰ of
/// those of the first half: a flood that feeds itself.
fn floods(growth_max: i64, days: &[u64]) -> bool {
    let (early, late) = days.split_at(days.len() / HALVES);
    let early: u64 = early.iter().sum();
    let late: u64 = late.iter().sum();
    let wide = |count: u64| u128::from(count);
    let limit = u128::try_from(growth_max).unwrap_or_default();
    wide(late) * u128::try_from(PER_MILLE).unwrap_or_default() > wide(early.max(1)) * limit
}

/// The facts a rule wrote about a subject before its cooldown ran out.
fn cooldown_breaches(logs: &[RoundLog]) -> usize {
    let mut hasty = 0;
    for round in logs {
        let mut writes: Vec<_> = round.rule_writes.iter().collect();
        writes.sort_by_key(|write| write.moment);
        let mut last: BTreeMap<(&str, &str), GameMs> = BTreeMap::new();
        for write in writes {
            if let Some(before) = last.insert((write.rule.as_str(), write.subject.as_str()), write.moment)
                && write.moment.0.saturating_sub(before.0) < write.cooldown_ms
            {
                hasty += 1;
            }
        }
    }
    hasty
}

/// Facts that write facts do not spiral (okf/features/v3-systemic-interplay.md,
/// section 6; okf/features/v3-gaps.md, L13): no subject holds more facts
/// than its cap, no rule that reads its own facts writes inside its
/// cooldown, and at most `spiral_rounds_max` ‰ of the rounds write more than
/// `growth_max` ‰ as many facts in their second half as in their first.
fn no_fact_spiral(spec: &KpiSpec, logs: &[RoundLog]) -> Result<(bool, String), KpiError> {
    let growth_max = spec.limit("growth_max")?;
    let spiral_rounds_max = spec.limit("spiral_rounds_max")?;
    if logs
        .iter()
        .all(|round| round.daily_facts.iter().all(|count| *count == 0))
    {
        return Err(KpiError::NotMeasurable("die Runde schreibt noch keine Fakten"));
    }
    let over_cap = logs
        .iter()
        .filter(|round| round.subject_peak > round.subject_cap)
        .count();
    let hasty = cooldown_breaches(logs);
    let flooded = share(
        logs.iter()
            .filter(|round| floods(growth_max, &round.daily_facts))
            .count(),
        logs.len(),
    );
    Ok((
        over_cap == 0 && hasty == 0 && flooded <= spiral_rounds_max,
        format!(
            "{over_cap} Runden über dem Deckel je Gegenstand, {hasty} Fakten vor der Abklingzeit ihrer Regel, {flooded} ‰ der Runden mit wachsender Flut"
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
    use crate::round::{DirectorMark, RuleWrite};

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
            (
                "sim:director-determinism",
                true,
                "Wiederholung gleich, Runden verschieden",
            ),
            (
                "sim:director-pace",
                true,
                "0 Tage mit zu vielen großen Ereignissen, 0 in der Ruhe, 0 ‰ gegen die Lage, Bedrohung wechselt, große Ereignisse ruhig/stetig/hart: 180/523/1380",
            ),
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
            (
                "sim:no-fact-spiral",
                true,
                "0 Runden über dem Deckel je Gegenstand, 0 Fakten vor der Abklingzeit ihrer Regel, 0 ‰ der Runden mit wachsender Flut",
            ),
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

    fn mark(day: i64, realm: u32, major: bool, threat: i64, weakness: i64, group: i64) -> DirectorMark {
        DirectorMark {
            moment: GameMs(day * DAY_MS),
            realm: PlayerId(realm),
            major,
            rest_until: None,
            threat,
            weakness,
            group,
            rule: "raubzug".to_owned(),
        }
    }

    fn directed(marks: Vec<DirectorMark>) -> RoundLog {
        RoundLog {
            director: marks,
            ..RoundLog::default()
        }
    }

    #[test]
    fn the_director_must_repeat_its_round_and_differ_between_rounds() {
        let first = directed(vec![mark(1, 1, true, 5, 0, 0)]);
        let second = directed(vec![mark(2, 1, true, 5, 0, 0)]);
        let logs = [first.clone(), second.clone()];
        assert_eq!(
            director_determinism(&first, &logs),
            Ok((true, "Wiederholung gleich, Runden verschieden".to_owned()))
        );
        assert_eq!(
            director_determinism(&second, &logs),
            Ok((false, "Wiederholung verschieden, Runden verschieden".to_owned()))
        );
        assert_eq!(
            director_determinism(&first, &[first.clone(), first.clone()]),
            Ok((false, "Wiederholung gleich, Runden alle gleich".to_owned()))
        );
        assert_eq!(
            director_determinism(&first, std::slice::from_ref(&first)),
            Ok((false, "Wiederholung gleich, Runden alle gleich".to_owned()))
        );
        assert_eq!(
            director_determinism(&first, &[RoundLog::default(), RoundLog::default()]),
            Err(KpiError::NotMeasurable(NO_DIRECTOR))
        );
        assert_eq!(
            director_determinism(&first, &[RoundLog::default(), first.clone()]),
            Ok((false, "Wiederholung verschieden, Runden verschieden".to_owned()))
        );
    }

    #[test]
    fn crowded_days_group_the_majors_of_one_realm_by_game_day() {
        let at = |day: i64, offset: i64| {
            let mut one = mark(day, 1, true, 1, 0, 0);
            one.moment = GameMs(day * DAY_MS + offset);
            one
        };
        let same_day = directed(vec![at(2, 0), at(2, 1000)]);
        assert_eq!(crowded_days(1, &[same_day]), 1);
        let two_days = directed(vec![at(2, 0), at(3, 1000)]);
        assert_eq!(crowded_days(1, &[two_days]), 0);
    }

    fn pace_limits() -> KpiSpec {
        spec(&[
            ("major_per_day_max", 1),
            ("scaling_violations_max", 0),
            ("pace_rounds", 2),
        ])
    }

    /// Runs per pace with 1, 2, 3 major events: calm < steady < harsh.
    fn rising(rounds: u32) -> Vec<Vec<RoundLog>> {
        assert_eq!(rounds, 2);
        (1..=3)
            .map(|count| vec![directed((0..count).map(|day| mark(day, 1, true, 1, 0, 0)).collect())])
            .collect()
    }

    fn calm_round() -> RoundLog {
        directed(vec![
            mark(0, 1, true, 3, 100, 10),
            mark(1, 1, true, 5, 100, 20),
            mark(1, 2, false, 5, 100, 20),
        ])
    }

    #[test]
    fn a_calm_director_meets_its_pace() {
        let (passed, detail) = director_pace(&pace_limits(), &[calm_round()], rising).unwrap();
        assert!(passed, "{detail}");
        assert_eq!(
            detail,
            "0 Tage mit zu vielen großen Ereignissen, 0 in der Ruhe, 0 ‰ gegen die Lage, Bedrohung wechselt, große Ereignisse ruhig/stetig/hart: 1/2/3"
        );
        assert_eq!(
            director_pace(&pace_limits(), &[RoundLog::default()], rising),
            Err(KpiError::NotMeasurable(NO_DIRECTOR))
        );
        assert_eq!(
            director_pace(&spec(&[("major_per_day_max", 1)]), &[calm_round()], rising),
            Err(KpiError::MissingLimit("scaling_violations_max".to_owned()))
        );
    }

    #[test]
    fn two_major_events_on_one_day_crowd_it() {
        let mut round = calm_round();
        round.director.push(mark(1, 1, true, 5, 100, 20));
        let (passed, detail) = director_pace(&pace_limits(), &[round.clone()], rising).unwrap();
        assert!(!passed);
        assert!(detail.starts_with("1 Tage mit zu vielen"), "{detail}");
        let roomy = spec(&[
            ("major_per_day_max", 2),
            ("scaling_violations_max", 0),
            ("pace_rounds", 2),
        ]);
        assert!(director_pace(&roomy, &[round], rising).unwrap().0);
        let other_realm = directed(vec![mark(1, 1, true, 3, 100, 10), mark(1, 2, true, 5, 100, 20)]);
        assert!(director_pace(&pace_limits(), &[other_realm], rising).unwrap().0);
    }

    #[test]
    fn no_major_event_strikes_in_the_rest() {
        let mut bad = mark(0, 1, true, 3, 100, 10);
        bad.rest_until = Some(GameMs(3 * DAY_MS));
        let inside = mark(2, 1, true, 5, 100, 20);
        let round = directed(vec![bad.clone(), inside.clone()]);
        let (passed, detail) = director_pace(&pace_limits(), &[round], rising).unwrap();
        assert!(!passed);
        assert!(detail.contains(", 1 in der Ruhe,"), "{detail}");
        let at_end = directed(vec![bad.clone(), mark(3, 1, true, 5, 100, 20)]);
        assert!(director_pace(&pace_limits(), &[at_end], rising).unwrap().0);
        let minor = directed(vec![
            bad.clone(),
            mark(2, 1, false, 5, 100, 20),
            mark(4, 1, true, 6, 90, 20),
        ]);
        assert!(director_pace(&pace_limits(), &[minor], rising).unwrap().0);
        let elsewhere = directed(vec![bad.clone(), mark(2, 2, true, 5, 100, 20)]);
        assert!(director_pace(&pace_limits(), &[elsewhere], rising).unwrap().0);
        let mut before = mark(0, 1, true, 5, 100, 20);
        before.moment = GameMs(0);
        bad.moment = GameMs(DAY_MS);
        assert_eq!(rest_breaches(&[directed(vec![before, bad])]), 0);
    }

    #[test]
    fn the_threat_follows_weakness_and_group() {
        assert_eq!(scaling(&[calm_round()]), (0, 2, true));
        let harder_on_the_weak = directed(vec![mark(0, 1, true, 9, 200, 10), mark(1, 1, true, 5, 100, 10)]);
        assert_eq!(scaling(std::slice::from_ref(&harder_on_the_weak)), (1, 1, true));
        let (passed, detail) = director_pace(&pace_limits(), &[harder_on_the_weak], rising).unwrap();
        assert!(!passed);
        assert!(detail.contains("1000 ‰ gegen die Lage"), "{detail}");
        let equal = directed(vec![mark(0, 1, true, 5, 200, 10), mark(1, 1, true, 5, 100, 10)]);
        assert_eq!(scaling(&[equal]), (0, 1, false));
        let same_state = directed(vec![mark(0, 1, true, 9, 100, 10), mark(1, 1, true, 5, 100, 10)]);
        assert_eq!(scaling(&[same_state]), (0, 0, true));
        let crossed = directed(vec![mark(0, 1, true, 9, 200, 30), mark(1, 1, true, 5, 100, 10)]);
        assert_eq!(scaling(&[crossed]), (0, 0, true));
        let flat = directed(vec![mark(0, 1, true, 5, 100, 10), mark(1, 1, true, 5, 100, 20)]);
        let (passed, detail) = director_pace(&pace_limits(), &[flat], rising).unwrap();
        assert!(!passed);
        assert!(detail.contains("Bedrohung immer gleich"), "{detail}");
    }

    #[test]
    fn a_harsher_pace_brings_more_major_events() {
        let same = |_: u32| vec![vec![calm_round()], vec![calm_round()], vec![calm_round()]];
        let (passed, detail) = director_pace(&pace_limits(), &[calm_round()], same).unwrap();
        assert!(!passed);
        assert!(detail.ends_with("2/2/2"), "{detail}");
        let two = |_: u32| vec![vec![directed(vec![])], vec![calm_round()]];
        assert!(!director_pace(&pace_limits(), &[calm_round()], two).unwrap().0);
        let falling = |rounds| rising(rounds).into_iter().rev().collect();
        assert!(!director_pace(&pace_limits(), &[calm_round()], falling).unwrap().0);
    }

    #[test]
    fn every_pace_plays_its_rounds() {
        let plan = file(1).run;
        let runs = paced_runs(&plan, 2);
        assert_eq!(runs.len(), PACES.len());
        for (run, pace) in runs.iter().zip(PACES) {
            assert_eq!(*run, vec![play_paced(&plan, 1, pace), play_paced(&plan, 2, pace)]);
        }
        assert_ne!(
            runs[0][0].director, runs[2][0].director,
            "the pace reaches the director"
        );
        assert_eq!(majors(&[calm_round(), calm_round()]), 4);
    }

    fn ledger(days: Vec<u64>, peak: u64, writes: Vec<(&str, &str, i64)>) -> RoundLog {
        RoundLog {
            daily_facts: days,
            subject_peak: peak,
            subject_cap: 200,
            rule_writes: writes
                .into_iter()
                .map(|(rule, subject, moment)| RuleWrite {
                    rule: rule.to_owned(),
                    subject: subject.to_owned(),
                    moment: GameMs(moment),
                    cooldown_ms: 10,
                })
                .collect(),
            ..RoundLog::default()
        }
    }

    fn spiral_limits() -> KpiSpec {
        spec(&[("growth_max", 2000), ("spiral_rounds_max", 0)])
    }

    #[test]
    fn a_damped_ledger_has_no_spiral() {
        let calm = ledger(
            vec![10, 10, 20, 20],
            200,
            vec![("neid", "aur", 0), ("neid", "aur", 10), ("neid", "bor", 15)],
        );
        assert_eq!(
            no_fact_spiral(&spiral_limits(), &[calm]),
            Ok((
                true,
                "0 Runden über dem Deckel je Gegenstand, 0 Fakten vor der Abklingzeit ihrer Regel, 0 ‰ der Runden mit wachsender Flut".to_owned()
            ))
        );
        assert_eq!(
            no_fact_spiral(&spiral_limits(), &[ledger(vec![0, 0], 0, vec![]), RoundLog::default()]),
            Err(KpiError::NotMeasurable("die Runde schreibt noch keine Fakten"))
        );
        assert_eq!(
            no_fact_spiral(&spec(&[("growth_max", 2000)]), &[]),
            Err(KpiError::MissingLimit("spiral_rounds_max".to_owned()))
        );
    }

    #[test]
    fn a_subject_over_its_cap_fails() {
        let (passed, detail) = no_fact_spiral(&spiral_limits(), &[ledger(vec![1, 1], 201, vec![])]).unwrap();
        assert!(!passed);
        assert!(detail.starts_with("1 Runden über dem Deckel"), "{detail}");
    }

    #[test]
    fn a_rule_inside_its_cooldown_fails() {
        let hasty = ledger(
            vec![1, 1],
            1,
            vec![("neid", "aur", 20), ("neid", "aur", 11), ("neid", "aur", 2)],
        );
        let (passed, detail) = no_fact_spiral(&spiral_limits(), &[hasty]).unwrap();
        assert!(!passed);
        assert!(detail.contains(", 2 Fakten vor der Abklingzeit"), "{detail}");
        let other_rule = ledger(vec![1, 1], 1, vec![("neid", "aur", 0), ("gram", "aur", 1)]);
        assert_eq!(cooldown_breaches(&[other_rule]), 0);
        let rounds = [
            ledger(vec![1], 1, vec![("neid", "aur", 0)]),
            ledger(vec![1], 1, vec![("neid", "aur", 1)]),
        ];
        assert_eq!(cooldown_breaches(&rounds), 0, "a round starts afresh");
    }

    #[test]
    fn a_flood_that_feeds_itself_fails() {
        assert!(!floods(2000, &[10, 10, 20, 20]));
        assert!(floods(2000, &[10, 10, 20, 21]));
        assert!(floods(2000, &[0, 0, 0, 3]), "an empty first half counts as one");
        assert!(!floods(2000, &[0, 0, 1, 1]));
        assert!(!floods(2000, &[]));
        let rounds = [ledger(vec![1, 9], 1, vec![]), ledger(vec![1, 1], 1, vec![])];
        let (passed, detail) = no_fact_spiral(&spiral_limits(), &rounds).unwrap();
        assert!(!passed);
        assert!(detail.ends_with("500 ‰ der Runden mit wachsender Flut"), "{detail}");
        let tolerant = spec(&[("growth_max", 2000), ("spiral_rounds_max", 500)]);
        assert!(no_fact_spiral(&tolerant, &rounds).unwrap().0);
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
}
