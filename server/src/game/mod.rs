//! The bridge between the rules of `polis-core` and the store: a round lives
//! in one record of `rounds` (clock, settings, a snapshot of the world);
//! every command locks the record, applies the rules at the current game time
//! and appends the command and its events in the same transaction
//! (okf/architecture/system.md, „Events as the source“). The world is not
//! written per command: every node keeps the world of a round in memory,
//! checked against the version of the record, and rebuilds it from the
//! snapshot and the commands after it (okf/architecture/ha.md). The world
//! leader writes a new snapshot every N events (`ha.snapshot_events`).
//! After the commit the browsers of the round are told over the websocket.

pub mod account;
pub mod account_watch;
pub mod accounts;
pub mod audit;
pub mod clock;
pub mod fleets;
pub mod intel;
pub mod leader;
pub mod map;
pub mod menu;
pub mod notices;
pub mod numbers;
pub mod overview;
pub mod rounds;
pub mod seeds;
pub mod windows;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use laravel::db::{self, Transaction};
use laravel::time::{SignedDuration, Span, SpanRelativeTo, SpanRound, Unit};
use polis_core::clock::GameClock;
use polis_core::trade::TradeEvent;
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
    /// A key of the round unique across stores, for the worlds in memory.
    pub world_key: String,
    /// The number of commands stored so far: the version of the world.
    pub version: i64,
    /// The number of the last event.
    pub last_event: i64,
    /// The version the stored snapshot of the world belongs to.
    pub snapshot_version: i64,
    /// The number of the last event in the stored snapshot.
    pub snapshot_seq: i64,
    /// The game time and the world held for a page that
    /// reads it many times (`Round::pinned`); `None` computes it per call.
    pub present: Option<(GameMs, Arc<World>)>,
}

/// The worlds this node holds in memory, by round, with their version.
/// Shared, so that the lock is held only to take a handle, never to copy a
/// world (load run).
static WORLDS: LazyLock<Mutex<Held>> = LazyLock::new(|| Mutex::new(BTreeMap::new()));

/// The worlds in memory by round key: version and world.
type Held = BTreeMap<String, (i64, Arc<World>)>;

/// How often this node copied a whole world: held in memory, taken out of
/// memory or brought to the present for a page. A copy costs milliseconds
/// at 2,000 players; the cost check (server/tests/costs.rs) counts them per
/// request, as a count does not depend on the speed of the machine.
static WORLD_COPIES: AtomicU64 = AtomicU64::new(0);

/// The worlds this node copied since it started (see [`WORLD_COPIES`]).
#[must_use]
pub fn world_copies() -> u64 {
    WORLD_COPIES.load(Ordering::Relaxed)
}

fn copied() {
    WORLD_COPIES.fetch_add(1, Ordering::Relaxed);
}

/// The world held in memory for a round, if it is not newer than `version`,
/// with its own version: a node that missed some commands of other nodes
/// replays only those.
fn cached(round: &str, version: i64) -> Option<(i64, World)> {
    let held = {
        let worlds = WORLDS.lock().unwrap_or_else(PoisonError::into_inner);
        worlds.get(round).filter(|entry| entry.0 <= version).cloned()
    };
    held.map(|(held_version, world)| {
        copied();
        (held_version, Arc::unwrap_or_clone(world))
    })
}

/// Keeps a committed world in memory, unless a newer one is there already.
pub fn keep(round: &str, version: i64, world: &World) {
    let newer = |worlds: &Held| worlds.get(round).is_none_or(|entry| entry.0 < version);
    if !newer(&WORLDS.lock().unwrap_or_else(PoisonError::into_inner)) {
        return;
    }
    copied();
    let copy = Arc::new(world.clone());
    let mut worlds = WORLDS.lock().unwrap_or_else(PoisonError::into_inner);
    if newer(&worlds) {
        worlds.insert(round.to_owned(), (version, copy));
    }
}

/// Forgets every world held in memory, as a freshly started node has none.
pub fn forget_worlds() {
    WORLDS.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

/// The default numbers with the stage floor on the last stage: the tests of
/// the systems play the whole game, not the first hours.
#[cfg(test)]
fn every_stage_open() -> Settings {
    let mut settings = Settings::defaults();
    let last = i64::try_from(polis_core::stages::LAST).unwrap_or_default();
    let _ = settings.change(Param::StageFloor, last, GameMs(0), false);
    settings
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
        if let Some((moment, _)) = &self.present {
            return *moment;
        }
        self.clock.frozen.unwrap_or_else(|| self.clock.game_time(self.wall()))
    }

    /// The world as it stands now.
    #[must_use]
    pub fn world_now(&self) -> Arc<World> {
        self.present.as_ref().map_or_else(
            || {
                copied();
                Arc::new(self.world.as_of(&self.settings, self.game_time()))
            },
            |(_, world)| Arc::clone(world),
        )
    }

    /// The round with its game time held at now and the world of
    /// that moment computed once: every view and notice of one page then
    /// shares it instead of copying and advancing the world again (load run,
    /// okf/architecture/ha.md). Only for reading: the stored world stays.
    #[must_use]
    pub fn pinned(mut self) -> Self {
        let moment = self.game_time();
        copied();
        self.present = Some((moment, Arc::new(self.world.as_of(&self.settings, moment))));
        self
    }

    /// The value of a number now.
    #[must_use]
    pub fn value(&self, param: Param) -> i64 {
        self.settings.value(param, self.game_time())
    }

    /// What the standing mechanic `param` costs `seat` now in `world` (the
    /// world of now): scaled with the economy (#167).
    #[must_use]
    pub fn price(&self, world: &World, seat: PlayerId, param: Param) -> i64 {
        polis_core::pricing::price(world, &self.settings, self.game_time(), seat, param)
    }

    /// A fresh round at game time 0 with the default numbers (every stage
    /// open, so the old tests see the whole menu and map), for tests.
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
            // every stage open, as the old scenarios of the tests play
            settings: every_stage_open(),
            world_key: String::new(),
            version: 0,
            last_event: 0,
            snapshot_version: 0,
            snapshot_seq: 0,
            present: None,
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
    let world_key = laravel::str::uuid().to_string();
    let id = db::query!(
        transaction,
        "INSERT INTO rounds (state, started_ms, number, clock, world, settings, world_key, created_at, updated_at)
         VALUES ({state}, {started_ms}, {number}, {clock}, {world}, {settings}, {world_key}, now(), now()) RETURNING id"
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
    let record = db::query!("SELECT id, state, started_ms, realm_id, number, closed_ms, clock, settings, version, seq, snapshot_version, snapshot_seq, world_key FROM rounds WHERE id = {id}")
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(laravel::prelude::StatusCode::NOT_FOUND))?;
    let mut round = decode(&record)?;
    if let Some((held, world)) = cached(&round.world_key, round.version)
        && held == round.version
    {
        round.world = world;
        return Ok(round);
    }
    let rebuilt = db::transaction(async |transaction| {
        let record = db::query!(transaction, "SELECT id, state, started_ms, realm_id, number, closed_ms, clock, settings, version, seq, snapshot_version, snapshot_seq, world_key FROM rounds WHERE id = {id}")
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(laravel::prelude::StatusCode::NOT_FOUND))?;
        let mut round = decode(&record)?;
        round.world = world_of(transaction, &round).await?;
        Ok(round)
    })
    .await?;
    keep(&rebuilt.world_key, rebuilt.version, &rebuilt.world);
    Ok(rebuilt)
}

/// The newest running round without its world: enough for its numbers
/// (the login reads them before it knows an account, issue #169).
///
/// # Errors
///
/// Fails when the store does.
pub async fn newest_running() -> laravel::Result<Option<Round>> {
    let state = RUNNING;
    let record = db::query!("SELECT id, state, started_ms, realm_id, number, closed_ms, clock, settings, version, seq, snapshot_version, snapshot_seq, world_key FROM rounds WHERE state = {state} ORDER BY id DESC LIMIT 1")
        .select_one()
        .await?;
    record.as_ref().map(decode).transpose()
}

/// Reads a round and locks its record until the transaction ends.
///
/// # Errors
///
/// Fails when the round does not exist or the store fails.
pub async fn lock(transaction: &mut Transaction<'_>, id: i64) -> laravel::Result<Round> {
    let record = db::query!(transaction, "SELECT id, state, started_ms, realm_id, number, closed_ms, clock, settings, version, seq, snapshot_version, snapshot_seq, world_key FROM rounds WHERE id = {id} FOR UPDATE")
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(laravel::prelude::StatusCode::NOT_FOUND))?;
    let mut round = decode(&record)?;
    // Boxed: catching up the world is the largest future of a request, and
    // every transaction that locks a round would carry it (large_futures).
    round.world = Box::pin(world_of(transaction, &round)).await?;
    Ok(round)
}

/// Reads clock, settings and versions of a round, without its world and
/// without locking it.
///
/// # Errors
///
/// Fails when the round does not exist or the store fails.
pub async fn peek(transaction: &mut Transaction<'_>, id: i64) -> laravel::Result<Round> {
    let record = db::query!(
        transaction,
        "SELECT id, state, started_ms, realm_id, number, closed_ms, clock, settings, version, seq, snapshot_version, snapshot_seq, world_key FROM rounds WHERE id = {id}"
    )
    .select_one()
    .await?
    .ok_or_else(|| laravel::abort(laravel::prelude::StatusCode::NOT_FOUND))?;
    decode(&record)
}

/// The world of `round` at its version: the one in memory brought up to
/// date, otherwise rebuilt.
async fn world_of(transaction: &mut Transaction<'_>, round: &Round) -> laravel::Result<World> {
    match cached(&round.world_key, round.version) {
        Some((held, world)) => catch_up(transaction, round, held, world).await,
        None => rebuild(transaction, round).await,
    }
}

/// The world of `round` at its version: the snapshot and every command after
/// it, each with the numbers it was computed with.
///
/// # Errors
///
/// Fails when the store does or a stored command no longer applies.
pub async fn rebuild(transaction: &mut Transaction<'_>, round: &Round) -> laravel::Result<World> {
    let id = round.id;
    let snapshot = db::query!(
        transaction,
        "SELECT world, version FROM round_snapshots WHERE round_id = {id}"
    )
    .select_one()
    .await?;
    if let Some(record) = snapshot {
        let world: World = json(&record, "world")?;
        let from: i64 = record.try_get("version")?;
        return catch_up(transaction, round, from, world).await;
    }
    let record = db::query!(
        transaction,
        "SELECT world, snapshot_version FROM rounds WHERE id = {id}"
    )
    .select_one()
    .await?
    .ok_or_else(|| laravel::abort(laravel::prelude::StatusCode::NOT_FOUND))?;
    let world: World = json(&record, "world")?;
    let from: i64 = record.try_get("snapshot_version")?;
    catch_up(transaction, round, from, world).await
}

/// Applies the stored commands after version `from` up to the version of
/// `round` to `world`.
async fn catch_up(
    transaction: &mut Transaction<'_>,
    round: &Round,
    from: i64,
    mut world: World,
) -> laravel::Result<World> {
    if from == round.version {
        return Ok(world);
    }
    let id = round.id;
    let until = round.version;
    let commands = db::query!(
        transaction,
        "SELECT moment_ms, settings_version, command FROM round_commands
         WHERE round_id = {id} AND version > {from} AND version <= {until} ORDER BY version"
    )
    .select()
    .await?;
    for stored in &commands {
        let moment = GameMs(stored.try_get("moment_ms")?);
        let version: i64 = stored.try_get("settings_version")?;
        let command: Command = json(stored, "command")?;
        let settings = round.settings.until_version(u64::try_from(version).unwrap_or_default());
        world
            .apply(&settings, moment, &command)
            .map_err(|refusal| laravel::Error::msg(format!("Wiederaufbau: {refusal}")))?;
    }
    Ok(world)
}

/// Writes clock and settings of a locked round back. The world is not
/// written: it changes by commands only.
///
/// # Errors
///
/// Fails when the store does.
pub async fn save(transaction: &mut Transaction<'_>, round: &Round) -> laravel::Result<()> {
    let id = round.id;
    let clock = serde_json::to_value(round.clock)?;
    let settings = serde_json::to_value(&round.settings)?;
    db::query!(
        transaction,
        "UPDATE rounds SET clock = {clock}, settings = {settings}, updated_at = now() WHERE id = {id}"
    )
    .update()
    .await?;
    Ok(())
}

/// Replaces the world of a locked round outside the rules (test data of a
/// seed): it becomes the snapshot of a new version under a new key, so no
/// node keeps or catches up the world it held before.
///
/// # Errors
///
/// Fails when the store does.
pub async fn replace_world(transaction: &mut Transaction<'_>, round: &mut Round) -> laravel::Result<()> {
    round.version += 1;
    round.last_event = i64::try_from(round.world.seq).unwrap_or(i64::MAX);
    round.world_key = laravel::str::uuid().to_string();
    let id = round.id;
    let world_key = &round.world_key;
    let version = round.version;
    let last_event = round.last_event;
    db::query!(
        transaction,
        "UPDATE rounds SET version = {version}, seq = {last_event}, world_key = {world_key} WHERE id = {id}"
    )
    .update()
    .await?;
    snapshot(transaction, round).await
}

/// Writes the world of a round at its version as its snapshot, unless a
/// newer one is there already. The round itself needs no lock: the world goes
/// to its own table, and only the two snapshot counters touch the row of the
/// round, at the very end (load run, okf/architecture/ha.md).
///
/// # Errors
///
/// Fails when the store does.
pub async fn snapshot(transaction: &mut Transaction<'_>, round: &Round) -> laravel::Result<()> {
    let id = round.id;
    let world = serde_json::to_value(&round.world)?;
    let version = round.version;
    let last_event = round.last_event;
    db::query!(
        transaction,
        "INSERT INTO round_snapshots (round_id, version, seq, world, updated_at)
         VALUES ({id}, {version}, {last_event}, {world}, now())
         ON CONFLICT (round_id) DO UPDATE
         SET version = EXCLUDED.version, seq = EXCLUDED.seq, world = EXCLUDED.world, updated_at = now()
         WHERE round_snapshots.version < EXCLUDED.version"
    )
    .insert()
    .await?;
    db::query!(
        transaction,
        "UPDATE rounds SET snapshot_version = {version}, snapshot_seq = {last_event}
         WHERE id = {id} AND snapshot_version < {version}"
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
    // The round with its world lives across the awaits below; boxed, every
    // caller holds a pointer instead of the whole world (clippy large_futures).
    Box::pin(play_boxed(round_id, command)).await
}

async fn play_boxed(round_id: i64, command: Command) -> laravel::Result<Result<Vec<Event>, Refusal>> {
    let outcome = db::transaction(async |transaction| {
        let mut round = lock(transaction, round_id).await?;
        let moment = round.game_time();
        let reached = polis_core::contacts::contact(&round.world, &command);
        let events = match round.world.apply(&round.settings, moment, &command) {
            Ok(events) => events,
            Err(refusal) => return Ok(Err(refusal)),
        };
        record(transaction, &mut round, moment, &command).await?;
        if let Some(contact) = reached {
            account_watch::record_contact(transaction, round_id, contact).await?;
        }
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
    keep(&round.world_key, round.version, &round.world);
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
                describe_world(round, *world)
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
                describe_world(round, *world),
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
                describe_world(round, *world),
                good.workshop().unwrap_or_default(),
                good.label()
            ),
        ),
        EventKind::WorkshopCleared { player, world, good } => (
            "Werkstatt",
            format!(
                "{} baut auf {} die {} für {} ab",
                round.name_of(*player),
                describe_world(round, *world),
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
        EventKind::Ground(ground) => ("Bodenkrieg", windows::ground::describe(round, ground)),
        EventKind::Politics { player, deed } => windows::politics::describe(round, *player, deed),
        EventKind::Trade(happened) => ("Handel", trade_sentence(round, happened)),
        EventKind::Mission(happened) => ("Mission", windows::missions::describe(round, happened)),
        EventKind::Guild(happened) => ("Gilde", windows::guilds::describe(round, happened)),
        EventKind::Intel(intel) => crate::game::intel::describe(round, intel),
        EventKind::Research(happened) => crate::game::windows::research::describe(round, happened),
        EventKind::Gates(happening) => windows::gates::describe_gates(round, happening),
        EventKind::Ordal(happening) => windows::gates::describe_ordal(round, happening),
        EventKind::Houses(happened) => crate::game::windows::houses::describe(round, happened),
        EventKind::Influence(happened) => crate::game::windows::influence::describe(round, happened),
        EventKind::Fleet(done) => fleets::describe(round, done),
        EventKind::Friends(happened) => windows::social::describe(round, happened),
        EventKind::BeltClaimed { player, system } => (
            "Gürtel",
            format!(
                "{} beansprucht den Asteroidengürtel in {system}",
                round.name_of(*player)
            ),
        ),
        _ => ("Ereignis", format!("Ereignis {}", event.seq)),
    }
}

/// The German sentence of an event of trade.
fn trade_sentence(round: &Round, happened: &TradeEvent) -> String {
    let who = round.name_of(happened.player());
    match happened {
        TradeEvent::RouteOpened { name, good, cargo, .. } => {
            format!("{who} zieht die Route {name} mit {cargo} {} je Fahrt", good.label())
        }
        TradeEvent::RouteClosed { route, .. } => format!("{who} schließt die Route {route}"),
        TradeEvent::NestRaided { patron, .. } => match patron {
            Some(holder) => format!(
                "{who} hebt ein Piratennest aus; {} nimmt es übel",
                round.name_of(*holder)
            ),
            None => format!("{who} hebt ein Piratennest aus"),
        },
        TradeEvent::RouteChanged {
            route, what, active, ..
        } => {
            let what = match what.as_str() {
                "escort" => "Geleit",
                "detour" => "Umweg",
                _ => "Versicherung",
            };
            format!(
                "{who} schaltet {what} der Route {route} {}",
                if *active { "ein" } else { "aus" }
            )
        }
        TradeEvent::TollSet { world, percent, .. } => {
            format!(
                "{who} setzt den Zoll auf {} auf {percent} %",
                describe_world(round, *world)
            )
        }
        TradeEvent::Shipped { good, amount, .. } => format!("{who} verschickt {amount} {}", good.label()),
        TradeEvent::Recalled { flight, .. } => format!("{who} ruft den Flug {flight} zurück"),
        TradeEvent::Exchanged {
            give,
            gave,
            take,
            received,
            ..
        } => format!(
            "{who} tauscht an der Börse {gave} {} gegen {received} {}",
            give.label(),
            take.label()
        ),
        TradeEvent::OfferPosted { offer, .. } => format!("{who} stellt das Angebot {offer} ein"),
        TradeEvent::OfferTaken { offer, offerer, .. } => {
            format!("{who} nimmt das Angebot {offer} von {} an", round.name_of(*offerer))
        }
        TradeEvent::OfferWithdrawn { offer, .. } => format!("{who} zieht das Angebot {offer} zurück"),
        TradeEvent::FreighterBuilt { world, cost, .. } => {
            format!(
                "{who} baut auf {} einen Frachtläufer für {cost} Adamant",
                describe_world(round, *world)
            )
        }
        TradeEvent::MinimumSet { good, amount, .. } => {
            format!("{who} setzt den Mindestbestand von {} auf {amount}", good.label())
        }
        TradeEvent::Borrowed { amount, interest, .. } => format!(
            "{who} nimmt ein Akkreditiv der Hanse über {amount} Adamant, {} Zins je Rate",
            windows::trade::percent(*interest)
        ),
        TradeEvent::Repaid { amount, settled, .. } => format!(
            "{who} zahlt {amount} Adamant an die Hanse zurück{}",
            if *settled { ", das Akkreditiv ist getilgt" } else { "" }
        ),
        TradeEvent::FutureOffered { deal, amount, .. } => {
            format!("{who} bietet {amount} Richtquarz auf Termin an (Geschäft {deal})")
        }
        TradeEvent::FutureTaken { deal, price, named, .. } => format!(
            "{who} nimmt das Termingeschäft {deal} zu {price} Adamant je Einheit an{}",
            if *named { ", der Herold nennt es" } else { "" }
        ),
        TradeEvent::FutureWithdrawn { deal, .. } => format!("{who} zieht das Termingeschäft {deal} zurück"),
        TradeEvent::Hanse(event) => windows::trade::describe_hanse(round, event),
    }
}

/// The name of a world, or its place.
#[must_use]
pub fn describe_world(round: &Round, place: polis_core::Place) -> String {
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
        | EventKind::BeltClaimed { player, .. }
        | EventKind::Standing { player, .. }
        | EventKind::Founded { player, .. }
        | EventKind::Raised { player, .. }
        | EventKind::WorkshopPlaced { player, .. }
        | EventKind::WorkshopCleared { player, .. }
        | EventKind::Politics { player, .. }
        | EventKind::Friends(
            polis_core::friends::Happened::Named { player, .. } | polis_core::friends::Happened::Dropped { player, .. },
        ) => round.name_of(*player),
        EventKind::Ground(ground) => {
            windows::ground::actor(ground).map_or_else(String::new, |player| round.name_of(player))
        }
        EventKind::Trade(happened) => round.name_of(happened.player()),
        EventKind::Mission(happened) => round.name_of(windows::missions::actor(happened)),
        EventKind::Guild(happened) => round.name_of(windows::guilds::actor(happened)),
        EventKind::Intel(intel) => round.name_of(crate::game::intel::actor(intel)),
        EventKind::Research(happened) => round.name_of(happened.player()),
        EventKind::Gates(happening) => round.name_of(windows::gates::actor(happening)),
        EventKind::Ordal(happening) => round.name_of(windows::gates::ordal_actor(happening)),
        EventKind::Houses(happened) => round.name_of(happened.player()),
        EventKind::Influence(happened) => round.name_of(match happened {
            polis_core::influence::InfluenceEvent::CorridorOpened { player, .. }
            | polis_core::influence::InfluenceEvent::BeaconBuilt { player, .. }
            | polis_core::influence::InfluenceEvent::Escorted { player, .. }
            | polis_core::influence::InfluenceEvent::Shifted { player, .. } => *player,
        }),
        EventKind::Fleet(done) => round.name_of(done.player()),
        _ => String::new(),
    }
}

/// Stores an accepted command as the next version of the world.
async fn record(
    transaction: &mut Transaction<'_>,
    round: &mut Round,
    moment: GameMs,
    command: &Command,
) -> laravel::Result<()> {
    round.version += 1;
    round.last_event = i64::try_from(round.world.seq).unwrap_or(i64::MAX);
    let id = round.id;
    let version = round.version;
    let last_event = round.last_event;
    let moment = moment.0;
    let settings_version = i64::try_from(round.settings.version()).unwrap_or(i64::MAX);
    let command = serde_json::to_value(command)?;
    db::query!(
        transaction,
        "INSERT INTO round_commands (round_id, version, moment_ms, settings_version, command, created_at)
         VALUES ({id}, {version}, {moment}, {settings_version}, {command}, clock_timestamp())"
    )
    .insert()
    .await?;
    db::query!(
        transaction,
        "UPDATE rounds SET version = {version}, seq = {last_event}, updated_at = now() WHERE id = {id}"
    )
    .update()
    .await?;
    Ok(())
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
        world: World::default(),
        settings: json(record, "settings")?,
        world_key: record.try_get("world_key")?,
        version: record.try_get("version")?,
        last_event: record.try_get("seq")?,
        snapshot_version: record.try_get("snapshot_version")?,
        snapshot_seq: record.try_get("snapshot_seq")?,
        present: None,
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
    fn a_pinned_round_shares_one_world_of_its_moment() {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(5_000));
        let fresh = round.world_now();
        assert!(!Arc::ptr_eq(&fresh, &round.world_now()), "unpinned: computed per call");
        let pinned = round.pinned();
        assert_eq!(pinned.game_time(), GameMs(5_000));
        assert!(Arc::ptr_eq(&pinned.world_now(), &pinned.world_now()));
        assert_eq!(pinned.world_now().settled, fresh.settled);
    }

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
