//! The round archive of a player and the Runden-Rewind: only finished rounds
//! the player took part in, the running one with the lock line; the access is
//! checked on every request.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::game::{self, rounds};
use crate::models::User;

async fn reader(auth: &Auth<User>) -> laravel::Result<(User, i64)> {
    let user = auth
        .user()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    let round = user.round_id.ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    Ok((user, round))
}

/// The archive of the reader's line of rounds.
///
/// # Errors
///
/// 403 for guests; fails when the store does.
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round_id) = reader(&auth).await?;
    let round = game::load(round_id).await?;
    let rows: Vec<serde_json::Value> = rounds::rows(&round, &user)
        .await?
        .into_iter()
        .map(|entry| {
            serde_json::json!({
                "id": entry.id,
                "number": entry.number,
                "state": rounds::state_label(&entry.state),
                "running": entry.state == game::RUNNING,
                "rewind": entry.took_part && entry.state != game::RUNNING,
            })
        })
        .collect();
    Ok(inertia::render("Archiv", props! { rounds => rows }))
}

/// The Runden-Rewind of one round.
///
/// # Errors
///
/// 404 for a round the reader may not open; fails when the store does.
pub async fn rewind(auth: Auth<User>, Params(round_id): Params<i64>) -> laravel::Result<Page> {
    let (user, _) = reader(&auth).await?;
    let (round, cards) = Box::pin(rounds::rewind_of(&user, round_id))
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    let cards: Vec<serde_json::Value> = cards.iter().map(rounds::card_view).collect();
    Ok(inertia::render(
        "Rewind",
        props! { number => round.number, cards => cards },
    ))
}
