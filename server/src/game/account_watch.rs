//! The detection of multiple accounts (Kat/L-10, ported from nova-imperium's
//! okf/features/account-watch.md): one switch for the whole server, marks of
//! salted address hashes per account and minute, contacts between accounts
//! (the commands of `polis_core::contacts`) and an hourly sweep that reports
//! two accounts with a contact and a shared address as one open case. Nobody
//! is ever suspended; the admin reads the cases in the tab „Mehrfachkonten“
//! and closes them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::{self, ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use hmac::{Hmac, KeyInit, Mac};
use laravel::db::{self, Transaction};
use laravel::time::{Timestamp, ToSpan};
use polis_core::contacts::Contact;
use polis_core::{GameMs, Param, Settings};
use serde::Serialize;
use sha2::Sha256;

use super::audit;
use crate::models::User;

/// The case kind the admin reads.
pub const KIND: &str = "Mehrfachkonten";
/// The name of the switch in `server_settings`.
const SWITCH: &str = "account_watch";
/// The value of the switch while the detection is on.
const ON: &str = "an";
/// The value of the switch while the detection is off.
const OFF: &str = "aus";

/// The audit action of a new case.
pub const CASE_ACTION: &str = "account.case";
/// The audit action of an admin's change.
pub const ADMIN_ACTION: &str = "admin.write";
/// The audit subject of the switch.
pub const SWITCH_SUBJECT: &str = "Erkennung von Mehrfachkonten";

// --- the salted hash of an address -------------------------------------------

/// The HMAC-SHA-256 of `address` under `salt`, in hex: the store keeps this,
/// never the address.
///
/// # Panics
///
/// Never: an HMAC takes a key of any length.
#[must_use]
#[allow(clippy::expect_used, reason = "an HMAC takes a key of any length")]
pub fn address_hash(salt: &[u8], address: &str) -> String {
    let mut signer = <Hmac<Sha256> as KeyInit>::new_from_slice(salt).expect("an HMAC takes a key of any length");
    signer.update(address.as_bytes());
    signer
        .finalize()
        .into_bytes()
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// The length of one random block of the salt: a UUID without dashes.
fn block() -> usize {
    laravel::str::uuid().simple().to_string().len()
}

fn broken(reason: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, format!("Salz der Adressen: {reason}"))
}

/// A salt of two random blocks.
fn fresh() -> String {
    format!("{}{}\n", laravel::str::uuid().simple(), laravel::str::uuid().simple())
}

fn read_salt(path: &Path) -> io::Result<Vec<u8>> {
    let text = std::fs::read_to_string(path)?;
    let salt = text.trim();
    if salt.len() < block() || !salt.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(broken("die Datei ist leer oder kaputt"));
    }
    Ok(salt.as_bytes().to_vec())
}

/// A new file only its owner may read and write (`0600` on Unix): the salt
/// is a secret of the server.
fn private_file(path: &Path) -> io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

/// Reads the salt file; makes it first, atomically, when it is missing (no
/// other process ever reads a half-written file). An empty or broken file is
/// an error, so a start stops instead of marking with a weak salt.
///
/// # Errors
///
/// Fails when the file cannot be read or made, is empty or is broken.
pub fn load_salt(path: &Path) -> io::Result<Vec<u8>> {
    if !path.exists() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let scratch = path.with_extension(format!("neu-{}", laravel::str::uuid().simple()));
        let mut file = private_file(&scratch)?;
        file.write_all(fresh().as_bytes())?;
        file.sync_all()?;
        let linked = std::fs::hard_link(&scratch, path);
        std::fs::remove_file(&scratch)?;
        match linked {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    read_salt(path)
}

/// Where the salt file lies: `storage/app/address-salt`.
fn salt_path() -> PathBuf {
    laravel::config().app.storage_path("app/address-salt")
}

static SALT: OnceLock<Vec<u8>> = OnceLock::new();

/// Loads the salt of this server at the start, so a broken file stops it.
///
/// # Errors
///
/// Fails when the salt file is empty, broken or cannot be made.
pub fn init() -> laravel::Result<()> {
    if SALT.get().is_none() {
        let salt = load_salt(&salt_path())?;
        let _ = SALT.set(salt);
    }
    Ok(())
}

/// The salt of this server.
///
/// # Errors
///
/// Fails when the salt file is empty, broken or cannot be made.
pub fn salt() -> laravel::Result<Vec<u8>> {
    init()?;
    SALT.get()
        .cloned()
        .ok_or_else(|| laravel::Error::from(broken("nicht geladen")))
}

// --- the pairs ------------------------------------------------------------

/// An account that acted from an address in a minute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The account.
    pub account: i64,
    /// The start of the minute, ms since the Unix epoch.
    pub minute_ms: i64,
    /// The salted hash of the address.
    pub address: String,
}

/// A command of one account that reached another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Touch {
    /// Who acted.
    pub from: i64,
    /// Whom it reached.
    pub to: i64,
    /// When, ms since the Unix epoch.
    pub at_ms: i64,
}

/// The pairs of accounts (lower id first) that share an address and have a
/// contact, both since `since_ms`.
#[must_use]
pub fn suspect_pairs(marks: &[Mark], touches: &[Touch], since_ms: i64) -> BTreeSet<(i64, i64)> {
    let mut by_address: BTreeMap<&str, BTreeSet<i64>> = BTreeMap::new();
    for mark in marks.iter().filter(|mark| mark.minute_ms >= since_ms) {
        by_address.entry(&mark.address).or_default().insert(mark.account);
    }
    let sharing: BTreeSet<(i64, i64)> = by_address
        .values()
        .flat_map(|accounts| {
            accounts
                .iter()
                .flat_map(move |first| accounts.range(first + 1..).map(move |second| (*first, *second)))
        })
        .collect();
    touches
        .iter()
        .filter(|touch| touch.at_ms >= since_ms && touch.from != touch.to)
        .map(|touch| (touch.from.min(touch.to), touch.from.max(touch.to)))
        .filter(|pair| sharing.contains(pair))
        .collect()
}

// --- the switch -------------------------------------------------------------

/// Whether the detection of multiple accounts is on (off by default).
///
/// # Errors
///
/// Fails when the store does.
pub async fn detection() -> laravel::Result<bool> {
    let name = SWITCH;
    let record = db::query!("SELECT value FROM server_settings WHERE name = {name}")
        .select_one()
        .await?;
    Ok(match record {
        Some(record) => record.try_get::<String>("value")? == ON,
        None => false,
    })
}

/// Switches the detection and logs it for the admin's round; nothing happens
/// (and nothing is logged) when it already stands so.
///
/// # Errors
///
/// Fails when the store does.
pub async fn set_detection(admin: &User, round: i64, active: bool) -> laravel::Result<()> {
    let before = detection().await?;
    if before == active {
        return Ok(());
    }
    store_detection(active).await?;
    let detail = format!("{} → {}", if before { ON } else { OFF }, if active { ON } else { OFF });
    audit::record(round, admin, ADMIN_ACTION, SWITCH_SUBJECT, &detail).await
}

/// Stores the switch without a log entry (the seeds of the tests).
///
/// # Errors
///
/// Fails when the store does.
pub async fn store_detection(active: bool) -> laravel::Result<()> {
    let (name, value) = (SWITCH, if active { ON } else { OFF });
    db::query!(
        "INSERT INTO server_settings (name, value, created_at, updated_at) VALUES ({name}, {value}, now(), now())
         ON CONFLICT (name) DO UPDATE SET value = {value}, updated_at = now()"
    )
    .insert()
    .await?;
    Ok(())
}

// --- marks and contacts ------------------------------------------------------

/// The length of a minute in ms.
fn minute_ms() -> i64 {
    i64::try_from(
        1.minute()
            .to_duration(laravel::time::SpanRelativeTo::days_are_24_hours())
            .map_or(0, |length| length.as_millis()),
    )
    .unwrap_or_default()
}

/// The length of `days` days in ms.
fn days_ms(days: i64) -> i64 {
    days.days()
        .to_duration(laravel::time::SpanRelativeTo::days_are_24_hours())
        .ok()
        .and_then(|length| i64::try_from(length.as_millis()).ok())
        .unwrap_or(i64::MAX)
}

fn wall_ms() -> i64 {
    laravel::now().timestamp().as_millisecond()
}

/// The start of the minute (of `step` ms) that holds `reading`, read from one
/// clock reading so a boundary between two readings cannot shift it.
fn minute_of(reading: i64, step: i64) -> i64 {
    reading - reading.rem_euclid(step.max(1))
}

/// Notes that `account` acted from `address` in this minute, one mark per
/// account, minute and address; only while the detection is on. Refused
/// actions count, too. The store keeps the salted hash, never the address.
///
/// # Errors
///
/// Fails when the salt or the store does.
pub async fn mark(account: i64, address: &str) -> laravel::Result<()> {
    let hash = address_hash(&salt()?, address);
    let step = minute_ms();
    let minute = minute_of(wall_ms(), step);
    let (name, on) = (SWITCH, ON);
    db::query!(
        "INSERT INTO account_marks (user_id, minute_ms, address)
         SELECT {account}, {minute}, {hash}
         WHERE (SELECT value FROM server_settings WHERE name = {name}) = {on}
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    Ok(())
}

/// Keeps the contact of an accepted command of the round, inside its
/// transaction; only while the detection is on.
///
/// # Errors
///
/// Fails when the store does.
pub async fn record_contact(transaction: &mut Transaction<'_>, round: i64, contact: Contact) -> laravel::Result<()> {
    let (from, to) = (i64::from(contact.from.0), i64::from(contact.to.0));
    let kind = contact.kind.label();
    let when = wall_ms();
    let (name, on) = (SWITCH, ON);
    db::query!(
        transaction,
        "INSERT INTO account_contacts (from_user, to_user, kind, at_ms)
         SELECT sender.id, receiver.id, {kind}, {when}
         FROM users sender, users receiver
         WHERE sender.round_id = {round} AND sender.seat = {from}
           AND receiver.round_id = {round} AND receiver.seat = {to}
           AND (SELECT value FROM server_settings WHERE name = {name}) = {on}"
    )
    .insert()
    .await?;
    Ok(())
}

// --- the sweep ---------------------------------------------------------------

/// The numbers of the sweep from the newest round (the defaults without one):
/// the window and the days closed cases are kept.
async fn numbers() -> laravel::Result<(i64, i64)> {
    let newest = db::query!("SELECT id FROM rounds ORDER BY id DESC LIMIT 1")
        .select_one()
        .await?;
    let Some(newest) = newest else {
        let settings = Settings::defaults();
        return Ok((
            settings.value(Param::WatchWindowDays, GameMs(0)),
            settings.value(Param::WatchCaseDays, GameMs(0)),
        ));
    };
    let round = Box::pin(super::load(newest.try_get("id")?)).await?;
    Ok((round.value(Param::WatchWindowDays), round.value(Param::WatchCaseDays)))
}

/// One contact not yet reported.
struct Fresh {
    id: i64,
    touch: Touch,
}

/// The sweep, hourly: reports pairs with a contact and a shared address within
/// the window as one open case each, counts newly reported contacts, deletes
/// what is older than the window and closed cases after their days. While the
/// detection is off it only deletes.
///
/// # Errors
///
/// Fails when the store does.
pub async fn sweep() -> laravel::Result<()> {
    let (window, case_days) = numbers().await?;
    let moment = wall_ms();
    let since = moment - days_ms(window);
    let forget = moment - days_ms(case_days);
    let active = detection().await?;
    db::transaction(async |transaction| {
        let guard = SWITCH;
        db::query!(transaction, "SELECT pg_advisory_xact_lock(hashtext({guard}))")
            .select()
            .await?;
        if active {
            report(transaction, since).await?;
        }
        db::query!(transaction, "DELETE FROM account_marks WHERE minute_ms < {since}")
            .update()
            .await?;
        db::query!(
            transaction,
            "UPDATE account_cases SET closed_ms = {moment} WHERE closed_ms IS NULL AND (account_a IS NULL OR account_b IS NULL)"
        )
        .update()
        .await?;
        db::query!(transaction, "DELETE FROM account_cases WHERE closed_ms IS NOT NULL AND closed_ms < {forget}")
            .update()
            .await?;
        db::query!(transaction, "DELETE FROM account_contacts WHERE at_ms < {since}")
            .update()
            .await?;
        Ok(())
    })
    .await
}

async fn report(transaction: &mut Transaction<'_>, since: i64) -> laravel::Result<()> {
    let records = db::query!(
        transaction,
        "SELECT id, from_user, to_user, at_ms FROM account_contacts
         WHERE case_id IS NULL AND at_ms >= {since} AND from_user <> to_user ORDER BY at_ms, id"
    )
    .select()
    .await?;
    let mut fresh = Vec::with_capacity(records.len());
    for record in &records {
        let (from, to, at_ms) = (
            record.try_get("from_user")?,
            record.try_get("to_user")?,
            record.try_get("at_ms")?,
        );
        fresh.push(Fresh {
            id: record.try_get("id")?,
            touch: Touch { from, to, at_ms },
        });
    }
    if fresh.is_empty() {
        return Ok(());
    }
    let rows = db::query!(
        transaction,
        "SELECT user_id, minute_ms, address FROM account_marks
         WHERE minute_ms >= {since}
           AND user_id IN (SELECT from_user FROM account_contacts WHERE case_id IS NULL AND at_ms >= {since}
                           UNION SELECT to_user FROM account_contacts WHERE case_id IS NULL AND at_ms >= {since})"
    )
    .select()
    .await?;
    let mut marks = Vec::with_capacity(rows.len());
    for record in &rows {
        marks.push(Mark {
            account: record.try_get("user_id")?,
            minute_ms: record.try_get("minute_ms")?,
            address: record.try_get("address")?,
        });
    }
    let touches: Vec<Touch> = fresh.iter().map(|contact| contact.touch.clone()).collect();
    for (first, second) in suspect_pairs(&marks, &touches, since) {
        let ours: Vec<&Fresh> = fresh
            .iter()
            .filter(|contact| {
                (
                    contact.touch.from.min(contact.touch.to),
                    contact.touch.from.max(contact.touch.to),
                ) == (first, second)
            })
            .collect();
        open_or_count(transaction, (first, second), &ours).await?;
    }
    Ok(())
}

/// Adds the new contacts of a pair to its open case, or opens one (and logs it).
async fn open_or_count(transaction: &mut Transaction<'_>, pair: (i64, i64), ours: &[&Fresh]) -> laravel::Result<()> {
    let (first, second) = pair;
    let (Some(earliest), Some(latest)) = (ours.first(), ours.last()) else {
        return Ok(());
    };
    let (begin, end) = (earliest.touch.at_ms, latest.touch.at_ms);
    let count = i32::try_from(ours.len()).unwrap_or(i32::MAX);
    let open = db::query!(
        transaction,
        "SELECT id FROM account_cases WHERE account_a = {first} AND account_b = {second} AND closed_ms IS NULL"
    )
    .select_one()
    .await?;
    let case: i64 = if let Some(open) = open {
        let case: i64 = open.try_get("id")?;
        db::query!(
            transaction,
            "UPDATE account_cases SET times = times + {count}, last_ms = GREATEST(last_ms, {end}) WHERE id = {case}"
        )
        .update()
        .await?;
        case
    } else {
        let created = db::query!(
            transaction,
            "INSERT INTO account_cases (account_a, account_b, times, first_ms, last_ms)
             VALUES ({first}, {second}, {count}, {begin}, {end}) RETURNING id"
        )
        .insert_returning()
        .await?;
        let case: i64 = created.map_or(Ok(0), |created| created.try_get("id"))?;
        log_case(transaction, first, second).await?;
        case
    };
    for contact in ours {
        let id = contact.id;
        db::query!(
            transaction,
            "UPDATE account_contacts SET case_id = {case} WHERE id = {id}"
        )
        .update()
        .await?;
    }
    Ok(())
}

/// The entry of the system for a new case, in the round of the first account.
async fn log_case(transaction: &mut Transaction<'_>, first: i64, second: i64) -> laravel::Result<()> {
    let records = db::query!(
        transaction,
        "SELECT name, round_id FROM users WHERE id IN ({first}, {second}) ORDER BY id"
    )
    .select()
    .await?;
    let mut names = Vec::new();
    let mut round = None;
    for record in &records {
        names.push(record.try_get::<String>("name")?);
        round = round.or(record.try_get::<Option<i64>>("round_id")?);
    }
    if let Some(round) = round {
        let detail = format!("{} teilen eine Adresse und hatten Kontakt", names.join(" und "));
        audit::record_system(transaction, round, "System", CASE_ACTION, KIND, &detail).await?;
    }
    Ok(())
}

// --- the cases ----------------------------------------------------------------

/// A contact in a case as the admin reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ContactLine {
    /// Who acted.
    pub from: String,
    /// Whom it reached.
    #[serde(rename = "to")]
    pub receiver: String,
    /// How, such as „Börsenhandel“.
    pub kind: String,
    /// When (UTC).
    pub when: String,
}

/// An open case as the admin reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Case {
    /// The case.
    pub id: i64,
    /// Always „Mehrfachkonten“.
    pub kind: String,
    /// The names of the two accounts.
    pub accounts: (String, String),
    /// The first contact (UTC).
    pub first: String,
    /// The last contact (UTC).
    pub last: String,
    /// How many contacts were reported.
    pub times: i64,
    /// The contacts still kept.
    pub contacts: Vec<ContactLine>,
}

fn label(moment_ms: i64) -> String {
    Timestamp::from_millisecond(moment_ms).map_or_else(|_| String::new(), audit::label)
}

/// The open cases, the most recent first.
///
/// # Errors
///
/// Fails when the store does.
pub async fn open_cases() -> laravel::Result<Vec<Case>> {
    let records = db::query!(
        "SELECT c.id, c.times, c.first_ms, c.last_ms, a.name AS name_a, b.name AS name_b
         FROM account_cases c
         JOIN users a ON a.id = c.account_a JOIN users b ON b.id = c.account_b
         WHERE c.closed_ms IS NULL ORDER BY c.last_ms DESC, c.id DESC"
    )
    .select()
    .await?;
    let lines = db::query!(
        "SELECT x.case_id, f.name AS from_name, t.name AS to_name, x.kind, x.at_ms
         FROM account_contacts x JOIN users f ON f.id = x.from_user JOIN users t ON t.id = x.to_user
         WHERE x.case_id IN (SELECT id FROM account_cases WHERE closed_ms IS NULL) ORDER BY x.at_ms, x.id"
    )
    .select()
    .await?;
    let mut contacts: BTreeMap<i64, Vec<ContactLine>> = BTreeMap::new();
    for line in &lines {
        contacts.entry(line.try_get("case_id")?).or_default().push(ContactLine {
            from: line.try_get("from_name")?,
            receiver: line.try_get("to_name")?,
            kind: line.try_get("kind")?,
            when: label(line.try_get("at_ms")?),
        });
    }
    records
        .iter()
        .map(|record| {
            let id: i64 = record.try_get("id")?;
            Ok(Case {
                id,
                kind: KIND.to_owned(),
                accounts: (record.try_get("name_a")?, record.try_get("name_b")?),
                first: label(record.try_get("first_ms")?),
                last: label(record.try_get("last_ms")?),
                times: record.try_get("times")?,
                contacts: contacts.remove(&id).unwrap_or_default(),
            })
        })
        .collect()
}

/// Closes an open case for the admin and logs it; `None` when there is none.
///
/// # Errors
///
/// Fails when the store does.
pub async fn close(admin: &User, round: i64, case: i64) -> laravel::Result<Option<(String, String)>> {
    let moment = wall_ms();
    // Under the lock of the sweep: a sweep that already read the case open
    // never counts new contacts into it after it closed.
    let closed = db::transaction(async |transaction| {
        let guard = SWITCH;
        db::query!(transaction, "SELECT pg_advisory_xact_lock(hashtext({guard}))")
            .select()
            .await?;
        db::query!(
            transaction,
            "UPDATE account_cases SET closed_ms = {moment} WHERE id = {case} AND closed_ms IS NULL
             RETURNING (SELECT name FROM users WHERE id = account_a) AS name_a,
                       (SELECT name FROM users WHERE id = account_b) AS name_b"
        )
        .insert_returning()
        .await
    })
    .await?;
    let Some(closed) = closed else {
        return Ok(None);
    };
    let names = (
        closed.try_get::<Option<String>>("name_a")?.unwrap_or_default(),
        closed.try_get::<Option<String>>("name_b")?.unwrap_or_default(),
    );
    let detail = format!("Erledigt: {} und {}", names.0, names.1);
    audit::record(round, admin, ADMIN_ACTION, KIND, &detail).await?;
    Ok(Some(names))
}

#[cfg(test)]
mod tests {
    use super::minute_of;

    #[test]
    fn a_mark_falls_on_the_start_of_its_minute() {
        assert_eq!(minute_of(59_999, 60_000), 0);
        assert_eq!(minute_of(60_000, 60_000), 60_000);
        assert_eq!(minute_of(125_500, 60_000), 120_000);
    }

    #[test]
    fn a_broken_step_counts_every_millisecond() {
        assert_eq!(minute_of(125_500, 0), 125_500);
    }
}
