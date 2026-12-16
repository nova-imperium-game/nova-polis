//! The band „Braucht dich“ and its sheet: what the systems tell a player
//! (okf/architecture/shell.md). Every system adds one line to [`SOURCES`];
//! the shell orders, counts and marks the notices.

use std::collections::BTreeMap;

use laravel::db;
use laravel::time::{SignedDuration, Span, SpanRelativeTo, SpanRound, Unit};
use polis_core::{GameMs, PlayerId};
use serde::Serialize;

use crate::game::Round;

/// The tab of the sheet a notice belongs to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Sheet {
    /// Decisions with a deadline („Braucht dich“).
    #[default]
    Needs,
    /// What comes, by time („Zeitleiste“).
    Timeline,
    /// Messages of people („Funk“).
    Radio,
    /// Reports of battles, scouts and trade („Berichte“).
    Reports,
    /// What happens in the universe and what it means for the player.
    Universe,
}

/// An action right in the row of a notice: a button with `data-n`/`data-a`
/// that runs as if it sat in the window `window`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NoticeAction {
    /// The label.
    pub label: String,
    /// `data-n`.
    pub name: String,
    /// `data-a`.
    pub argument: String,
    /// The window whose system runs it.
    pub window: String,
}

/// One notice of a system. Build it with `..Notice::default()`, so that a
/// later field does not break the systems.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Notice {
    /// Stable key, unique in the round, e.g. `aufstand:golgatha`.
    pub key: String,
    /// The tab.
    pub sheet: Sheet,
    /// Whether the player has to decide (else it is an info).
    pub decision: bool,
    /// Whether it is urgent.
    pub urgent: bool,
    /// What it is, short.
    pub title: String,
    /// What is at stake, e.g. „Sonst: …“.
    pub stake: String,
    /// The deadline in game time.
    pub deadline: Option<GameMs>,
    /// When it happened, for reports and news.
    pub happened: Option<GameMs>,
    /// The window that decides it (`data-open` key), if any.
    pub window: Option<String>,
    /// The kind inside its tab, e.g. „Kampf“ for reports.
    pub category: Option<String>,
    /// What a click on the row unfolds: what happened and its consequences
    /// (ideas section 51).
    pub details: Vec<String>,
    /// The label of the button that opens `window`; „Öffnen“ when `None`.
    pub button: Option<String>,
    /// Buttons shown with the unfolded details; each runs as if it sat in
    /// its window.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<NoticeAction>,
}

/// The notices of one system for a player at the round's game time.
pub type SourceFn = fn(&Round, PlayerId) -> Vec<Notice>;

/// Every system that tells players something. A system adds one line.
pub const SOURCES: &[SourceFn] = &[
    crate::game::windows::universe::notices,
    crate::game::windows::ground::notices,
    crate::game::windows::politics::notices,
    crate::game::windows::trade::notices,
    crate::game::windows::trade_money::notices,
    crate::game::windows::missions::notices,
    crate::game::windows::guilds::notices,
    crate::game::windows::intel::notices,
    crate::game::windows::research::notices,
    crate::game::windows::gates::notices,
    crate::game::windows::houses::notices,
    crate::game::windows::fleets::notices,
    crate::game::master::notices,
];

/// A notice as the browser gets it: with the remaining time as text and
/// whether the player put it off or took note.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Shown {
    /// The notice.
    #[serde(flatten)]
    pub notice: Notice,
    /// „noch 13 Min“, „noch 5 h“, „noch 2 T“.
    pub left: Option<String>,
    /// „vor 3 h“ for what happened.
    pub since: Option<String>,
    /// `spaeter` or `gesehen`, if the player marked it.
    pub mark: Option<String>,
}

/// The mark „later“: out of the band, still under „Braucht dich“.
pub const LATER: &str = "spaeter";
/// The mark „seen“ of an info.
pub const SEEN: &str = "gesehen";

/// All notices of a player, ordered: decisions by deadline, then infos, the
/// newest first.
#[must_use]
pub fn collect(round: &Round, seat: PlayerId, marks: &BTreeMap<String, String>) -> Vec<Shown> {
    collect_from(SOURCES, round, seat, marks, round.game_time())
}

fn collect_from(
    sources: &[SourceFn],
    round: &Round,
    seat: PlayerId,
    marks: &BTreeMap<String, String>,
    moment: GameMs,
) -> Vec<Shown> {
    let mut notices: Vec<Notice> = sources.iter().flat_map(|source| source(round, seat)).collect();
    notices.sort_by(|left, right| {
        right
            .decision
            .cmp(&left.decision)
            .then(right.urgent.cmp(&left.urgent))
            .then(due_order(left.deadline).cmp(&due_order(right.deadline)))
            .then(right.happened.cmp(&left.happened))
            .then(left.key.cmp(&right.key))
    });
    notices
        .into_iter()
        .map(|notice| Shown {
            left: notice.deadline.map(|deadline| left_label(deadline.0 - moment.0)),
            since: notice.happened.map(|then| ago_label(moment.0 - then.0)),
            mark: marks.get(&notice.key).cloned(),
            notice,
        })
        .collect()
}

fn due_order(deadline: Option<GameMs>) -> i64 {
    deadline.map_or(i64::MAX, |moment| moment.0)
}

/// The largest whole unit of a span of game time: „13 Min“, „5 h“, „2 T“.
#[must_use]
pub fn largest_unit(millis: i64) -> String {
    let length = SignedDuration::from_millis(millis.max(0));
    let rounding = SpanRound::new()
        .largest(Unit::Day)
        .smallest(Unit::Minute)
        .relative(SpanRelativeTo::days_are_24_hours());
    let Ok(span) = Span::try_from(length).and_then(|span| span.round(rounding)) else {
        return format!("{length:#}");
    };
    if span.get_days() > 0 {
        format!("{} T", span.get_days())
    } else if span.get_hours() > 0 {
        format!("{} h", span.get_hours())
    } else {
        format!("{} Min", span.get_minutes())
    }
}

/// A span of game time in its largest unit: „1 h“.
#[must_use]
pub fn span_label(millis: i64) -> String {
    largest_unit(millis)
}

/// „noch 13 Min“.
#[must_use]
pub fn left_label(millis: i64) -> String {
    format!("noch {}", largest_unit(millis))
}

/// „in 2 T“.
#[must_use]
pub fn in_label(millis: i64) -> String {
    format!("in {}", largest_unit(millis))
}

/// „vor 3 h“.
#[must_use]
pub fn ago_label(millis: i64) -> String {
    format!("vor {}", largest_unit(millis))
}

/// The marks of an account, by notice key.
///
/// # Errors
///
/// Fails when the store does.
pub async fn marks(user: u64) -> laravel::Result<BTreeMap<String, String>> {
    let owner = i64::try_from(user).map_err(|error| laravel::Error::msg(error.to_string()))?;
    let rows = db::query!("SELECT notice, mark FROM notice_marks WHERE user_id = {owner}")
        .select()
        .await?;
    rows.into_iter()
        .map(|record| Ok((record.try_get("notice")?, record.try_get("mark")?)))
        .collect()
}

/// Marks a notice for an account.
///
/// # Errors
///
/// Fails when the store does.
pub async fn mark(user: u64, notice: &str, mark: &str) -> laravel::Result<()> {
    let owner = i64::try_from(user).map_err(|error| laravel::Error::msg(error.to_string()))?;
    db::query!(
        "INSERT INTO notice_marks (user_id, notice, mark, created_at, updated_at)
         VALUES ({owner}, {notice}, {mark}, now(), now())
         ON CONFLICT (user_id, notice) DO UPDATE SET mark = {mark}, updated_at = now()"
    )
    .insert()
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: i64 = 60_000;
    const HOUR: i64 = 60 * MINUTE;
    const DAY: i64 = 24 * HOUR;

    fn notice(key: &str, decision: bool, urgent: bool, deadline: Option<i64>) -> Notice {
        Notice {
            key: key.to_owned(),
            sheet: Sheet::Needs,
            decision,
            urgent,
            title: key.to_owned(),
            stake: String::new(),
            deadline: deadline.map(GameMs),
            happened: None,
            window: None,
            category: None,
            ..Notice::default()
        }
    }

    fn sample(_round: &Round, _seat: PlayerId) -> Vec<Notice> {
        vec![
            notice("info", false, false, None),
            notice("later", true, false, Some(5 * HOUR)),
            notice("soon", true, false, Some(HOUR)),
            notice("urgent", true, true, Some(3 * HOUR)),
        ]
    }

    #[test]
    fn remaining_time_reads_in_its_largest_unit() {
        assert_eq!(left_label(13 * MINUTE), "noch 13 Min");
        assert_eq!(left_label(5 * HOUR + 7 * MINUTE), "noch 5 h");
        assert_eq!(left_label(2 * DAY + HOUR), "noch 2 T");
        assert_eq!(left_label(-MINUTE), "noch 0 Min");
        assert_eq!(ago_label(3 * HOUR), "vor 3 h");
    }

    #[test]
    fn urgent_decisions_come_first_then_by_deadline_then_infos() {
        let round = Round::for_tests();
        let mut marks = BTreeMap::new();
        marks.insert("soon".to_owned(), LATER.to_owned());
        let shown = collect_from(&[sample], &round, PlayerId(1), &marks, GameMs(0));
        let keys: Vec<&str> = shown.iter().map(|item| item.notice.key.as_str()).collect();
        assert_eq!(keys, ["urgent", "soon", "later", "info"]);
        assert_eq!(shown[1].mark.as_deref(), Some(LATER));
        assert!(shown[1].left.as_deref().is_some_and(|text| text.starts_with("noch ")));
        assert_eq!(shown[3].left, None);
    }
}
