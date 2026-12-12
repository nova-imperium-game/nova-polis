//! The tab „Protokoll“: admin actions and player actions, newest first.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use polis_core::Param;

use super::{admin, read};
use crate::game::{self, audit};
use crate::models::User;

/// Shows the log of the admin's round.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round_id) = admin(&auth).await?;
    let round = game::load(round_id).await?;
    let lines = audit::lines(round_id, round.value(Param::AdminLogRows)).await?;
    // The read of this page shows up from the next one on...
    read(&user, round_id, "Protokoll").await?;
    Ok(inertia::render("Admin/Protokoll", props! { lines => lines }))
}
