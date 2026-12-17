//! The login links of the test seeds: a seeded account opens the game with
//! its link. They work only where seeding is on (test and demo instances);
//! everywhere else accounts log in with email and password (issue #169).

use laravel::auth::Auth;
use laravel::prelude::*;

use crate::config::polis::polis;
use crate::http::handlers::seats;
use crate::models::User;

/// Logs the account of `token` in and opens the game.
///
/// # Errors
///
/// 404 for an unknown link or where seeding is off; fails when the store does.
pub async fn show(auth: Auth<User>, Params(token): Params<String>) -> laravel::Result<Redirect> {
    if !polis().may_seed() {
        return Err(laravel::abort(StatusCode::NOT_FOUND));
    }
    let user = User::query()
        .filter(User::login_token.eq(token))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    auth.login(&user).await?;
    if let (None, Some(name), Some(round)) = (user.seat, user.invited_name.clone(), user.round_id) {
        // A refused name leaves the join form to the player...
        let _ = seats::join(&user, round, &name).await?;
    }
    Ok(Redirect::to("/"))
}
