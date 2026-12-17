//! The tab „Konten“: every account of the round in one table (#170).

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use polis_core::Param;

use super::{admin, read};
use crate::game::{self, game_time_label, overview};
use crate::models::User;

/// Shows the accounts of the admin's round.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round_id) = admin(&auth).await?;
    let round = game::load(round_id).await?.pinned();
    let window_ms = round.value(Param::AdminOverviewWindowMs);
    let accounts = overview::accounts(&round, window_ms).await?;
    read(&user, round_id, "Konten").await?;
    Ok(inertia::render(
        "Admin/Konten",
        props! { accounts => accounts, window_label => game_time_label(polis_core::GameMs(window_ms)) },
    ))
}
