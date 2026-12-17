//! The start page „Übersicht“: what happened, at a glance (#170).

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use polis_core::Param;
use serde_json::json;

use super::{admin, read};
use crate::game::{self, game_time_label, overview};
use crate::models::User;

/// Shows the overview of the admin's round.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round_id) = admin(&auth).await?;
    let round = game::load(round_id).await?.pinned();
    let window_ms = round.value(Param::AdminOverviewWindowMs);
    let rows = round.value(Param::AdminOverviewRows);
    let tiles = overview::tiles(&round, window_ms).await?;
    let activity = overview::activity(round_id, round.value(Param::AdminOverviewHours)).await?;
    let players = game::audit::Filter {
        role: crate::models::ROLE_PLAYER.to_owned(),
        ..game::audit::Filter::default()
    };
    let (latest_actions, _) = game::audit::search(round_id, &players, rows, 0).await?;
    let latest_interventions = overview::interventions(round_id, rows).await?;
    read(&user, round_id, "Übersicht").await?;
    Ok(inertia::render(
        "Admin/Uebersicht",
        props! {
            round => json!({ "number": round.number, "state": round.state }),
            clock => json!({ "running": round.clock.frozen.is_none(), "time": game_time_label(round.game_time()) }),
            tiles => tiles,
            window_ms => window_ms,
            window_label => game_time_label(polis_core::GameMs(window_ms)),
            activity => activity,
            latest_actions => latest_actions,
            latest_interventions => latest_interventions,
        },
    ))
}
