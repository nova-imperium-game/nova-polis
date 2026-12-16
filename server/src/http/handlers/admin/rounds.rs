//! The tab „Runden“: the rounds of the admin's line, „Runde abschließen“ and
//! „Neue Runde“, each with a confirmation and logged.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{admin, read};
use crate::game::{self, rounds};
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
        props! { rounds => rows, current => round.number, closable => !round.is_archived() },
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
