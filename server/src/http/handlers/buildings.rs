//! Putting up a building on the home world.

use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;
use polis_core::{Building, Command, PlayerId};

use crate::game;
use crate::models::User;

/// What to build.
#[laravel::input]
#[validate(authenticated)]
pub struct NewBuilding {
    #[validate(required)]
    pub building: String,
}

/// Builds on the home world of the logged-in player.
///
/// # Errors
///
/// 403 without a seat; fails when the store does.
pub async fn store(auth: Auth<User>, Valid(form): Valid<NewBuilding>) -> laravel::Result<Redirect> {
    let user = auth
        .user()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    let (Some(round), Some(seat)) = (user.round_id, user.seat.and_then(|seat| u32::try_from(seat).ok())) else {
        return Err(laravel::abort(StatusCode::FORBIDDEN));
    };
    let building: Building = serde_json::from_value(serde_json::Value::String(form.building))
        .map_err(|_| laravel::abort(StatusCode::UNPROCESSABLE_ENTITY))?;
    let command = Command::Build {
        player: PlayerId(seat),
        building,
    };
    if let Err(refusal) = game::play(round, command).await? {
        inertia::flash("refusal", refusal.to_string())?;
    }
    Ok(Redirect::to("/"))
}
