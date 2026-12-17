//! „Zweiter Faktor“: an authenticator app with recovery codes. Admins and
//! game masters set it up before their first login, and after an admin reset
//! only through the link of the mail; players may (issue #169,
//! okf/architecture/accounts.md).

use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;
use polis_core::Param;

use laravel::hash::Password;
use laravel::inertia::Page;
use laravel::validation::ValidRequest;

use crate::auth::links::{self, Purpose};
use crate::auth::{self, Numbers, factors, totp};
use crate::http::handlers::login::{self, NO_FACTOR, PENDING, SecondStep};
use crate::models::User;

/// The form of a factor link: the password of the account.
#[laravel::input]
#[validate(anyone)]
pub struct LinkPassword {
    #[validate(required)]
    pub password: Password,
}

/// The session key of the recovery codes until they are shown.
pub const CODES: &str = "account.codes";

/// The account that sets up a factor: the logged-in one, or the one between
/// password and the required setup; and whether it is the latter.
async fn account_at(auth: &Auth<User>, session: &Session) -> laravel::Result<Option<(User, bool)>> {
    if let Some(user) = auth.user().await? {
        if user.second_factor_at.is_none() && user.needs_second_factor() {
            // Reset by the admin: a session of old sets up nothing, the mail link does.
            auth.logout().await?;
            inertia::flash("refused", NO_FACTOR)?;
            return Ok(None);
        }
        return Ok(Some((user, false)));
    }
    Ok(login::pending(session)
        .await?
        .filter(|user| user.second_factor_at.is_none())
        .map(|user| (user, true)))
}

/// The setup page: the secret as text, link and QR code; or, with a factor
/// already set up, whether it may be removed.
///
/// # Errors
///
/// Fails when the store or the encryption does.
pub async fn show(auth: Auth<User>, session: Session) -> laravel::Result<Response> {
    let Some((user, _)) = account_at(&auth, &session).await? else {
        return Ok(Redirect::to("/anmelden").into_response());
    };
    if user.second_factor_at.is_some() {
        return Ok(inertia::render(
            "Konto/ZweiterFaktor",
            props! { configured => true, removable => !user.needs_second_factor() },
        )
        .into_response());
    }
    let secret = factors::pending_secret(&user).await?;
    let app_link = totp::app_link(&secret, &user.email).unwrap_or_default();
    let qr_code = totp::qr_svg(&app_link).unwrap_or_default();
    Ok(inertia::render(
        "Konto/ZweiterFaktor",
        props! {
            configured => false,
            required => user.needs_second_factor(),
            secret => secret,
            uri => app_link,
            qr => qr_code,
        },
    )
    .into_response())
}

/// Confirms the app with a code; shows the recovery codes next. An account
/// in the middle of its login is logged in now.
///
/// # Errors
///
/// 429 after too many wrong codes, a validation error for a wrong one;
/// fails when the store does.
pub async fn store(auth: Auth<User>, session: Session, Valid(form): Valid<SecondStep>) -> laravel::Result<Redirect> {
    let Some((user, logging_in)) = account_at(&auth, &session).await? else {
        return Ok(Redirect::to("/anmelden"));
    };
    let numbers = Numbers::current().await?;
    let limit = Limit::per_minute(numbers.limit(Param::AccountCodeFailuresPerMinute));
    let throttle = format!("code:{}", user.id);
    rate_limit::check(&throttle, limit).await??;
    let skew = numbers.value(Param::AccountCodeSkewSteps);
    if !factors::confirm(&user, &form.code, skew).await? {
        rate_limit::hit(&throttle, limit).await?;
        invalid!(code => "Der Code stimmt nicht; prüfe die Uhrzeit des Geräts");
    }
    rate_limit::clear(&throttle).await?;
    let codes = factors::issue_recovery(&user, numbers.value(Param::AccountRecoveryCodes)).await?;
    auth::record(&user, "factor.setup", "App").await?;
    if logging_in {
        session.forget(PENDING);
        login::sign_in(&auth, &user, "login").await?;
    }
    session.put(CODES, codes);
    Ok(Redirect::to("/konto/codes"))
}

/// The recovery codes, shown once.
///
/// # Errors
///
/// 403 for a guest.
pub async fn codes(Authenticated(_user): Authenticated<User>, session: Session) -> Response {
    let codes: Vec<String> = session.pull(CODES).unwrap_or_default();
    inertia::render("Konto/Codes", props! { codes => codes }).into_response()
}

/// A player removes the second factor; admins and game masters cannot.
///
/// # Errors
///
/// 403 for admins and game masters; fails when the store does.
pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    if user.needs_second_factor() {
        return Err(laravel::abort(StatusCode::FORBIDDEN));
    }
    factors::reset(&user).await?;
    auth::record(&user, "factor.remove", "").await?;
    Ok(Redirect::to("/konto/zweiter-faktor"))
}

async fn factor_link(token: &str) -> laravel::Result<Option<(links::Link, User)>> {
    let Some(link) = links::find(token).await?.filter(|link| link.purpose == Purpose::Factor) else {
        return Ok(None);
    };
    let account = User::query().filter(User::id.eq(link.user_id)).first().await?;
    Ok(account.map(|account| (link, account)))
}

/// The page of a factor link: the password confirms the owner of the mail.
///
/// # Errors
///
/// Fails when the store does.
pub async fn show_link(Params(token): Params<String>) -> laravel::Result<Page> {
    let Some((_, account)) = factor_link(&token).await? else {
        return Ok(inertia::render("Konto/LinkUngueltig", props! {}));
    };
    Ok(inertia::render(
        "Konto/FaktorNeu",
        props! { email => account.email, name => account.name },
    ))
}

/// Takes the password of a factor link, throttled like a login, uses the
/// link up and leads to the setup of the new factor.
///
/// # Errors
///
/// 429 after too many failures, a validation error for a wrong password;
/// fails when the store does.
pub async fn store_link(
    auth: Auth<User>,
    session: Session,
    Params(token): Params<String>,
    form: ValidRequest<LinkPassword>,
) -> laravel::Result<Redirect> {
    let Some((link, account)) = factor_link(&token).await? else {
        inertia::flash("refused", "Der Link ist abgelaufen oder schon benutzt")?;
        return Ok(Redirect::to("/anmelden"));
    };
    let numbers = Numbers::current().await?;
    let limit = Limit::per_minute(numbers.limit(Param::AccountLoginFailuresPerMinute));
    let throttle = format!("login:{}|{}", account.email, form.request().ip());
    rate_limit::check(&throttle, limit).await??;
    let Some(user) = auth.validate(&account.email, &form.password).await? else {
        rate_limit::hit(&throttle, limit).await?;
        auth::record(&account, "login.failed", "Passwort falsch (Faktor-Link)").await?;
        invalid!(password => "Das Passwort stimmt nicht");
    };
    rate_limit::clear(&throttle).await?;
    if !links::consume(&link).await? {
        inertia::flash("refused", "Der Link ist abgelaufen oder schon benutzt")?;
        return Ok(Redirect::to("/anmelden"));
    }
    auth::record(&user, "factor.link", "").await?;
    login::after_password(&auth, &session, user, &numbers, true).await
}
