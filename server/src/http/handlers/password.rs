//! Setting a password through a link of a mail (an invitation or a reset)
//! and „Passwort vergessen“ (issue #169, okf/architecture/accounts.md).

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};
use polis_core::Param;

use crate::auth::links::{self, Link, Purpose};
use crate::auth::{self, Numbers, password_problem, site_for};
use crate::game::accounts;
use crate::http::handlers::login;
use crate::mail::ResetMail;
use crate::models::User;

/// The status after „Passwort vergessen“; the same whether the address exists or not.
pub const SENT: &str = "Wenn die Adresse ein Konto hat, kommt gleich eine Mail mit einem Link";

/// A new password and its repetition.
#[laravel::input]
#[validate(anyone)]
pub struct NewPassword {
    #[validate(required)]
    pub password: String,
    #[serde(default)]
    pub password_confirmation: String,
}

/// The form of „Passwort vergessen“.
#[laravel::input]
#[validate(anyone)]
pub struct Forgotten {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

async fn link_of(token: &str) -> laravel::Result<Option<(Link, User)>> {
    let Some(link) = links::find(token).await? else {
        return Ok(None);
    };
    if !matches!(link.purpose, Purpose::Invite | Purpose::Reset) {
        return Ok(None);
    }
    let account = User::query().filter(User::id.eq(link.user_id)).first().await?;
    Ok(account.map(|account| (link, account)))
}

fn invalid_link() -> Page {
    inertia::render("Konto/LinkUngueltig", props! {})
}

/// The form for the password of a link; an expired or used link says so.
///
/// # Errors
///
/// Fails when the store does.
#[laravel::auth::page(reset_password)]
pub async fn show(Params(token): Params<String>) -> laravel::Result<Page> {
    let numbers = Numbers::current().await?;
    let Some((link, account)) = link_of(&token).await? else {
        return Ok(invalid_link());
    };
    Ok(inertia::render(
        "Konto/Passwort",
        props! {
            email => account.email,
            name => account.name,
            invitation => link.purpose == Purpose::Invite,
            min_chars => numbers.value(Param::AccountPasswordMinChars),
        },
    ))
}

/// Sets the password of a link; the link is used up and the address counts
/// as confirmed (the mail reached it).
///
/// # Errors
///
/// A validation error for a weak password; fails when the store does.
pub async fn store(
    auth: Auth<User>,
    session: Session,
    Params(token): Params<String>,
    Valid(form): Valid<NewPassword>,
) -> laravel::Result<Redirect> {
    let numbers = Numbers::current().await?;
    let min_chars = numbers.value(Param::AccountPasswordMinChars);
    let max_bytes = numbers.value(Param::AccountPasswordMaxBytes);
    if let Some(problem) = password_problem(&form.password, &form.password_confirmation, min_chars, max_bytes) {
        invalid!(password => problem);
    }
    let Some((link, account)) = link_of(&token).await? else {
        inertia::flash("refused", "Der Link ist abgelaufen oder schon benutzt")?;
        return Ok(Redirect::to("/anmelden"));
    };
    let hash = laravel::hash::make(&form.password).await?;
    if !links::set_password(&link, hash.as_str()).await? {
        inertia::flash("refused", "Der Link ist abgelaufen oder schon benutzt")?;
        return Ok(Redirect::to("/anmelden"));
    }
    let account = User::query()
        .filter(User::id.eq(account.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    let action = if link.purpose == Purpose::Invite {
        "account.password"
    } else {
        "account.reset"
    };
    auth::record(&account, action, "").await?;
    let setup = link.purpose == Purpose::Invite;
    login::after_password(&auth, &session, account, &numbers, setup).await
}

/// The form of „Passwort vergessen“.
pub async fn show_forgotten() -> Page {
    inertia::render("Konto/PasswortVergessen", props! {})
}

/// Mails a reset link to an account of the address; tells the same either
/// way. Throttled per IP.
///
/// # Errors
///
/// 429 after too many requests; fails when the store or the mail does.
pub async fn store_forgotten(request: ValidRequest<Forgotten>) -> laravel::Result<Redirect> {
    let numbers = Numbers::current().await?;
    let throttle = format!("mails:{}", request.request().ip());
    rate_limit::attempt(&throttle, Limit::per_hour(numbers.limit(Param::AccountMailsPerHour))).await??;
    if let Some(account) = accounts::by_address(&request.email).await? {
        let minutes = numbers.value(Param::AccountResetMinutes);
        let token = links::issue(account.id, Purpose::Reset, minutes.minutes()).await?;
        let link = format!("{}/konto/passwort/{token}", site_for(&account));
        mail::to(&account).send_background(ResetMail { link, minutes })?;
        auth::record(&account, "account.reset_mail", "").await?;
    }
    inertia::flash("status", SENT)?;
    Ok(Redirect::to("/anmelden"))
}
