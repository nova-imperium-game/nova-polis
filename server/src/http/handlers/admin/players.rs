//! One player as the admin sees it.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use polis_core::PlayerId;
use serde_json::json;

use super::{admin, read};
use crate::game::{self, game_time_label};
use crate::models::User;

/// Shows the player on `seat`.
///
/// # Errors
///
/// 403 for anyone but an admin, 404 for an empty seat; fails when the store does.
pub async fn show(auth: Auth<User>, Params(seat): Params<u32>) -> laravel::Result<Page> {
    let (user, round_id) = admin(&auth).await?;
    let round = game::load(round_id).await?;
    let world = round.world_now();
    let player = world
        .players
        .get(&PlayerId(seat))
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    read(&user, round_id, &format!("Spieler {seat} ({})", player.name)).await?;
    let view = json!({
        "seat": seat,
        "name": player.name,
        "joined": game_time_label(player.joined),
        "ore": player.home.ore,
        "mines": player.home.mines,
    });
    Ok(inertia::render("Admin/Spieler", props! { player => view }))
}
