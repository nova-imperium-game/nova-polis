//! The admin panel, its own surface (#170): overview, log, accounts,
//! numbers, invitations, players, the game clock and the rounds. Only accounts
//! with the role `admin` get in; every page they open is logged.

pub mod accounts;
pub mod clock;
pub mod invitations;
pub mod log;
pub mod mehrfachkonten;
pub mod numbers;
pub mod overview;
pub mod players;
pub mod rounds;

use laravel::auth::Auth;
use laravel::prelude::*;

use crate::game::audit;
use crate::models::User;

/// The logged-in admin and the round they administer; 403 for anyone else.
///
/// # Errors
///
/// 403 for guests and players, 404 for an admin without a round.
pub async fn admin(auth: &Auth<User>) -> laravel::Result<(User, i64)> {
    let user = auth
        .user()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    if !user.is_admin() {
        return Err(laravel::abort(StatusCode::FORBIDDEN));
    }
    let round = user.round_id.ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    Ok((user, round))
}

/// Logs that the admin read a page.
///
/// # Errors
///
/// Fails when the store does.
pub async fn read(user: &User, round: i64, subject: &str) -> laravel::Result<()> {
    audit::record(round, user, "admin.read", subject, "").await
}
