//! The windows of a player: their view (`GET /fenster/{key}`), their actions
//! (`POST /handeln`) and the marks of the band (`POST /lage/markieren`).

use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;
use polis_core::PlayerId;

use crate::game::notices::{self, LATER, SEEN};
use crate::game::windows::{self, Action, Viewer};
use crate::game::{self, Round};
use crate::http::handlers::game::looking;
use crate::models::User;

/// The argument of a window, such as the world of `world:aur:bauen`'s tab.
#[laravel::query]
pub struct WindowArg {
    pub a: Option<String>,
}

/// An action of a window: `data-n` and `data-a`.
#[laravel::input]
#[validate(authenticated)]
pub struct WindowAction {
    #[validate(required)]
    pub window: String,
    #[validate(required)]
    pub name: String,
    /// Empty for an action without argument.
    pub argument: Option<String>,
}

/// A mark of the band: „later“ for a decision, „seen“ for an info.
#[laravel::input]
#[validate(authenticated)]
pub struct NoticeMark {
    #[validate(required)]
    pub notice: String,
    #[validate(required)]
    pub mark: String,
}

/// The account, its round and its seat; 403 without a seat.
async fn seated(auth: &Auth<User>) -> laravel::Result<(User, Round, PlayerId)> {
    let user = auth
        .user()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    let (Some(round), Some(seat)) = (user.round_id, user.seat.and_then(|seat| u32::try_from(seat).ok())) else {
        return Err(laravel::abort(StatusCode::FORBIDDEN));
    };
    let round = game::load(round).await?;
    Ok((user, round, PlayerId(seat)))
}

/// What the window `key` shows the player.
///
/// # Errors
///
/// 403 without a seat (a game master sees the realm it looks at, #168), 404
/// when no system has the window; fails when the store does.
pub async fn show(
    auth: Auth<User>,
    Params(key): Params<String>,
    Query(argument): Query<WindowArg>,
) -> laravel::Result<Json<serde_json::Value>> {
    let user = auth
        .user()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    let round_id = user.round_id.ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    let round = game::load(round_id).await?;
    let seat = looking(&round, &user)
        .0
        .ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    let viewer = Viewer { round: &round, seat };
    windows::view(viewer, &key, argument.a.as_deref())
        .map(Json)
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))
}

/// Carries out an action of a window as a command of the player.
///
/// # Errors
///
/// 403 without a seat, 404 when no system has the window; fails when the store does.
pub async fn perform(auth: Auth<User>, Valid(form): Valid<WindowAction>) -> laravel::Result<Redirect> {
    let (_user, round, seat) = seated(&auth).await?;
    let viewer = Viewer { round: &round, seat };
    let action = Action {
        window: &form.window,
        name: &form.name,
        argument: form.argument.as_deref().unwrap_or_default(),
    };
    let command = windows::perform(viewer, action).ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    match command {
        Ok(command) => {
            if let Err(refusal) = game::play(round.id, command).await? {
                inertia::flash("refusal", refusal.to_string())?;
            }
        }
        Err(reason) => inertia::flash("refusal", reason)?,
    }
    Ok(Redirect::to("/"))
}

/// Puts a decision off or takes note of an info.
///
/// # Errors
///
/// 403 without a seat, 422 for an unknown mark; fails when the store does.
pub async fn mark(auth: Auth<User>, Valid(form): Valid<NoticeMark>) -> laravel::Result<Redirect> {
    let (user, _round, _seat) = seated(&auth).await?;
    if form.mark != LATER && form.mark != SEEN {
        return Err(laravel::abort(StatusCode::UNPROCESSABLE_ENTITY));
    }
    notices::mark(user.id, &form.notice, &form.mark).await?;
    Ok(Redirect::to("/"))
}
