//! The login links: an account opens the game with its link. An account
//! invited under a name takes its seat on the first visit.

use laravel::auth::Auth;
use laravel::prelude::*;

use crate::http::handlers::seats;
use crate::models::User;

/// Logs the account of `token` in and opens the game; an admin or a game
/// master opens its own surface by way of `/`.
///
/// # Errors
///
/// 404 for an unknown link; fails when the store does.
pub async fn show(auth: Auth<User>, Params(token): Params<String>) -> laravel::Result<Redirect> {
    let user = User::query()
        .filter(User::login_token.eq(token))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    auth.login(&user).await?;
    // Admins and game masters never take a seat; `/` sends each to its own
    // surface, and on the players' port to the administration's site (#168).
    if user.is_master() {
        return Ok(Redirect::to("/"));
    }
    if let (None, Some(name), Some(round)) = (user.seat, user.invited_name.clone(), user.round_id) {
        // A refused name leaves the join form to the player...
        let _ = seats::join(&user, round, &name).await?;
    }
    Ok(Redirect::to("/"))
}
