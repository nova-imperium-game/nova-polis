//! What the administration sees at a glance (#170): the numbers of the
//! overview, the activity per hour, the newest interventions and the table
//! of accounts. Times are wall-clock times of the store, as in the
//! Protokoll; the windows are admin numbers (`admin.overview_*`).

use std::collections::BTreeMap;

use laravel::db;
use laravel::time::Timestamp;
use polis_core::PlayerId;
use serde::Serialize;

use super::Round;
use super::audit::{self, Line};
use crate::models::{ROLE_ADMIN, ROLE_PLAYER};

/// The role of a game master in the audit (#168).
pub const ROLE_MASTER: &str = "gm";

/// The counts of the overview.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Tiles {
    /// Players with a seat.
    pub players: i64,
    /// Players who acted in the window.
    pub active: i64,
    /// Player actions in the window.
    pub actions: i64,
    /// Changes of admins in the window (reads and exports left out).
    pub changes: i64,
    /// Interventions of game masters in the window.
    pub interventions: i64,
    /// Invited players who have not joined yet.
    pub invitations: i64,
}

/// One hour of the activity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Hour {
    /// The start of the hour, `HH:00` (UTC).
    pub hour: String,
    /// Player actions in it.
    pub count: i64,
}

/// The counts of `round` over the last `window_ms`.
///
/// # Errors
///
/// Fails when the store does.
pub async fn tiles(round: &Round, window_ms: i64) -> laravel::Result<Tiles> {
    let id = round.id;
    let admin = ROLE_ADMIN;
    let master = ROLE_MASTER;
    let player = ROLE_PLAYER;
    let events = db::query!(
        "SELECT count(*) AS actions, count(DISTINCT actor) AS active FROM game_events
         WHERE round_id = {id} AND created_at >= clock_timestamp() - {window_ms} * interval '1 millisecond'"
    )
    .select()
    .await?;
    let entries = db::query!(
        "SELECT count(*) FILTER (WHERE role = {admin} AND action NOT LIKE 'admin.%') AS changes,
                count(*) FILTER (WHERE role = {master}) AS interventions
         FROM audit_entries
         WHERE round_id = {id} AND created_at >= clock_timestamp() - {window_ms} * interval '1 millisecond'"
    )
    .select()
    .await?;
    let invited = db::query!(
        "SELECT count(*) AS invitations FROM users WHERE round_id = {id} AND role = {player} AND seat IS NULL"
    )
    .select()
    .await?;
    let mut tiles = Tiles {
        players: i64::try_from(round.world_now().players.len()).unwrap_or(i64::MAX),
        ..Tiles::default()
    };
    if let Some(record) = events.into_iter().next() {
        tiles.actions = record.try_get("actions")?;
        tiles.active = record.try_get("active")?;
    }
    if let Some(record) = entries.into_iter().next() {
        tiles.changes = record.try_get("changes")?;
        tiles.interventions = record.try_get("interventions")?;
    }
    if let Some(record) = invited.into_iter().next() {
        tiles.invitations = record.try_get("invitations")?;
    }
    Ok(tiles)
}

/// The player actions of `round` per hour, the last `hours` hours up to the
/// current one, oldest first.
///
/// # Errors
///
/// Fails when the store does.
pub async fn activity(round: i64, hours: i64) -> laravel::Result<Vec<Hour>> {
    let records = db::query!(
        "SELECT to_char(slot AT TIME ZONE 'UTC', 'HH24:00') AS hour, count(events.id) AS count
         FROM generate_series(
                  date_trunc('hour', clock_timestamp()) - ({hours} - 1) * interval '1 hour',
                  date_trunc('hour', clock_timestamp()),
                  interval '1 hour') AS slot
         LEFT JOIN game_events AS events
                ON events.round_id = {round} AND events.created_at >= slot AND events.created_at < slot + interval '1 hour'
         GROUP BY slot ORDER BY slot"
    )
    .select()
    .await?;
    records
        .into_iter()
        .map(|record| {
            Ok(Hour {
                hour: record.try_get("hour")?,
                count: record.try_get("count")?,
            })
        })
        .collect()
}

/// The newest `rows` changes of admins and interventions of game masters,
/// reads and exports left out.
///
/// # Errors
///
/// Fails when the store does.
pub async fn interventions(round: i64, rows: i64) -> laravel::Result<Vec<Line>> {
    let admin = ROLE_ADMIN;
    let master = ROLE_MASTER;
    let records = db::query!(
        "SELECT id, role, actor, action, subject, detail, created_at FROM audit_entries
         WHERE round_id = {round} AND role IN ({admin}, {master}) AND action NOT LIKE 'admin.%'
         ORDER BY id DESC LIMIT {rows}"
    )
    .select()
    .await?;
    records
        .into_iter()
        .map(|record| {
            let id: i64 = record.try_get("id")?;
            let created: Timestamp = record.try_get("created_at")?;
            Ok(Line {
                key: format!("a{id}"),
                when: audit::label(created),
                role: record.try_get("role")?,
                actor: record.try_get("actor")?,
                action: record.try_get("action")?,
                subject: record.try_get("subject")?,
                detail: record.try_get("detail")?,
            })
        })
        .collect()
}

/// One account in the table of the administration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Account {
    /// The account.
    pub id: i64,
    /// The name of the account.
    pub name: String,
    /// `admin`, `gm` or `spieler`.
    pub role: String,
    /// The seat, once the player joined.
    pub seat: Option<i64>,
    /// The name of the realm on the seat.
    pub realm: Option<String>,
    /// „Verwaltung“, „Spielleitung“, „beigetreten“ or „eingeladen“.
    pub status: String,
    /// When the account was made (UTC).
    pub since: String,
    /// The newest action of the realm (UTC).
    pub last_action: Option<String>,
    /// Actions of the realm in the window.
    pub actions: i64,
}

/// The status of an account as the table shows it.
#[must_use]
pub fn status(role: &str, seat: Option<i64>) -> &'static str {
    match (role, seat) {
        (ROLE_ADMIN, _) => "Verwaltung",
        (ROLE_MASTER, _) => "Spielleitung",
        (_, Some(_)) => "beigetreten",
        (_, None) => "eingeladen",
    }
}

/// Every account of `round`, admins first, then by seat and name; with the
/// activity of each realm over the last `window_ms`.
///
/// # Errors
///
/// Fails when the store does.
pub async fn accounts(round: &Round, window_ms: i64) -> laravel::Result<Vec<Account>> {
    let id = round.id;
    let activity = db::query!(
        "SELECT actor, max(created_at) AS last,
                count(*) FILTER (WHERE created_at >= clock_timestamp() - {window_ms} * interval '1 millisecond') AS recent
         FROM game_events WHERE round_id = {id} GROUP BY actor"
    )
    .select()
    .await?;
    let mut by_actor = BTreeMap::new();
    for record in activity {
        let actor: String = record.try_get("actor")?;
        let last: Timestamp = record.try_get("last")?;
        let recent: i64 = record.try_get("recent")?;
        by_actor.insert(actor, (audit::label(last), recent));
    }
    let records = db::query!(
        "SELECT id, name, role, seat, created_at FROM users WHERE round_id = {id}
         ORDER BY role <> 'admin', role <> 'gm', seat NULLS LAST, name, id"
    )
    .select()
    .await?;
    let world = round.world_now();
    records
        .into_iter()
        .map(|record| {
            let role: String = record.try_get("role")?;
            let seat: Option<i64> = record.try_get("seat")?;
            let created: Timestamp = record.try_get("created_at")?;
            let realm = seat
                .and_then(|seat| u32::try_from(seat).ok())
                .and_then(|seat| world.players.get(&PlayerId(seat)).map(|player| player.name.clone()));
            let seen = realm.as_ref().and_then(|realm| by_actor.get(realm));
            Ok(Account {
                id: record.try_get("id")?,
                name: record.try_get("name")?,
                status: status(&role, seat).to_owned(),
                role,
                seat,
                since: audit::label(created),
                last_action: seen.map(|(last, _)| last.clone()),
                actions: seen.map_or(0, |(_, recent)| *recent),
                realm,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_follows_role_and_seat() {
        assert_eq!(status("admin", None), "Verwaltung");
        assert_eq!(status("admin", Some(1)), "Verwaltung");
        assert_eq!(status("gm", None), "Spielleitung");
        assert_eq!(status("spieler", Some(1)), "beigetreten");
        assert_eq!(status("spieler", None), "eingeladen");
    }
}
