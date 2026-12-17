//! The tab „Mehrfachkonten“: the switch of the detection and the open cases
//! (Kat/L-10). A case suspends nobody; the admin reads it and closes it.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::{admin, read};
use crate::game::account_watch;
use crate::models::User;

/// The form of the switch: `1` on, `0` off.
#[laravel::input]
#[validate(authenticated)]
pub struct Switch {
    #[validate(required)]
    pub active: String,
}

const PAGE: &str = "/admin/mehrfachkonten";

/// Shows the switch and the open cases.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round) = admin(&auth).await?;
    read(&user, round, account_watch::KIND).await?;
    let cases = account_watch::open_cases().await?;
    Ok(inertia::render(
        "Admin/Mehrfachkonten",
        props! { detection => account_watch::detection().await?, cases => cases },
    ))
}

/// Switches the detection for the whole server.
///
/// # Errors
///
/// 403 for anyone but an admin, 422 for a value other than `1` or `0`; fails when the store does.
pub async fn switch(auth: Auth<User>, Valid(form): Valid<Switch>) -> laravel::Result<Redirect> {
    let (user, round) = admin(&auth).await?;
    let active = match form.active.trim() {
        "1" => true,
        "0" => false,
        _ => return Err(laravel::abort(StatusCode::UNPROCESSABLE_ENTITY)),
    };
    account_watch::set_detection(&user, round, active).await?;
    Ok(Redirect::to(PAGE))
}

/// Closes a case: „Erledigt“.
///
/// # Errors
///
/// 403 for anyone but an admin, 404 for no open case of that number; fails when the store does.
pub async fn done(auth: Auth<User>, Params(case): Params<i64>) -> laravel::Result<Redirect> {
    let (user, round) = admin(&auth).await?;
    account_watch::close(&user, round, case)
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    Ok(Redirect::to(PAGE))
}
