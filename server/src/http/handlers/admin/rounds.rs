//! The tab „Runden“: the rounds of the admin's line, „Runde abschließen“ and
//! „Neue Runde“, each with a confirmation and logged.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use polis_core::Param;
use polis_core::director::{self, Pace};

use super::{admin, read};
use crate::game::{self, numbers, rounds};
use crate::models::User;

/// Lists the rounds of the line.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round_id) = admin(&auth).await?;
    read(&user, round_id, "Runden").await?;
    let round = game::load(round_id).await?;
    let rows: Vec<serde_json::Value> = rounds::rows(&round, &user)
        .await?
        .into_iter()
        .map(|entry| {
            serde_json::json!({
                "id": entry.id,
                "number": entry.number,
                "state": rounds::state_label(&entry.state),
                "participants": entry.participants,
            })
        })
        .collect();
    Ok(inertia::render(
        "Admin/Runden",
        props! {
            rounds => rows,
            current => round.number,
            closable => !round.is_archived(),
            pace => director::pace(&round.settings, round.game_time()).code(),
        },
    ))
}

/// „Runde abschließen“.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn close(auth: Auth<User>) -> laravel::Result<Redirect> {
    let (user, round) = admin(&auth).await?;
    if let Err(refusal) = rounds::close(&user, round).await? {
        inertia::flash("refused", refusal)?;
    }
    Ok(Redirect::to("/admin/runden"))
}

/// „Neue Runde“.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn next(auth: Auth<User>) -> laravel::Result<Redirect> {
    let (user, round) = admin(&auth).await?;
    if let Err(refusal) = Box::pin(rounds::next(&user, round)).await? {
        inertia::flash("refused", refusal)?;
    }
    Ok(Redirect::to("/admin/runden"))
}

/// The form of „Tempo speichern“.
#[laravel::input]
#[validate(authenticated)]
pub struct NewPace {
    #[validate(required)]
    pub pace: String,
}

/// „Tempo speichern“: the pace of the director for the round, from now on.
///
/// # Errors
///
/// 403 for anyone but an admin, 422 for an unknown pace; fails when the store does.
pub async fn set_pace(auth: Auth<User>, Valid(form): Valid<NewPace>) -> laravel::Result<Redirect> {
    let (user, round) = admin(&auth).await?;
    let pace = Pace::ALL
        .iter()
        .find(|pace| pace.code() == form.pace)
        .ok_or_else(|| laravel::abort(StatusCode::UNPROCESSABLE_ENTITY))?;
    let named = |value: i64| Pace::of_value(value).label().to_owned();
    if let numbers::Outcome::Refused(message) =
        numbers::change_named(&user, round, Param::DirectorPace, pace.value(), named).await?
    {
        inertia::flash("refused", message)?;
    }
    Ok(Redirect::to("/admin/runden"))
}
