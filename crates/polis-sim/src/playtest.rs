//! Play-test rounds (issue #182): bots play whole rounds of chosen focuses,
//! and a report says how they acted: balance, stuck states, exploits and
//! anomalies. The focuses and the limits of the findings are data
//! (`crates/polis-sim/playtests.toml`); Claude chooses them each week.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use polis_core::universe::PER_MILLE;
use polis_core::{PlayerId, System};

use crate::bots::Strategy;
use crate::round::{RoundLog, RunSpec, play_seated};

/// A file of play-tests.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct PlaytestFile {
    /// The limits of the findings, for every focus.
    pub limits: Limits,
    /// The focuses by id.
    pub focus: BTreeMap<String, Focus>,
}

/// One focus: what a play-test wants to learn and how its rounds are played.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct Focus {
    /// The title in the report.
    pub title: String,
    /// The question the focus asks, in the report.
    pub question: String,
    /// How the rounds are played.
    pub run: RunSpec,
    /// The strategies the seats take in turn; empty is every strategy.
    #[serde(default)]
    pub seats: Vec<Strategy>,
}

/// When a measure becomes a finding. Shares are per mille (‰).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct Limits {
    /// A system that refuses more of the commands of the bots is stuck.
    pub refusal_share_max: i64,
    /// A strategy that finds nothing to do in more of its steps is stuck.
    pub idle_share_max: i64,
    /// A strategy that wins more than its fair share times this (‰) dominates.
    pub dominance_factor: i64,
    /// A winner with more than the median of its round times this (‰) is an outlier.
    pub outlier_factor: i64,
    /// More rounds with an outlier than this are an exploit to look at.
    pub outlier_rounds_max: i64,
    /// A seat whose score does not change for this many days is stuck.
    pub stagnation_days: i64,
    /// The most frequent refusal reasons the report lists per focus.
    pub reasons_shown: i64,
}

/// The kind of a finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// Something measured cannot be right, or cannot be measured.
    Anomaly,
    /// A strategy wins too much or never.
    Balance,
    /// Bots that cannot go on.
    Stuck,
    /// A seat that outgrows its round, likely through a hole in the rules.
    Exploit,
}

impl Kind {
    /// The German name in the report.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Kind::Anomaly => "Auffälligkeit",
            Kind::Balance => "Balance",
            Kind::Stuck => "Festgefahren",
            Kind::Exploit => "Exploit-Verdacht",
        }
    }
}

/// One finding of a focus.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Finding {
    /// What kind of finding.
    pub kind: Kind,
    /// What was found, in German.
    pub text: String,
}

/// What the seats of one strategy did over every round of a focus.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct StrategyRow {
    /// The strategy.
    pub strategy: Option<Strategy>,
    /// Its seats summed over the rounds.
    pub seats: u64,
    /// Commands the rules took.
    pub accepted: u64,
    /// Commands the rules refused.
    pub refused: u64,
    /// Commands of systems not built.
    pub not_built: u64,
    /// Steps with nothing to do.
    pub idle: u64,
    /// Rounds it won; `None` while the rules know no score.
    pub wins: Option<u64>,
    /// The mean final score of its seats; `None` while the rules know no score.
    pub mean_score: Option<i64>,
}

/// What the bots asked of one system over every round of a focus.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct SystemRow {
    /// The system.
    pub system: Option<System>,
    /// Commands the rules took.
    pub accepted: u64,
    /// Commands the rules refused.
    pub refused: u64,
    /// Commands while the system was not built.
    pub not_built: u64,
    /// The share (‰) of refused among taken and refused commands.
    pub refused_share: i64,
}

/// A reason the rules gave for refusing, and how often.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ReasonRow {
    /// The system that refused.
    pub system: System,
    /// The reason as the rules say it.
    pub reason: String,
    /// How often, over every round of the focus.
    pub count: u64,
}

/// The report of one focus.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct FocusReport {
    /// The id of the focus.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Its question.
    pub question: String,
    /// How its rounds were played.
    pub rounds: u32,
    /// See `rounds`.
    pub players: u32,
    /// The first seed.
    pub seed: u64,
    /// Whether the first round, played again, gave the same round.
    pub deterministic: bool,
    /// Per strategy that had a seat.
    pub strategies: Vec<StrategyRow>,
    /// Per system the bots asked.
    pub systems: Vec<SystemRow>,
    /// The most frequent refusals.
    pub reasons: Vec<ReasonRow>,
    /// Measures of the rounds, in German.
    pub facts: Vec<String>,
    /// What needs a look, in German.
    pub findings: Vec<Finding>,
}

/// The report of a play-test.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Report {
    /// One per focus, in the order of their ids.
    pub focus: Vec<FocusReport>,
}

/// Two days side by side.
const PAIR: usize = 1 + 1;

/// Plays every focus of `file` and judges its rounds.
#[must_use]
pub fn play_focuses(file: &PlaytestFile) -> Report {
    let focus = file
        .focus
        .iter()
        .map(|(id, focus)| {
            let seats = seats_of(focus);
            let rounds_played: Vec<RoundLog> = (0..focus.run.rounds)
                .map(|round| play_seated(&focus.run, focus.run.seed + u64::from(round), seats))
                .collect();
            let deterministic = rounds_played
                .first()
                .is_none_or(|first| *first == play_seated(&focus.run, focus.run.seed, seats));
            judge(id, focus, &file.limits, &rounds_played, deterministic)
        })
        .collect();
    Report { focus }
}

fn seats_of(focus: &Focus) -> &[Strategy] {
    if focus.seats.is_empty() {
        Strategy::ALL
    } else {
        &focus.seats
    }
}

/// Judges the rounds `rounds_played` of the focus `id`.
#[must_use]
pub fn judge(id: &str, focus: &Focus, limits: &Limits, rounds_played: &[RoundLog], deterministic: bool) -> FocusReport {
    let finals: Option<Vec<&BTreeMap<PlayerId, i64>>> =
        rounds_played.iter().map(|round| round.daily_scores.last()).collect();
    let strategies = strategy_rows(rounds_played, finals.as_deref());
    let systems = system_rows(rounds_played);
    let reasons = reason_rows(rounds_played, limits);
    let mut findings = Vec::new();
    if !deterministic {
        findings.push(finding(
            Kind::Anomaly,
            "Gleicher Seed, verschiedene Runden: die Regeln sind nicht deterministisch".to_owned(),
        ));
    }
    for line in systems.iter().filter(|line| line.not_built > 0) {
        findings.push(finding(
            Kind::Anomaly,
            format!(
                "Noch nicht gebaut, die Bots wollten es aber: {} ({} Befehle)",
                name(line.system),
                line.not_built
            ),
        ));
    }
    if finals.is_none() {
        findings.push(finding(
            Kind::Anomaly,
            "Die Regeln kennen noch keine Punkte: Sieger, Balance und Ausreißer sind nicht messbar".to_owned(),
        ));
    }
    stuck(limits, rounds_played, &systems, &strategies, &reasons, &mut findings);
    if let Some(finals) = &finals {
        balance(limits, rounds_played, &strategies, &mut findings);
        outliers(limits, rounds_played, finals, &mut findings);
    }
    FocusReport {
        id: id.to_owned(),
        title: focus.title.clone(),
        question: focus.question.clone(),
        rounds: focus.run.rounds,
        players: focus.run.players,
        seed: focus.run.seed,
        deterministic,
        strategies,
        systems,
        reasons,
        facts: facts(rounds_played),
        findings,
    }
}

fn finding(kind: Kind, text: String) -> Finding {
    Finding { kind, text }
}

fn name<T: std::fmt::Debug>(value: Option<T>) -> String {
    value.map_or_else(|| "–".to_owned(), |value| format!("{value:?}"))
}

fn count(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

/// `part` of `whole` in per mille; 0 of nothing.
fn per_mille(part: u64, whole: u64) -> i64 {
    let part = i64::try_from(part).unwrap_or(i64::MAX);
    let whole = i64::try_from(whole).unwrap_or(i64::MAX).max(1);
    part.saturating_mul(PER_MILLE) / whole
}

/// The winner of a round: the highest score, the lower seat on a tie.
fn winner(scores: &BTreeMap<PlayerId, i64>) -> Option<(PlayerId, i64)> {
    scores
        .iter()
        .map(|(player, score)| (*player, *score))
        .max_by(|left, right| left.1.cmp(&right.1).then(right.0.cmp(&left.0)))
}

fn strategy_rows(rounds_played: &[RoundLog], finals: Option<&[&BTreeMap<PlayerId, i64>]>) -> Vec<StrategyRow> {
    let mut rows: BTreeMap<Strategy, StrategyRow> = BTreeMap::new();
    let mut scores: BTreeMap<Strategy, i64> = BTreeMap::new();
    for (index, round) in rounds_played.iter().enumerate() {
        let last = finals.and_then(|finals| finals.get(index));
        let champion = last.and_then(|scores| winner(scores)).map(|(player, _)| player);
        for (player, strategy) in &round.strategies {
            let line = rows.entry(*strategy).or_insert_with(|| StrategyRow {
                strategy: Some(*strategy),
                wins: finals.map(|_| 0),
                mean_score: finals.map(|_| 0),
                ..StrategyRow::default()
            });
            line.seats += 1;
            let seat = round.seats.get(player).cloned().unwrap_or_default();
            line.accepted += seat.accepted;
            line.refused += seat.refused;
            line.not_built += seat.not_built;
            line.idle += seat.idle;
            if champion == Some(*player) {
                line.wins = line.wins.map(|wins| wins + 1);
            }
            if let Some(score) = last.and_then(|scores| scores.get(player)) {
                *scores.entry(*strategy).or_default() += score;
            }
        }
    }
    rows.into_values()
        .map(|mut line| {
            let seats = i64::try_from(line.seats).unwrap_or(i64::MAX).max(1);
            let total = line
                .strategy
                .and_then(|strategy| scores.get(&strategy))
                .copied()
                .unwrap_or_default();
            line.mean_score = line.mean_score.map(|_| total / seats);
            line
        })
        .collect()
}

fn system_rows(rounds_played: &[RoundLog]) -> Vec<SystemRow> {
    let mut rows: BTreeMap<System, SystemRow> = BTreeMap::new();
    for round in rounds_played {
        for (system, taken) in &round.accepted {
            system_row(&mut rows, *system).accepted += taken;
        }
        for (system, refused) in &round.refused {
            system_row(&mut rows, *system).refused += refused;
        }
        for (system, missing) in &round.not_built {
            system_row(&mut rows, *system).not_built += missing;
        }
    }
    let mut list: Vec<SystemRow> = rows
        .into_values()
        .map(|mut line| {
            line.refused_share = per_mille(line.refused, line.accepted + line.refused);
            line
        })
        .collect();
    list.sort_by(|left, right| {
        right
            .refused_share
            .cmp(&left.refused_share)
            .then(left.system.cmp(&right.system))
    });
    list
}

fn system_row(rows: &mut BTreeMap<System, SystemRow>, system: System) -> &mut SystemRow {
    rows.entry(system).or_insert_with(|| SystemRow {
        system: Some(system),
        ..SystemRow::default()
    })
}

fn reason_rows(rounds_played: &[RoundLog], limits: &Limits) -> Vec<ReasonRow> {
    let mut summed: BTreeMap<(System, String), u64> = BTreeMap::new();
    for round in rounds_played {
        for (key, times) in &round.refusals {
            *summed.entry(key.clone()).or_default() += times;
        }
    }
    let mut list: Vec<ReasonRow> = summed
        .into_iter()
        .map(|((system, reason), count)| ReasonRow { system, reason, count })
        .collect();
    list.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then(left.system.cmp(&right.system))
            .then(left.reason.cmp(&right.reason))
    });
    list.truncate(usize::try_from(limits.reasons_shown).unwrap_or_default());
    list
}

fn facts(rounds_played: &[RoundLog]) -> Vec<String> {
    let uprisings: u64 = rounds_played.iter().map(|round| u64::from(round.uprisings)).sum();
    let caught: u64 = rounds_played.iter().map(|round| round.intel_caught).sum();
    let through: u64 = rounds_played.iter().map(|round| round.intel_through_guard).sum();
    vec![
        format!("Aufstände: {uprisings} in {} Runden", rounds_played.len()),
        format!("Späher an bewachten Welten: {caught} abgefangen, {through} durchgekommen"),
    ]
}

fn stuck(
    limits: &Limits,
    rounds_played: &[RoundLog],
    systems: &[SystemRow],
    strategies: &[StrategyRow],
    reasons: &[ReasonRow],
    findings: &mut Vec<Finding>,
) {
    for line in systems
        .iter()
        .filter(|line| line.refused_share > limits.refusal_share_max)
    {
        let reason = reasons
            .iter()
            .find(|reason| Some(reason.system) == line.system)
            .map_or_else(String::new, |reason| format!("; häufigster Grund: „{}“", reason.reason));
        findings.push(finding(
            Kind::Stuck,
            format!(
                "{} lehnt {} ‰ der Befehle ab ({} von {}){reason}",
                name(line.system),
                line.refused_share,
                line.refused,
                line.accepted + line.refused
            ),
        ));
    }
    for line in strategies {
        let steps = line.accepted + line.refused + line.not_built + line.idle;
        let idle = per_mille(line.idle, steps);
        if idle > limits.idle_share_max {
            findings.push(finding(
                Kind::Stuck,
                format!("{} findet in {idle} ‰ der Schritte nichts zu tun", name(line.strategy)),
            ));
        }
    }
    let mut still: BTreeMap<Strategy, u64> = BTreeMap::new();
    let mut seats = 0;
    for round in rounds_played {
        seats += count(round.strategies.len());
        for (player, strategy) in &round.strategies {
            if longest_still(&round.daily_scores, *player) >= limits.stagnation_days {
                *still.entry(*strategy).or_default() += 1;
            }
        }
    }
    let still_seats: u64 = still.values().sum();
    if let Some((strategy, most)) = still
        .iter()
        .max_by(|left, right| left.1.cmp(right.1).then(right.0.cmp(left.0)))
    {
        findings.push(finding(
            Kind::Stuck,
            format!(
                "{still_seats} von {seats} Sitzen stehen {} Tage oder länger still, meist {strategy:?} ({most})",
                limits.stagnation_days
            ),
        ));
    }
    let idle_seats = rounds_played
        .iter()
        .flat_map(|round| round.strategies.keys().map(move |player| round.seats.get(player)))
        .filter(|seat| seat.is_none_or(|seat| seat.accepted == 0))
        .count();
    if idle_seats > 0 {
        findings.push(finding(
            Kind::Stuck,
            format!("{idle_seats} Sitze ohne einen angenommenen Befehl in ihrer Runde"),
        ));
    }
}

/// The longest run of days on which the score of `player` stayed the same.
fn longest_still(days: &[BTreeMap<PlayerId, i64>], player: PlayerId) -> i64 {
    let mut longest = 0;
    let mut current = 0;
    for pair in days.windows(PAIR) {
        if let [before, after] = pair
            && before.get(&player) == after.get(&player)
        {
            current += 1;
            longest = longest.max(current);
        } else {
            current = 0;
        }
    }
    longest
}

fn balance(limits: &Limits, rounds_played: &[RoundLog], strategies: &[StrategyRow], findings: &mut Vec<Finding>) {
    let seats: u64 = strategies.iter().map(|line| line.seats).sum();
    let rounds = count(rounds_played.len());
    for line in strategies {
        let wins = line.wins.unwrap_or_default();
        let fair = per_mille(line.seats, seats);
        let share_won = per_mille(wins, rounds);
        if wins == 0 {
            findings.push(finding(
                Kind::Balance,
                format!("{} gewinnt keine der {rounds} Runden", name(line.strategy)),
            ));
        } else if share_won.saturating_mul(PER_MILLE) > fair.saturating_mul(limits.dominance_factor) {
            findings.push(finding(
                Kind::Balance,
                format!(
                    "{} gewinnt {share_won} ‰ der Runden, fair wären {fair} ‰",
                    name(line.strategy)
                ),
            ));
        }
    }
}

fn outliers(
    limits: &Limits,
    rounds_played: &[RoundLog],
    finals: &[&BTreeMap<PlayerId, i64>],
    findings: &mut Vec<Finding>,
) {
    let mut outlier_by: BTreeMap<Strategy, u64> = BTreeMap::new();
    for (round, scores) in rounds_played.iter().zip(finals) {
        let mut sorted: Vec<i64> = scores.values().copied().collect();
        sorted.sort_unstable();
        // A median of zero or below says nothing about outgrowing the others.
        let Some(median) = sorted.get(sorted.len() / (1 + 1)).copied().filter(|median| *median > 0) else {
            continue;
        };
        if let Some((player, top)) = winner(scores)
            && top.saturating_mul(PER_MILLE) > median.saturating_mul(limits.outlier_factor)
            && let Some(strategy) = round.strategies.get(&player)
        {
            *outlier_by.entry(*strategy).or_default() += 1;
        }
    }
    let rounds: u64 = outlier_by.values().sum();
    let share = per_mille(rounds, count(rounds_played.len()));
    if share > limits.outlier_rounds_max
        && let Some((strategy, most)) = outlier_by
            .iter()
            .max_by(|left, right| left.1.cmp(right.1).then(right.0.cmp(left.0)))
    {
        findings.push(finding(
            Kind::Exploit,
            format!(
                "In {share} ‰ der Runden hat der Sieger mehr als {} ‰ des Medians, meist {strategy:?} ({most} Runden)",
                limits.outlier_factor
            ),
        ));
    }
}

/// The report as Markdown, in German.
#[must_use]
pub fn render(report: &Report) -> String {
    let mut text = String::from("# Bot-Testrunde\n\n");
    text.push_str("Erzeugt von `polis-sim testrunde` (Issue #182). Befunde sind Hinweise der Bots, keine Urteile.\n");
    for focus in &report.focus {
        render_focus(&mut text, focus);
    }
    text
}

fn optional(value: Option<impl std::fmt::Display>) -> String {
    value.map_or_else(|| "–".to_owned(), |value| value.to_string())
}

fn render_focus(text: &mut String, focus: &FocusReport) {
    let _ = write!(
        text,
        "\n## {} (`{}`)\n\n{}\n\n{} Runden, {} Sitze, erster Seed {}\n\n### Befunde\n\n",
        focus.title, focus.id, focus.question, focus.rounds, focus.players, focus.seed
    );
    if focus.findings.is_empty() {
        text.push_str("Keine Befunde.\n");
    }
    for item in &focus.findings {
        let _ = writeln!(text, "- **{}:** {}", item.kind.label(), item.text);
    }
    text.push_str("\n### Strategien\n\n| Strategie | Sitze | angenommen | abgelehnt | nicht gebaut | untätig | Siege | Ø Punkte |\n|---|---|---|---|---|---|---|---|\n");
    for line in &focus.strategies {
        let _ = writeln!(
            text,
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            name(line.strategy),
            line.seats,
            line.accepted,
            line.refused,
            line.not_built,
            line.idle,
            optional(line.wins),
            optional(line.mean_score)
        );
    }
    text.push_str(
        "\n### Systeme\n\n| System | angenommen | abgelehnt | nicht gebaut | abgelehnt ‰ |\n|---|---|---|---|---|\n",
    );
    for line in &focus.systems {
        let _ = writeln!(
            text,
            "| {} | {} | {} | {} | {} |",
            name(line.system),
            line.accepted,
            line.refused,
            line.not_built,
            line.refused_share
        );
    }
    text.push_str("\n### Häufigste Ablehnungen\n\n| System | Grund | Anzahl |\n|---|---|---|\n");
    for line in &focus.reasons {
        let _ = writeln!(
            text,
            "| {:?} | {} | {} |",
            line.system,
            line.reason.replace('|', "/"),
            line.count
        );
    }
    text.push_str("\n### Kennzahlen\n\n");
    for fact in &focus.facts {
        let _ = writeln!(text, "- {fact}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::round::SeatLog;

    const LIMITS: Limits = Limits {
        refusal_share_max: 500,
        idle_share_max: 500,
        dominance_factor: 1500,
        outlier_factor: 3000,
        outlier_rounds_max: 200,
        stagnation_days: 3,
        reasons_shown: 2,
    };

    fn focus(seats: Vec<Strategy>, rounds: u32, players: u32) -> Focus {
        Focus {
            title: "Titel".to_owned(),
            question: "Frage?".to_owned(),
            run: RunSpec {
                rounds,
                players,
                steps_per_day: 1,
                seed: 7,
            },
            seats,
        }
    }

    fn seat(accepted: u64, refused: u64, not_built: u64, idle: u64) -> SeatLog {
        SeatLog {
            accepted,
            refused,
            not_built,
            idle,
        }
    }

    /// A round of two seats: 1 a warlord, 2 a trader, with these final scores
    /// on day after day.
    fn round(days: &[(i64, i64)]) -> RoundLog {
        let mut log = RoundLog::default();
        log.strategies.insert(PlayerId(1), Strategy::Warlord);
        log.strategies.insert(PlayerId(2), Strategy::Trader);
        log.seats.insert(PlayerId(1), seat(6, 2, 0, 2));
        log.seats.insert(PlayerId(2), seat(1, 1, 1, 7));
        log.accepted.insert(System::Fleets, 7);
        log.refused.insert(System::Fleets, 1);
        log.refused.insert(System::Trade, 2);
        log.not_built.insert(System::Energy, 1);
        log.refusals.insert((System::Trade, "Zu wenig Adamant".to_owned()), 2);
        log.refusals.insert((System::Fleets, "Keine Werft".to_owned()), 1);
        log.uprisings = 2;
        log.intel_caught = 1;
        log.intel_through_guard = 3;
        log.daily_scores = days
            .iter()
            .map(|(warlord, trader)| BTreeMap::from([(PlayerId(1), *warlord), (PlayerId(2), *trader)]))
            .collect();
        log
    }

    fn kinds(report: &FocusReport) -> Vec<Kind> {
        report.findings.iter().map(|finding| finding.kind).collect()
    }

    fn texts(report: &FocusReport, kind: Kind) -> Vec<&str> {
        report
            .findings
            .iter()
            .filter(|finding| finding.kind == kind)
            .map(|finding| finding.text.as_str())
            .collect()
    }

    #[test]
    fn rows_sum_the_seats_by_strategy_and_the_systems() {
        let logs = [round(&[(1, 1), (2, 2)]), round(&[(1, 1), (3, 2)])];
        let report = judge("f", &focus(Vec::new(), 2, 2), &LIMITS, &logs, true);
        assert_eq!(
            report.strategies,
            vec![
                StrategyRow {
                    strategy: Some(Strategy::Trader),
                    seats: 2,
                    accepted: 2,
                    refused: 2,
                    not_built: 2,
                    idle: 14,
                    wins: Some(0),
                    mean_score: Some(2),
                },
                StrategyRow {
                    strategy: Some(Strategy::Warlord),
                    seats: 2,
                    accepted: 12,
                    refused: 4,
                    not_built: 0,
                    idle: 4,
                    wins: Some(2),
                    mean_score: Some(2),
                },
            ]
        );
        assert_eq!(
            report.systems,
            vec![
                SystemRow {
                    system: Some(System::Trade),
                    accepted: 0,
                    refused: 4,
                    not_built: 0,
                    refused_share: 1000,
                },
                SystemRow {
                    system: Some(System::Fleets),
                    accepted: 14,
                    refused: 2,
                    not_built: 0,
                    refused_share: 125,
                },
                SystemRow {
                    system: Some(System::Energy),
                    accepted: 0,
                    refused: 0,
                    not_built: 2,
                    refused_share: 0,
                },
            ]
        );
        assert_eq!(
            report.reasons,
            vec![
                ReasonRow {
                    system: System::Trade,
                    reason: "Zu wenig Adamant".to_owned(),
                    count: 4
                },
                ReasonRow {
                    system: System::Fleets,
                    reason: "Keine Werft".to_owned(),
                    count: 2
                },
            ]
        );
        assert_eq!(
            report.facts,
            vec![
                "Aufstände: 4 in 2 Runden".to_owned(),
                "Späher an bewachten Welten: 2 abgefangen, 6 durchgekommen".to_owned(),
            ]
        );
        assert_eq!(
            (report.id.as_str(), report.rounds, report.players, report.seed),
            ("f", 2, 2, 7)
        );
    }

    #[test]
    fn the_reasons_are_cut_to_the_limit() {
        let mut log = round(&[(1, 1)]);
        log.refusals.insert((System::Gates, "Tor verschlissen".to_owned()), 1);
        let report = judge("f", &focus(Vec::new(), 1, 2), &LIMITS, &[log], true);
        assert_eq!(report.reasons.len(), 2);
        assert_eq!(report.reasons[1].reason, "Keine Werft", "ties go by system");
    }

    #[test]
    fn a_stuck_system_and_an_idle_strategy_are_found() {
        let report = judge(
            "f",
            &focus(Vec::new(), 1, 2),
            &LIMITS,
            &[round(&[(1, 1), (2, 2)])],
            true,
        );
        assert_eq!(
            texts(&report, Kind::Stuck),
            vec![
                "Trade lehnt 1000 ‰ der Befehle ab (2 von 2); häufigster Grund: „Zu wenig Adamant“",
                "Trader findet in 700 ‰ der Schritte nichts zu tun",
            ]
        );
    }

    #[test]
    fn shares_at_the_limit_are_no_finding() {
        let limits = Limits {
            refusal_share_max: 1000,
            idle_share_max: 700,
            ..LIMITS
        };
        let report = judge(
            "f",
            &focus(Vec::new(), 1, 2),
            &limits,
            &[round(&[(1, 1), (2, 2)])],
            true,
        );
        assert!(texts(&report, Kind::Stuck).is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn not_built_systems_and_a_broken_determinism_are_anomalies() {
        let report = judge("f", &focus(Vec::new(), 1, 2), &LIMITS, &[round(&[(1, 1)])], false);
        assert_eq!(
            texts(&report, Kind::Anomaly),
            vec![
                "Gleicher Seed, verschiedene Runden: die Regeln sind nicht deterministisch",
                "Noch nicht gebaut, die Bots wollten es aber: Energy (1 Befehle)",
            ]
        );
        let fine = judge("f", &focus(Vec::new(), 1, 2), &LIMITS, &[round(&[(1, 1)])], true);
        assert_eq!(texts(&fine, Kind::Anomaly).len(), 1);
    }

    #[test]
    fn without_scores_balance_is_not_measurable() {
        let report = judge("f", &focus(Vec::new(), 1, 2), &LIMITS, &[round(&[])], true);
        assert!(
            texts(&report, Kind::Anomaly)
                .contains(&"Die Regeln kennen noch keine Punkte: Sieger, Balance und Ausreißer sind nicht messbar")
        );
        assert!(
            report
                .strategies
                .iter()
                .all(|row| row.wins.is_none() && row.mean_score.is_none())
        );
        assert!(!kinds(&report).contains(&Kind::Balance));
    }

    #[test]
    fn a_strategy_winning_above_its_fair_share_dominates_and_one_never_winning_is_dead() {
        let logs = [round(&[(5, 1)]), round(&[(5, 1)])];
        let report = judge("f", &focus(Vec::new(), 2, 2), &LIMITS, &logs, true);
        assert_eq!(
            texts(&report, Kind::Balance),
            vec![
                "Trader gewinnt keine der 2 Runden",
                "Warlord gewinnt 1000 ‰ der Runden, fair wären 500 ‰",
            ]
        );
        let limits = Limits {
            dominance_factor: 2000,
            ..LIMITS
        };
        let report = judge("f", &focus(Vec::new(), 2, 2), &limits, &logs, true);
        assert_eq!(texts(&report, Kind::Balance), vec!["Trader gewinnt keine der 2 Runden"]);
    }

    #[test]
    fn the_fair_share_follows_the_seats() {
        let mut log = round(&[(5, 1)]);
        log.strategies.insert(PlayerId(3), Strategy::Warlord);
        log.strategies.insert(PlayerId(4), Strategy::Warlord);
        log.daily_scores = vec![BTreeMap::from([
            (PlayerId(1), 5),
            (PlayerId(2), 1),
            (PlayerId(3), 0),
            (PlayerId(4), 0),
        ])];
        let report = judge("f", &focus(Vec::new(), 1, 4), &LIMITS, &[log], true);
        assert_eq!(texts(&report, Kind::Balance), vec!["Trader gewinnt keine der 1 Runden"]);
    }

    #[test]
    fn an_outlier_in_too_many_rounds_is_an_exploit() {
        let mut log = round(&[(10, 1)]);
        log.strategies.insert(PlayerId(3), Strategy::Trader);
        log.daily_scores = vec![BTreeMap::from([(PlayerId(1), 10), (PlayerId(2), 1), (PlayerId(3), 3)])];
        let report = judge("f", &focus(Vec::new(), 1, 3), &LIMITS, &[log.clone()], true);
        assert_eq!(
            texts(&report, Kind::Exploit),
            vec!["In 1000 ‰ der Runden hat der Sieger mehr als 3000 ‰ des Medians, meist Warlord (1 Runden)"]
        );
        log.daily_scores = vec![BTreeMap::from([(PlayerId(1), 9), (PlayerId(2), 1), (PlayerId(3), 3)])];
        let report = judge("f", &focus(Vec::new(), 1, 3), &LIMITS, &[log], true);
        assert!(texts(&report, Kind::Exploit).is_empty(), "exactly the factor is fine");
    }

    #[test]
    fn a_round_with_a_median_of_zero_or_below_has_no_outlier() {
        let mut log = round(&[(10, 1)]);
        log.strategies.insert(PlayerId(3), Strategy::Trader);
        for (median, top) in [(0, 1), (-2, 0)] {
            log.daily_scores = vec![BTreeMap::from([
                (PlayerId(1), top),
                (PlayerId(2), median),
                (PlayerId(3), median),
            ])];
            let report = judge("f", &focus(Vec::new(), 1, 3), &LIMITS, &[log.clone()], true);
            assert!(texts(&report, Kind::Exploit).is_empty(), "median {median}");
        }
        log.daily_scores = vec![BTreeMap::from([(PlayerId(1), 4), (PlayerId(2), 1), (PlayerId(3), 1)])];
        let report = judge("f", &focus(Vec::new(), 1, 3), &LIMITS, &[log], true);
        assert_eq!(texts(&report, Kind::Exploit).len(), 1, "median 1 still counts");
    }

    #[test]
    fn the_median_is_the_upper_middle_and_the_round_limit_is_inclusive() {
        let mut log = round(&[(10, 1)]);
        log.strategies.insert(PlayerId(3), Strategy::Trader);
        log.strategies.insert(PlayerId(4), Strategy::Trader);
        log.daily_scores = vec![BTreeMap::from([
            (PlayerId(1), 10),
            (PlayerId(2), 1),
            (PlayerId(3), 4),
            (PlayerId(4), 4),
        ])];
        let report = judge("f", &focus(Vec::new(), 1, 4), &LIMITS, &[log.clone()], true);
        assert!(texts(&report, Kind::Exploit).is_empty(), "median 4, not 1");
        log.daily_scores = vec![BTreeMap::from([
            (PlayerId(1), 13),
            (PlayerId(2), 1),
            (PlayerId(3), 4),
            (PlayerId(4), 4),
        ])];
        let limits = Limits {
            outlier_rounds_max: 1000,
            ..LIMITS
        };
        let report = judge("f", &focus(Vec::new(), 1, 4), &limits, &[log], true);
        assert!(texts(&report, Kind::Exploit).is_empty(), "every round, but not more");
    }

    #[test]
    fn a_score_without_change_for_days_is_stuck() {
        let logs = [round(&[(1, 1), (2, 1), (3, 1), (4, 1)])];
        let report = judge("f", &focus(Vec::new(), 1, 2), &LIMITS, &logs, true);
        assert!(
            texts(&report, Kind::Stuck).contains(&"1 von 2 Sitzen stehen 3 Tage oder länger still, meist Trader (1)"),
            "{:?}",
            report.findings
        );
        let short = [round(&[(1, 1), (2, 1), (3, 1)])];
        let report = judge("f", &focus(Vec::new(), 1, 2), &LIMITS, &short, true);
        assert!(!texts(&report, Kind::Stuck).iter().any(|text| text.contains("still")));
    }

    #[test]
    fn a_seat_without_any_taken_command_is_stuck() {
        let mut log = round(&[]);
        log.seats.insert(PlayerId(2), seat(0, 3, 0, 7));
        let report = judge("f", &focus(Vec::new(), 1, 2), &LIMITS, &[log], true);
        assert!(texts(&report, Kind::Stuck).contains(&"1 Sitze ohne einen angenommenen Befehl in ihrer Runde"));
    }

    #[test]
    fn a_short_run_plays_its_focus_with_the_chosen_seats() {
        let file = PlaytestFile {
            limits: LIMITS,
            focus: BTreeMap::from([("krieg".to_owned(), focus(vec![Strategy::Warlord], 1, 3))]),
        };
        let report = play_focuses(&file);
        let [only] = report.focus.as_slice() else {
            panic!("one focus")
        };
        assert!(only.deterministic);
        assert_eq!(only.id, "krieg");
        let strategies: Vec<_> = only.strategies.iter().map(|row| row.strategy).collect();
        assert_eq!(strategies, vec![Some(Strategy::Warlord)]);
        assert_eq!(only.strategies[0].seats, 3);
        assert!(only.strategies[0].accepted > 0);
    }

    #[test]
    fn a_played_focus_knows_points_and_a_winner() {
        let file = PlaytestFile {
            limits: LIMITS,
            focus: BTreeMap::from([("alle".to_owned(), focus(Vec::new(), 2, 5))]),
        };
        let report = play_focuses(&file);
        let [only] = report.focus.as_slice() else {
            panic!("one focus")
        };
        let anomalies = texts(only, Kind::Anomaly);
        assert!(
            !anomalies.iter().any(|text| text.contains("keine Punkte")),
            "the rules score now: {anomalies:?}"
        );
        let rows: Vec<_> = only.strategies.iter().filter(|row| row.strategy.is_some()).collect();
        assert!(rows.iter().all(|row| row.wins.is_some() && row.mean_score.is_some()));
        let wins: u64 = rows.iter().filter_map(|row| row.wins).sum();
        assert_eq!(wins, 2, "every round has one winner");
    }

    #[test]
    fn round_n_of_a_focus_plays_the_seed_plus_n() {
        let chosen = focus(vec![Strategy::Trader, Strategy::Miner], 2, 4);
        let file = PlaytestFile {
            limits: LIMITS,
            focus: BTreeMap::from([("f".to_owned(), chosen.clone())]),
        };
        let seats = [Strategy::Trader, Strategy::Miner];
        let logs = [play_seated(&chosen.run, 7, &seats), play_seated(&chosen.run, 8, &seats)];
        assert_eq!(play_focuses(&file).focus[0], judge("f", &chosen, &LIMITS, &logs, true));
    }

    #[test]
    fn a_focus_without_seats_takes_every_strategy() {
        let file = PlaytestFile {
            limits: LIMITS,
            focus: BTreeMap::from([("alle".to_owned(), focus(Vec::new(), 1, 5))]),
        };
        let report = play_focuses(&file);
        let strategies: Vec<_> = report.focus[0]
            .strategies
            .iter()
            .filter_map(|row| row.strategy)
            .collect();
        assert_eq!(strategies, Strategy::ALL);
    }

    #[test]
    fn the_markdown_shows_question_tables_and_findings() {
        let logs = [round(&[(5, 1)])];
        let report = Report {
            focus: vec![judge("f", &focus(Vec::new(), 1, 2), &LIMITS, &logs, true)],
        };
        let text = render(&report);
        for part in [
            "# Bot-Testrunde",
            "## Titel (`f`)",
            "Frage?",
            "1 Runden, 2 Sitze, erster Seed 7",
            "| Strategie | Sitze | angenommen | abgelehnt | nicht gebaut | untätig | Siege | Ø Punkte |",
            "| Warlord | 1 | 6 | 2 | 0 | 2 | 1 | 5 |",
            "| System | angenommen | abgelehnt | nicht gebaut | abgelehnt ‰ |",
            "| Trade | 0 | 2 | 0 | 1000 |",
            "| Trade | Zu wenig Adamant | 2 |",
            "- Aufstände: 2 in 1 Runden",
            "- **Festgefahren:** Trade lehnt",
            "- **Balance:** Trader gewinnt keine",
        ] {
            assert!(text.contains(part), "{part} fehlt in:\n{text}");
        }
        let unscored = Report {
            focus: vec![judge("f", &focus(Vec::new(), 1, 2), &LIMITS, &[round(&[])], true)],
        };
        assert!(render(&unscored).contains("| Trader | 1 | 1 | 1 | 1 | 7 | – | – |"));
    }

    #[test]
    fn a_focus_without_findings_says_so() {
        let mut log = RoundLog::default();
        log.strategies.insert(PlayerId(1), Strategy::Builder);
        log.seats.insert(PlayerId(1), seat(3, 0, 0, 0));
        log.accepted.insert(System::Research, 3);
        log.daily_scores = vec![BTreeMap::from([(PlayerId(1), 1)])];
        let report = Report {
            focus: vec![judge("f", &focus(Vec::new(), 1, 1), &LIMITS, &[log], true)],
        };
        assert!(report.focus[0].findings.is_empty(), "{:?}", report.focus[0].findings);
        assert!(render(&report).contains("Keine Befunde."));
    }

    #[test]
    fn the_shipped_file_reads() {
        let file: PlaytestFile = toml::from_str(include_str!("../playtests.toml")).expect("playtests.toml reads");
        assert!(!file.focus.is_empty());
        assert!(
            file.focus
                .values()
                .all(|focus| focus.run.rounds > 0 && focus.run.players > 0)
        );
    }
}
