//! The bridge between the rules of `polis-core` and the store: a round lives
//! in one record of `rounds` (clock, world, settings); every command locks the
//! record, applies the rules at the current game time and appends the events in
//! the same transaction (okf/architecture/system.md, „Events as the source“).
//! After the commit the browsers of the round are told over the websocket.

pub mod accounts;
pub mod audit;
pub mod clock;
pub mod map;
pub mod notices;
pub mod numbers;
pub mod rounds;
pub mod seeds;
pub mod windows;

use laravel::db::{self, Transaction};
use laravel::time::{SignedDuration, Span, SpanRelativeTo, SpanRound, Unit};
use polis_core::clock::GameClock;
use polis_core::{Command, Event, EventKind, GameMs, Param, PlayerId, Refusal, Settings, World};
use serde::de::DeserializeOwned;

use crate::events::RoundChanged;

/// The state of a running round.
pub const RUNNING: &str = "running";
/// The state after „Runde abschließen“: archived, the game goes on in it.
pub const CLOSED: &str = "closed";
/// The state after „Neue Runde“: archived, nobody plays in it any more.
pub const ENDED: &str = "ended";

/// A round as the store holds it.
#[derive(Clone, Debug)]
pub struct Round {
    /// The record id.
    pub id: i64,
    /// `running`, `closed` or `ended`.
    pub state: String,
    /// The wall time of the start, ms since the Unix epoch.
    pub started_ms: i64,
    /// The first round of the line of rounds this one belongs to.
    pub realm: i64,
    /// The number of the round in its line (1, 2, …).
    pub number: i64,
    /// The wall time of „Runde abschließen“, ms since the Unix epoch.
    pub closed_ms: Option<i64>,
    /// The game clock.
    pub clock: GameClock,
    /// The world, settled up to its last command.
    pub world: World,
    /// The numbers with every change.
    pub settings: Settings,
}

impl Round {
    /// Whether the game goes on in the round: running, or closed but not yet
    /// followed by a new round (numbers that are not live wait).
    #[must_use]
    pub fn in_play(&self) -> bool {
        self.state != ENDED
    }

    /// Whether the round is archived (closed or ended).
    #[must_use]
    pub fn is_archived(&self) -> bool {
        self.state != RUNNING
    }

    /// The wall time since the start, in ms.
    #[must_use]
    pub fn wall(&self) -> i64 {
        laravel::now().timestamp().as_millisecond() - self.started_ms
    }

    /// The game time now; a paused clock needs no wall time.
    #[must_use]
    pub fn game_time(&self) -> GameMs {
        self.clock.frozen.unwrap_or_else(|| self.clock.game_time(self.wall()))
    }

    /// The world as it stands now.
    #[must_use]
    pub fn world_now(&self) -> World {
        self.world.as_of(&self.settings, self.game_time())
    }

    /// The value of a number now.
    #[must_use]
    pub fn value(&self, param: Param) -> i64 {
        self.settings.value(param, self.game_time())
    }

    /// A fresh round at game time 0 with the default numbers, for tests.
    #[cfg(test)]
    #[must_use]
    pub fn for_tests() -> Self {
        Self {
            id: 1,
            state: RUNNING.to_owned(),
            started_ms: 0,
            realm: 1,
            number: 1,
            closed_ms: None,
            clock: GameClock::default(),
            world: World::default(),
            settings: Settings::defaults(),
        }
    }

    /// The name of a seat.
    #[must_use]
    pub fn name_of(&self, seat: PlayerId) -> String {
        self.world
            .players
            .get(&seat)
            .map_or_else(|| format!("Spieler {}", seat.0), |player| player.name.clone())
    }
}

/// Game time as people read it, to the second: „1d 2h 5m 3s“.
#[must_use]
pub fn game_time_label(moment: GameMs) -> String {
    let whole = SignedDuration::from_secs(SignedDuration::from_millis(moment.0).as_secs());
    let rounding = SpanRound::new()
        .largest(Unit::Day)
        .relative(SpanRelativeTo::days_are_24_hours());
    Span::try_from(whole)
        .and_then(|span| span.round(rounding))
        .map_or_else(|_| format!("{whole:#}"), |span| format!("{span:#}"))
}

/// Reads a span such as `1h` or `2d 3h` as ms of game time (a day is 24 hours).
#[must_use]
pub fn parse_span(text: &str) -> Option<i64> {
    let span: Span = text.trim().parse().ok()?;
    let length = span.to_duration(SpanRelativeTo::days_are_24_hours()).ok()?;
    i64::try_from(length.as_millis()).ok()
}

/// Starts a fresh round with the default numbers, beginning now; it is the
/// first round of a new line.
///
/// # Errors
///
/// Fails when the store does.
pub async fn start_round() -> laravel::Result<i64> {
    db::transaction(async |transaction| insert_round(transaction, None, &Settings::defaults()).await).await
}

/// Inserts a running round that starts now: the next one after `previous`
/// (its line, its number plus one), or the first of a new line.
///
/// # Errors
///
/// Fails when the store does.
pub async fn insert_round(
    transaction: &mut Transaction<'_>,
    previous: Option<&Round>,
    settings: &Settings,
) -> laravel::Result<i64> {
    let started_ms = laravel::now().timestamp().as_millisecond();
    let state = RUNNING;
    let clock = serde_json::to_value(GameClock::default())?;
    let world = serde_json::to_value(World::default())?;
    let settings = serde_json::to_value(settings)?;
    let number = previous.map_or(1, |round| round.number + 1);
    let id = db::query!(
        transaction,
        "INSERT INTO rounds (state, started_ms, number, clock, world, settings, created_at, updated_at)
         VALUES ({state}, {started_ms}, {number}, {clock}, {world}, {settings}, now(), now()) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .ok_or_else(|| laravel::Error::msg("no round id"))?;
    let realm = previous.map_or(id, |round| round.realm);
    db::query!(transaction, "UPDATE rounds SET realm_id = {realm} WHERE id = {id}")
        .update()
        .await?;
    Ok(id)
}

/// Reads a round without locking it.
///
/// # Errors
///
/// Fails when the round does not exist or the store fails.
pub async fn load(id: i64) -> laravel::Result<Round> {
    let record = db::query!(
        "SELECT id, state, started_ms, realm_id, number, closed_ms, clock, world, settings FROM rounds WHERE id = {id}"
    )
    .select_one()
    .await?
    .ok_or_else(|| laravel::abort(laravel::prelude::StatusCode::NOT_FOUND))?;
    decode(&record)
}

/// Reads a round and locks its record until the transaction ends.
///
/// # Errors
///
/// Fails when the round does not exist or the store fails.
pub async fn lock(transaction: &mut Transaction<'_>, id: i64) -> laravel::Result<Round> {
    let record = db::query!(
        transaction,
        "SELECT id, state, started_ms, realm_id, number, closed_ms, clock, world, settings FROM rounds WHERE id = {id} FOR UPDATE"
    )
    .select_one()
    .await?
    .ok_or_else(|| laravel::abort(laravel::prelude::StatusCode::NOT_FOUND))?;
    decode(&record)
}

/// Writes clock, world and settings of a locked round back.
///
/// # Errors
///
/// Fails when the store does.
pub async fn save(transaction: &mut Transaction<'_>, round: &Round) -> laravel::Result<()> {
    let id = round.id;
    let clock = serde_json::to_value(round.clock)?;
    let world = serde_json::to_value(&round.world)?;
    let settings = serde_json::to_value(&round.settings)?;
    db::query!(
        transaction,
        "UPDATE rounds SET clock = {clock}, world = {world}, settings = {settings}, updated_at = now() WHERE id = {id}"
    )
    .update()
    .await?;
    Ok(())
}

/// Applies a command of a player at the current game time, stores the events
/// and tells the browsers of the round. A refusal of the rules changes nothing.
///
/// # Errors
///
/// Fails when the store does.
pub async fn play(round_id: i64, command: Command) -> laravel::Result<Result<Vec<Event>, Refusal>> {
    let outcome = db::transaction(async |transaction| {
        let mut round = lock(transaction, round_id).await?;
        let moment = round.game_time();
        let events = match round.world.apply(&round.settings, moment, &command) {
            Ok(events) => events,
            Err(refusal) => return Ok(Err(refusal)),
        };
        save(transaction, &round).await?;
        for event in &events {
            append(transaction, &round, event).await?;
        }
        Ok(Ok((events, round)))
    })
    .await?;
    let (events, round) = match outcome {
        Ok(done) => done,
        Err(refusal) => return Ok(Err(refusal)),
    };
    for event in &events {
        announce(round_id, Some(describe(&round, event).1)).await?;
    }
    Ok(Ok(events))
}

/// Tells the browsers of a round that something changed.
///
/// # Errors
///
/// Fails when the websocket server refuses the message.
pub async fn announce(round: i64, notice: Option<String>) -> laravel::Result<()> {
    RoundChanged { round, notice }.dispatch().await
}

/// The action and the German sentence of an event, for the log and the feed.
#[must_use]
pub fn describe(round: &Round, event: &Event) -> (&'static str, String) {
    match &event.kind {
        EventKind::Joined { name, .. } => ("Beitritt", format!("{name} ist der Runde beigetreten")),
        EventKind::Built {
            player,
            building,
            level,
            cost,
        } => (
            "Bau",
            format!(
                "{} baut {} (Stufe {level}) für {cost} Erz",
                round.name_of(*player),
                building.label()
            ),
        ),
        EventKind::Founded { player, world } => (
            "Gründung",
            format!(
                "{} gründet ein Reich auf {}",
                round.name_of(*player),
                world_name(round, *world)
            ),
        ),
        EventKind::Raised {
            player,
            world,
            facility,
            level,
            price,
        } => (
            "Bau",
            format!(
                "{} baut {} auf {} aus (Stufe {level}) für {} Adamant und {} Psikristall",
                round.name_of(*player),
                facility.label(),
                world_name(round, *world),
                price.adamant,
                price.psikristall
            ),
        ),
        EventKind::WorkshopPlaced {
            player,
            world,
            good,
            cost,
        } => (
            "Werkstatt",
            format!(
                "{} baut auf {} eine {} für {} ({cost} Adamant)",
                round.name_of(*player),
                world_name(round, *world),
                good.workshop().unwrap_or_default(),
                good.label()
            ),
        ),
        EventKind::WorkshopCleared { player, world, good } => (
            "Werkstatt",
            format!(
                "{} baut auf {} die {} für {} ab",
                round.name_of(*player),
                world_name(round, *world),
                good.workshop().unwrap_or_default(),
                good.label()
            ),
        ),
        EventKind::Standing { player, stock, mines } => (
            "Endstand",
            format!(
                "{} schließt mit {stock} Erz und {mines} Minen ab",
                round.name_of(*player)
            ),
        ),
        EventKind::Closed { participants } => (
            "Rundenende",
            format!("Runde {} abgeschlossen, {participants} Teilnehmer", round.number),
        ),
        _ => ("Ereignis", format!("Ereignis {}", event.seq)),
    }
}

fn world_name(round: &Round, place: polis_core::Place) -> String {
    round
        .world
        .universe
        .planets
        .get(&place)
        .map_or_else(|| place.to_string(), |planet| planet.name.clone())
}

fn actor_of(round: &Round, event: &Event) -> String {
    match &event.kind {
        EventKind::Joined { name, .. } => name.clone(),
        EventKind::Built { player, .. }
        | EventKind::Standing { player, .. }
        | EventKind::Founded { player, .. }
        | EventKind::Raised { player, .. }
        | EventKind::WorkshopPlaced { player, .. }
        | EventKind::WorkshopCleared { player, .. } => round.name_of(*player),
        _ => String::new(),
    }
}

/// Appends an event of `round` to `game_events`.
///
/// # Errors
///
/// Fails when the store does.
pub async fn append(transaction: &mut Transaction<'_>, round: &Round, event: &Event) -> laravel::Result<()> {
    let round_id = round.id;
    let number = i64::try_from(event.seq).unwrap_or(i64::MAX);
    let happened = event.happened.0;
    let version = i64::try_from(event.settings_version).unwrap_or(i64::MAX);
    let actor = actor_of(round, event);
    let (action, detail) = describe(round, event);
    let payload = serde_json::to_value(&event.kind)?;
    db::query!(
        transaction,
        "INSERT INTO game_events (round_id, seq, happened_ms, settings_version, actor, action, detail, payload, created_at)
         VALUES ({round_id}, {number}, {happened}, {version}, {actor}, {action}, {detail}, {payload}, clock_timestamp())"
    )
    .insert()
    .await?;
    Ok(())
}

fn decode(record: &db::Row) -> laravel::Result<Round> {
    Ok(Round {
        id: record.try_get("id")?,
        state: record.try_get("state")?,
        started_ms: record.try_get("started_ms")?,
        realm: record
            .try_get::<Option<i64>>("realm_id")?
            .unwrap_or(record.try_get("id")?),
        number: record.try_get("number")?,
        closed_ms: record.try_get("closed_ms")?,
        clock: json(record, "clock")?,
        world: json(record, "world")?,
        settings: json(record, "settings")?,
    })
}

fn json<T: DeserializeOwned>(record: &db::Row, column: &str) -> laravel::Result<T> {
    let value: serde_json::Value = record.try_get(column)?;
    Ok(serde_json::from_value(value)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_time_reads_in_days_hours_minutes_and_seconds() {
        assert_eq!(game_time_label(GameMs(0)), "0s");
        assert_eq!(game_time_label(GameMs(1_999)), "1s");
        assert_eq!(game_time_label(GameMs(93_784_000)), "1d 2h 3m 4s");
    }

    #[test]
    fn spans_are_read_as_game_ms() {
        assert_eq!(parse_span(" 1h "), Some(3_600_000));
        assert_eq!(parse_span("2d 3h"), Some(183_600_000));
        assert_eq!(parse_span("bald"), None);
    }
}
