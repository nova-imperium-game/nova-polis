//! The game page: the systems, and for a player the home world, the feed of
//! the round and the clock.

use laravel::auth::Auth;
use laravel::db;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use polis_core::chart::Chart;
use polis_core::{Building, Param, PlayerId, System};
use serde::Serialize;
use serde_json::json;

use crate::game::windows::master;
use crate::game::{self, Round, game_time_label, map, menu, notices};
use crate::models::User;

/// What a player sees of the home world.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HomeView {
    /// The ore in store now.
    pub ore: i64,
    /// The mines built.
    pub mines: i64,
    /// The ore of one tick.
    pub per_tick: i64,
    /// The length of a tick (ms game time).
    pub tick_ms: i64,
    /// The ms of game time to the next tick.
    pub next_tick_ms: i64,
    /// What the next mine costs.
    pub mine_cost: i64,
    /// Whether a slot for a mine is free.
    pub mine_slot_free: bool,
}

/// Renders the game. The systems are listed with whether they are built, so
/// the page says honestly what exists.
///
/// # Errors
///
/// Fails when the store does.
pub async fn show(auth: Auth<User>) -> laravel::Result<Response> {
    let systems: Vec<serde_json::Value> = System::ALL
        .iter()
        .map(|system| json!({ "key": system, "built": system.built() }))
        .collect();
    let user = auth.user().await?;
    let Some(round_id) = user.as_ref().and_then(|user| user.round_id) else {
        return Ok(inertia::render("Spiel", props! { systems => systems }).into_response());
    };
    let round = game::load(round_id).await?.pinned();
    let user_id = user.as_ref().map(|user| user.id);
    let (seat, master) = user.as_ref().map_or((None, false), |user| looking(&round, user));
    // Admins and game masters have surfaces of their own; the game they see
    // only when they look at a realm (#168).
    if master && seat.is_none() {
        let surface = if user.as_ref().is_some_and(User::is_gm) {
            "/gm"
        } else {
            "/admin"
        };
        return Ok(Redirect::to(surface).into_response());
    }
    let moment = round.game_time();
    let player = seat.map(|seat| json!({ "seat": seat.0, "name": round.name_of(seat) }));
    let home = seat.and_then(|seat| home_view(&round, seat));
    let feed = feed(&round).await?;
    let clock = json!({ "running": round.clock.frozen.is_none(), "time": game_time_label(moment) });
    let chart = chart_view(&round, seat);
    let menu = match (seat, user_id) {
        (Some(seat), Some(owner)) => Some(menu::view(&round, seat, menu::show_all(owner).await?)),
        _ => None,
    };
    let step = seat.and_then(|seat| next_step(&round, seat));
    let notices = match (seat, user_id) {
        (Some(seat), Some(_)) if master => notices::collect(&round, seat, &std::collections::BTreeMap::new()),
        (Some(seat), Some(owner)) => notices::collect(&round, seat, &notices::marks(owner).await?),
        _ => Vec::new(),
    };
    let master = master.then(|| json!({ "viewing": player }));
    Ok(inertia::render(
        "Spiel",
        props! { systems => systems, round => round_id, player => player, home => home, feed => feed, clock => clock, notices => notices, chart => chart, menu => menu, step => step, master => master },
    )
    .into_response())
}

/// The seat whose game `user` sees, and whether `user` is a game master
/// without a seat: a player sees its own; a game master (or an admin
/// without a seat) the realm it chose in „Spielleitung“, read-only (#168).
#[must_use]
pub fn looking(round: &Round, user: &User) -> (Option<PlayerId>, bool) {
    let seat_of = |seat: Option<i64>| seat.and_then(|seat| u32::try_from(seat).ok()).map(PlayerId);
    if let Some(seat) = seat_of(user.seat) {
        return (Some(seat), false);
    }
    if !user.is_master() {
        return (None, false);
    }
    let viewing = seat_of(user.viewing_seat).filter(|seat| round.world.players.contains_key(seat));
    (viewing, true)
}

/// The next good step of a realm in its first hours, for the strip above the
/// windows; `None` once it stands on its own feet.
fn next_step(round: &Round, seat: PlayerId) -> Option<serde_json::Value> {
    let step = polis_core::research::guide(&round.world_now(), seat, &round.settings, round.game_time())?;
    Some(json!({ "what": step.what, "reason": step.reason, "window": step.window }))
}

/// The map of `seat` with the numbers of the map (`map.*`) as they are now,
/// so a change in the admin panel reaches the browser with the next load.
#[must_use]
pub fn chart_view(round: &Round, seat: Option<PlayerId>) -> serde_json::Value {
    let moment = round.game_time();
    let Chart {
        objects,
        home,
        angle_steps,
    } = map::chart_of(round, seat);
    let numbers: serde_json::Map<String, serde_json::Value> = Param::ALL
        .iter()
        .filter(|param| param.spec().system == "map")
        .map(|param| {
            (
                param.spec().code.to_owned(),
                json!(round.settings.value(*param, moment)),
            )
        })
        .collect();
    json!({ "objects": objects, "home": home, "angle_steps": angle_steps, "numbers": numbers })
}

/// The home world of `seat` as it stands now.
#[must_use]
pub fn home_view(round: &Round, seat: PlayerId) -> Option<HomeView> {
    let moment = round.game_time();
    let world = round.world_now();
    let home = &world.players.get(&seat)?.home;
    let tick_ms = round.settings.value(Param::ClockTickMs, world.settled);
    Some(HomeView {
        ore: home.ore,
        mines: home.mines,
        per_tick: home.output(&round.settings, world.settled),
        tick_ms,
        next_tick_ms: world.settled.0 + tick_ms - moment.0,
        mine_cost: home.cost(Building::Mine, &round.settings, moment),
        mine_slot_free: home.has_slot(Building::Mine, &round.settings, moment),
    })
}

async fn feed(round: &Round) -> laravel::Result<Vec<serde_json::Value>> {
    let id = round.id;
    let rows = round.value(Param::GameFeedRows);
    // The interventions of the game master stay out of the feed: the realm
    // is told by a notice, if at all (#168).
    let hidden = master::ACTION;
    let lines = db::query!("SELECT seq, detail FROM game_events WHERE round_id = {id} AND action <> {hidden} ORDER BY seq DESC LIMIT {rows}")
        .select()
        .await?;
    lines
        .into_iter()
        .map(|record| {
            let number: i64 = record.try_get("seq")?;
            let text: String = record.try_get("detail")?;
            Ok(json!({ "key": number, "text": text }))
        })
        .collect()
}
