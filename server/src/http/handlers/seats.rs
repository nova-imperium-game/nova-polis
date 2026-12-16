//! Taking a seat in the round.

use laravel::auth::Auth;
use laravel::db;
use laravel::inertia;
use laravel::prelude::*;
use polis_core::{Command, EventKind, Refusal};

use crate::game;
use crate::models::User;

/// The join form.
#[laravel::input]
#[validate(authenticated)]
pub struct Seat {
    #[validate(required)]
    pub name: String,
}

/// Joins the round of the logged-in account under the given name.
///
/// # Errors
///
/// 403 without a round, with a seat or for a game master or an admin, who
/// never play (#168); fails when the store does.
pub async fn store(auth: Auth<User>, Valid(form): Valid<Seat>) -> laravel::Result<Redirect> {
    let user = auth
        .user()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    let round = user.round_id.ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    if user.seat.is_some() || user.is_master() {
        return Err(laravel::abort(StatusCode::FORBIDDEN));
    }
    if let Err(refusal) = join(&user, round, &form.name).await? {
        inertia::flash("refusal", refusal.to_string())?;
    }
    Ok(Redirect::to("/"))
}

/// Joins `round` as `name` and gives the account its seat.
///
/// # Errors
///
/// Fails when the store does.
pub async fn join(user: &User, round: i64, name: &str) -> laravel::Result<Result<(), Refusal>> {
    let events = match game::play(round, Command::Join { name: name.to_owned() }).await? {
        Ok(events) => events,
        Err(refusal) => return Ok(Err(refusal)),
    };
    for event in events {
        if let EventKind::Joined { player, .. } = event.kind {
            let seat = i64::from(player.0);
            let account = user.id;
            db::query!("UPDATE users SET seat = {seat} WHERE id = {account}")
                .update()
                .await?;
        }
    }
    Ok(Ok(()))
}
