//! The KPIs of a run, with their limits from `kpis.toml`. A KPI whose facts do
//! not exist yet fails with the reason, so it stays red until they do.

use std::collections::BTreeMap;

use polis_core::ground::{GroundEvent, Tactic};
use polis_core::{EventKind, PlayerId, System};

use crate::bots::Strategy;
use crate::round::{RoundLog, RunSpec, play};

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
        "uprisings" => Err(KpiError::NotMeasurable(
            "die Rundenereignisse kennen noch keinen Aufstand",
        )),
        "richtquarz-concentration" => Err(KpiError::NotMeasurable("Richtquarz gibt es in den Regeln noch nicht")),
        _ => Err(KpiError::NotMeasurable("unbekannte Kennzahl")),
    }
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
    fn today_only_determinism_holds() {
        let results = evaluate(&file(2));
        assert!(result(&results, "sim:determinism").passed);
        let built = result(&results, "sim:systems-built");
        assert!(!built.passed);
        assert!(built.detail.contains("Trade"));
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
        let details: Vec<(String, bool, String)> = evaluate(&shipped)
            .into_iter()
            .map(|result| (result.id, result.passed, result.detail))
            .collect();
        let points = "nicht messbar: die Regeln kennen noch keine Punkte";
        let expected = [
            ("sim:catch-up", false, points),
            ("sim:determinism", true, "zwei Läufe gleich"),
            ("sim:ground-conquests", false, "0 ‰ der Runden mit Eroberung"),
            (
                "sim:ground-tactics",
                false,
                "Sturmangriff: 0 ‰ von 0, Flankieren: 0 ‰ von 0, Defensiv halten: 0 ‰ von 0, Auf Reichweite: 0 ‰ von 0",
            ),
            ("sim:no-dead-strategy", false, points),
            ("sim:no-runaway", false, points),
            (
                "sim:richtquarz-concentration",
                false,
                "nicht messbar: Richtquarz gibt es in den Regeln noch nicht",
            ),
            (
                "sim:systems-built",
                false,
                "ohne angenommenen Befehl: [Trade, Pirates, Influence, Relations, MoodPolitics, Supply, Energy, Fleets, Missions, Court, Succession, Ordal, Gates, Research]",
            ),
            (
                "sim:uprisings",
                false,
                "nicht messbar: die Rundenereignisse kennen noch keinen Aufstand",
            ),
        ];
        let expected: Vec<(String, bool, String)> = expected
            .iter()
            .map(|(id, passed, detail)| ((*id).to_owned(), *passed, (*detail).to_owned()))
            .collect();
        assert_eq!(details, expected);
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
}
