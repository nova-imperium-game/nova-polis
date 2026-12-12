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
    /// `admin` or `spieler`.
    pub role: String,
    /// The name of who acted.
    pub actor: String,
    /// What, such as `settings.change`, `admin.read` or `Beitritt`.
    pub action: String,
    /// On what.
    pub subject: String,
    /// The details, such as `1000 → 500`.
    pub detail: String,
    #[serde(skip)]
    sort: (String, i64),
}

/// The newest `rows` lines of a round, admin entries and player events mixed.
///
/// # Errors
///
/// Fails when the store does.
pub async fn lines(round: i64, rows: i64) -> laravel::Result<Vec<Line>> {
    let entries = db::query!(
        "SELECT id, role, actor, action, subject, detail, created_at, to_char(created_at, 'YYYYMMDDHH24MISSUS') AS instant FROM audit_entries
         WHERE round_id = {round} ORDER BY id DESC LIMIT {rows}"
    )
    .select()
    .await?;
    let events = db::query!(
        "SELECT seq, actor, action, detail, payload->'Joined'->>'player' AS joined, payload->'Built'->>'player' AS built, payload->'Standing'->>'player' AS standing, created_at, to_char(created_at, 'YYYYMMDDHH24MISSUS') AS instant
         FROM game_events WHERE round_id = {round} ORDER BY seq DESC LIMIT {rows}"
    )
    .select()
    .await?;
    let mut lines = Vec::with_capacity(entries.len() + events.len());
    for record in entries {
        let id: i64 = record.try_get("id")?;
        let created: Timestamp = record.try_get("created_at")?;
        let sort = (record.try_get::<String>("instant")?, id);
        lines.push(Line {
            key: format!("a{id}"),
            when: label(created),
            role: record.try_get("role")?,
            actor: record.try_get("actor")?,
            action: record.try_get("action")?,
            subject: record.try_get("subject")?,
            detail: record.try_get("detail")?,
            sort,
        });
    }
    for record in events {
        let number: i64 = record.try_get("seq")?;
        let created: Timestamp = record.try_get("created_at")?;
        let sort = (record.try_get::<String>("instant")?, number);
        let joined: Option<String> = record.try_get("joined")?;
        let built: Option<String> = record.try_get("built")?;
        let standing: Option<String> = record.try_get("standing")?;
        let subject = joined
            .or(built)
            .or(standing)
            .map_or_else(|| "Runde".to_owned(), |seat| format!("Spieler {seat}"));
        lines.push(Line {
            key: format!("e{number}"),
            when: label(created),
            role: ROLE_PLAYER.to_owned(),
            actor: record.try_get("actor")?,
            action: record.try_get("action")?,
            subject,
            detail: record.try_get("detail")?,
            sort,
        });
    }
    lines.sort_by(|left, right| right.sort.cmp(&left.sort));
    lines.truncate(usize::try_from(rows).unwrap_or_default());
    Ok(lines)
}

fn label(moment: Timestamp) -> String {
    moment.strftime("%Y-%m-%d %H:%M:%S UTC").to_string()
}
