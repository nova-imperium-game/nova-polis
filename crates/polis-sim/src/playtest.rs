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

/// Plays every focus of `file` and judges its rounds.
#[must_use]
pub fn run(file: &PlaytestFile) -> Report {
    let _ = file;
    Report { focus: Vec::new() }
}

/// Judges the rounds `logs` of the focus `id`.
#[must_use]
pub fn judge(id: &str, focus: &Focus, limits: &Limits, logs: &[RoundLog], deterministic: bool) -> FocusReport {
    let _ = (limits, logs, deterministic);
    FocusReport {
        id: id.to_owned(),
        title: focus.title.clone(),
        question: focus.question.clone(),
        rounds: focus.run.rounds,
        players: focus.run.players,
        seed: focus.run.seed,
        deterministic,
        strategies: Vec::new(),
        systems: Vec::new(),
        reasons: Vec::new(),
        facts: Vec::new(),
        findings: Vec::new(),
    }
}

/// The report as Markdown, in German.
#[must_use]
pub fn render(report: &Report) -> String {
    let _ = report;
    String::new()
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
        assert_eq!((report.id.as_str(), report.rounds, report.players, report.seed), ("f", 2, 2, 7));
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
        let report = judge("f", &focus(Vec::new(), 1, 2), &LIMITS, &[round(&[(1, 1), (2, 2)])], true);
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
        let report = judge("f", &focus(Vec::new(), 1, 2), &limits, &[round(&[(1, 1), (2, 2)])], true);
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
        assert!(report.strategies.iter().all(|row| row.wins.is_none() && row.mean_score.is_none()));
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
    fn a_score_without_change_for_days_is_stuck() {
        let logs = [round(&[(1, 1), (2, 1), (3, 1), (4, 1)])];
        let report = judge("f", &focus(Vec::new(), 1, 2), &LIMITS, &logs, true);
        assert!(
            texts(&report, Kind::Stuck)
                .contains(&"1 von 2 Sitzen stehen 3 Tage oder länger still, meist Trader (1)"),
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
        let report = run(&file);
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
        let file: PlaytestFile =
            toml::from_str(include_str!("../playtests.toml")).expect("playtests.toml reads");
        assert!(!file.focus.is_empty());
        assert!(file.focus.values().all(|focus| focus.run.rounds > 0 && focus.run.players > 0));
    }
}
