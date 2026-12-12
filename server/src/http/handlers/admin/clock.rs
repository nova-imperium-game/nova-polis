//! The tab „Uhr“: pause, resume and, on demo and test instances, fast-forward.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use polis_core::Param;

use super::{admin, read};
use crate::config::polis::polis;
use crate::game::clock::{self, Step};
use crate::game::{self, game_time_label};
use crate::models::User;

/// The form of „Vorspulen um“, such as `1h` or `2d 3h`.
#[laravel::input]
#[validate(authenticated)]
pub struct Advance {
    #[validate(required)]
    pub by: String,
}

/// Shows the clock.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round_id) = admin(&auth).await?;
    read(&user, round_id, "Uhr").await?;
    let round = game::load(round_id).await?;
    let moment = round.game_time();
    Ok(inertia::render(
        "Admin/Uhr",
        props! {
            running => round.clock.frozen.is_none(),
            time => game_time_label(moment),
            may_fast_forward => polis().may_fast_forward(),
            longest => game_time_label(polis_core::GameMs(round.settings.value(Param::ClockAdvanceMaxMs, moment))),
        },
    ))
}

/// Stops the game time.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn pause(auth: Auth<User>) -> laravel::Result<Redirect> {
    apply_step(&auth, Step::Pause).await
}

/// Lets the game time run on.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn resume(auth: Auth<User>) -> laravel::Result<Redirect> {
    apply_step(&auth, Step::Resume).await
}

/// Moves the game time forward.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn advance(auth: Auth<User>, Valid(form): Valid<Advance>) -> laravel::Result<Redirect> {
    let parsed = game::parse_span(&form.by);
    let Some(by) = parsed else {
        admin(&auth).await?;
        inertia::flash("refused", format!("„{}“ ist keine Dauer wie 1h oder 2d 3h", form.by))?;
        return Ok(Redirect::to("/admin/uhr"));
    };
    apply_step(&auth, Step::Advance(by)).await
}

async fn apply_step(auth: &Auth<User>, step: Step) -> laravel::Result<Redirect> {
    let (user, round) = admin(auth).await?;
    if let Err(refusal) = clock::step(&user, round, step).await? {
        inertia::flash("refused", refusal)?;
    }
    Ok(Redirect::to("/admin/uhr"))
}
