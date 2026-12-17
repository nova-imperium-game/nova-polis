//! The log of the admin panel: every admin action and every read of an admin
//! page is an entry of `audit_entries`; the actions of the players are the
//! events of the round (`game_events`). The „Protokoll“ shows both, newest
//! first, as in nova-imperium.

use laravel::db;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{ROLE_PLAYER, User};

/// Writes an entry of an admin (or of the system for a seed).
///
/// # Errors
///
/// Fails when the store does.
pub async fn record(round: i64, user: &User, action: &str, subject: &str, detail: &str) -> laravel::Result<()> {
    let role = &user.role;
    let actor = &user.name;
    db::query!(
        "INSERT INTO audit_entries (round_id, role, actor, action, subject, detail, created_at)
         VALUES ({round}, {role}, {actor}, {action}, {subject}, {detail}, clock_timestamp())"
    )
    .insert()
    .await?;
    Ok(())
}

/// Writes an entry of the system itself, such as a takeover of the world
/// leader, inside the transaction of the change.
///
/// # Errors
///
/// Fails when the store does.
pub async fn record_system(
    transaction: &mut db::Transaction<'_>,
    round: i64,
    actor: &str,
    action: &str,
    subject: &str,
    detail: &str,
) -> laravel::Result<()> {
    let role = super::leader::ROLE_SYSTEM;
    db::query!(
        transaction,
        "INSERT INTO audit_entries (round_id, role, actor, action, subject, detail, created_at)
         VALUES ({round}, {role}, {actor}, {action}, {subject}, {detail}, clock_timestamp())"
    )
    .insert()
    .await?;
    Ok(())
}

/// One line of the Protokoll.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Line {
    /// A key unique among the lines.
    pub key: String,
    /// When, as text (UTC).
    pub when: String,
    /// `admin`, `gm`, `system` or `spieler`.
    pub role: String,
    /// The name of who acted.
    pub actor: String,
    /// What, such as `settings.change`, `admin.read` or `Beitritt`.
    pub action: String,
    /// On what.
    pub subject: String,
    /// The details, such as `1000 → 500`.
    pub detail: String,
}

/// What the Protokoll shows: every field empty shows everything.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Filter {
    /// Exactly this role.
    pub role: String,
    /// Part of the name of who acted.
    pub actor: String,
    /// The start of the action, such as `gm.` or `settings`.
    pub action: String,
    /// Part of any text of the line.
    pub text: String,
    /// The first day (UTC), `YYYY-MM-DD`.
    pub from: String,
    /// The last day (UTC), `YYYY-MM-DD`.
    pub until: String,
}

impl Filter {
    /// The filter as the query of its page, such as `rolle=spieler&wer=lea`.
    #[must_use]
    pub fn query(&self) -> String {
        [
            ("rolle", &self.role),
            ("wer", &self.actor),
            ("aktion", &self.action),
            ("suche", &self.text),
            ("von", &self.from),
            ("bis", &self.until),
        ]
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| format!("{name}={}", encoded(value)))
        .collect::<Vec<_>>()
        .join("&")
    }
}

/// `text` percent-encoded for a query, so a value with `&` or `=` cannot
/// pose as a second filter in the logged export (nacht-review 2026-12-17).
fn encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

/// The start of a day `YYYY-MM-DD` as a time for Postgres, or `fallback`
/// for no or no valid day; `later` days move to the next one, so the last
/// day counts whole.
#[must_use]
pub fn day_bound(given: &str, later: bool, fallback: &str) -> String {
    let Ok(date) = given.trim().parse::<laravel::time::civil::Date>() else {
        return fallback.to_owned();
    };
    let date = if later { date.tomorrow().unwrap_or(date) } else { date };
    format!("{date} 00:00:00+00")
}

/// `text` for `ILIKE`, its own `%`, `_` and `\` taken literally.
#[must_use]
pub fn literal(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for part in text.trim().chars() {
        if matches!(part, '%' | '_' | '\\') {
            escaped.push('\\');
        }
        escaped.push(part);
    }
    escaped
}

/// One page of the lines of a round that pass `filter`, newest first, admin
/// entries and player events mixed; and whether more lines follow.
///
/// # Errors
///
/// Fails when the store does.
pub async fn search(round: i64, filter: &Filter, rows: i64, skip: i64) -> laravel::Result<(Vec<Line>, bool)> {
    let player = ROLE_PLAYER;
    let role = filter.role.trim();
    let actor = literal(&filter.actor);
    let action = literal(&filter.action);
    let text = literal(&filter.text);
    let from = day_bound(&filter.from, false, "-infinity");
    let until = day_bound(&filter.until, true, "infinity");
    let fetch = rows + 1;
    let records = db::query!(
        "SELECT source, number, role, actor, action, subject, detail, created_at FROM (
             SELECT 'a' AS source, id AS number, role, actor, action, subject, detail, created_at
             FROM audit_entries WHERE round_id = {round}
             UNION ALL
             SELECT 'e', seq, {player}, actor, action,
                    COALESCE('Spieler ' || (jsonb_path_query_first(payload, '$.**.player'))::text, 'Runde'),
                    detail, created_at
             FROM game_events WHERE round_id = {round}
         ) AS lines
         WHERE ({role} = '' OR role = {role})
           AND ({actor} = '' OR actor ILIKE '%' || {actor} || '%')
           AND ({action} = '' OR action ILIKE {action} || '%')
           AND ({text} = '' OR concat_ws(' ', actor, action, subject, detail) ILIKE '%' || {text} || '%')
           AND created_at >= {from}::timestamptz AND created_at < {until}::timestamptz
         ORDER BY created_at DESC, source, number DESC
         LIMIT {fetch} OFFSET {skip}"
    )
    .select()
    .await?;
    let more = i64::try_from(records.len()).unwrap_or(i64::MAX) > rows;
    let mut lines = Vec::with_capacity(records.len());
    for record in records.into_iter().take(usize::try_from(rows).unwrap_or_default()) {
        let source: String = record.try_get("source")?;
        let number: i64 = record.try_get("number")?;
        let created: Timestamp = record.try_get("created_at")?;
        lines.push(Line {
            key: format!("{source}{number}"),
            when: label(created),
            role: record.try_get("role")?,
            actor: record.try_get("actor")?,
            action: record.try_get("action")?,
            subject: record.try_get("subject")?,
            detail: record.try_get("detail")?,
        });
    }
    Ok((lines, more))
}

/// The newest `rows` lines of a round, admin entries and player events mixed.
///
/// # Errors
///
/// Fails when the store does.
pub async fn lines(round: i64, rows: i64) -> laravel::Result<Vec<Line>> {
    Ok(search(round, &Filter::default(), rows, 0).await?.0)
}

/// The time of a line as text (UTC).
#[must_use]
pub fn label(moment: Timestamp) -> String {
    moment.strftime("%Y-%m-%d %H:%M:%S UTC").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_bounds_the_search_and_a_bad_day_does_not() {
        assert_eq!(day_bound("2026-12-16", false, "-infinity"), "2026-12-16 00:00:00+00");
        assert_eq!(day_bound("2026-12-16", true, "infinity"), "2026-12-17 00:00:00+00");
        assert_eq!(day_bound(" 2026-12-31 ", true, "infinity"), "2027-01-01 00:00:00+00");
        assert_eq!(day_bound("gestern", false, "-infinity"), "-infinity");
        assert_eq!(day_bound("", true, "infinity"), "infinity");
    }

    #[test]
    fn wildcards_of_the_admin_are_taken_literally() {
        assert_eq!(literal(" 50% "), "50\\%");
        assert_eq!(literal("a_b\\c"), "a\\_b\\\\c");
        assert_eq!(literal("Lea"), "Lea");
    }

    #[test]
    fn the_filter_becomes_the_query_of_its_page() {
        let filter = Filter {
            role: "spieler".to_owned(),
            text: "Erz".to_owned(),
            ..Filter::default()
        };
        assert_eq!(filter.query(), "rolle=spieler&suche=Erz");
        assert_eq!(Filter::default().query(), "");
        let posing = Filter {
            text: "x&rolle=spieler ä-1.0_~".to_owned(),
            ..Filter::default()
        };
        assert_eq!(posing.query(), "suche=x%26rolle%3Dspieler%20%C3%A4-1.0_~");
    }
}
