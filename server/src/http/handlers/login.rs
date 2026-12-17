//! „Anmelden“: email and password, then the second factor where the account
//! has one; admins and game masters without one set it up only through a mail link. „Abmelden“
//! ends the session (issue #169, okf/architecture/accounts.md).

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};
use polis_core::Param;
use serde::{Deserialize, Serialize};

use crate::auth::{self, Numbers, factors, normalize_email, now_ms};
use crate::http::handlers::seats;
use crate::models::User;

/// The session key of an account between password and second factor.
pub const PENDING: &str = "login.pending";

/// The message of a failed login; it never tells whether the address exists.
pub const WRONG: &str = "E-Mail-Adresse oder Passwort stimmt nicht";

/// An account that gave its password and still owes the second factor.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Pending {
    /// The account.
    pub user: u64,
    /// Until when (wall ms) the second step may follow.
    pub until_ms: i64,
}

/// The form of the login.
#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

/// The form of the second step.
#[laravel::input]
#[validate(anyone)]
pub struct SecondStep {
    #[validate(required)]
    pub code: String,
}

/// The login page.
///
/// # Errors
///
/// Fails when the store does.
#[laravel::auth::page(login)]
pub async fn show() -> laravel::Result<Page> {
    let numbers = Numbers::current().await?;
    let signup_open = numbers.round.is_some() && numbers.value(Param::AccountSelfSignup) > 0;
    Ok(inertia::render("Konto/Anmelden", props! { signup_open => signup_open }))
}

/// Checks email and password, throttled per address and IP.
///
/// # Errors
///
/// 429 after too many failures, a validation error for a wrong pair or an
/// unconfirmed address; fails when the store does.
pub async fn store(auth: Auth<User>, session: Session, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let numbers = Numbers::current().await?;
    let limit = Limit::per_minute(numbers.limit(Param::AccountLoginFailuresPerMinute));
    let email = normalize_email(&login.email);
    let throttle = format!("login:{email}|{}", login.request().ip());
    rate_limit::check(&throttle, limit).await??;
    let Some(user) = auth.validate(&email, &login.password).await? else {
        rate_limit::hit(&throttle, limit).await?;
        if let Some(known) = crate::game::accounts::by_address(&email).await? {
            auth::record(&known, "login.failed", "Passwort falsch").await?;
        }
        invalid!(email => WRONG);
    };
    if user.email_verified_at.is_none() {
        invalid!(email => "Bitte bestätige zuerst deine E-Mail-Adresse über den Link in der Mail");
    }
    rate_limit::clear(&throttle).await?;
    after_password(&auth, &session, user, &numbers, false).await
}

/// The refusal of an admin or game master without a second factor outside
/// an invitation or factor link.
pub const NO_FACTOR: &str =
    "Dein Konto braucht einen zweiten Faktor. Richte ihn über den Link ein, den dir die Verwaltung per Mail schickt.";

/// What follows a correct password: the code, the setup of a second factor
/// (admins and game masters, only when `setup` — through the link of an
/// invitation or of a factor reset, never with the password alone), or the game.
///
/// # Errors
///
/// Fails when the store does.
pub async fn after_password(
    auth: &Auth<User>,
    session: &Session,
    user: User,
    numbers: &Numbers,
    setup: bool,
) -> laravel::Result<Redirect> {
    if user.second_factor_at.is_none() && user.needs_second_factor() && !setup {
        auth::record(&user, "login.no_factor", "zweiter Faktor fehlt").await?;
        inertia::flash("refused", NO_FACTOR)?;
        return Ok(Redirect::to("/anmelden"));
    }
    if user.second_factor_at.is_some() || user.needs_second_factor() {
        let minutes = numbers.value(Param::AccountPendingMinutes);
        let pending = Pending {
            user: user.id,
            until_ms: auth::later_ms(minutes.minutes())?,
        };
        session.put(PENDING, pending);
        let next = if user.second_factor_at.is_some() {
            "/anmelden/code"
        } else {
            "/konto/zweiter-faktor"
        };
        return Ok(Redirect::to(next));
    }
    enter(auth, &user, "login").await
}

/// The account waiting for its second step, if its time has not run out.
///
/// # Errors
///
/// Fails when the store does.
pub async fn pending(session: &Session) -> laravel::Result<Option<User>> {
    let Some(waiting) = session.get::<Pending>(PENDING) else {
        return Ok(None);
    };
    if waiting.until_ms < now_ms() {
        session.forget(PENDING);
        return Ok(None);
    }
    User::query().filter(User::id.eq(waiting.user)).first().await
}

/// Logs the account in, logs it, and takes its seat on the first login.
///
/// # Errors
///
/// Fails when the store does.
pub async fn enter(auth: &Auth<User>, user: &User, action: &str) -> laravel::Result<Redirect> {
    sign_in(auth, user, action).await?;
    Ok(Redirect::to("/"))
}

/// Logs the account in and logs it; a player takes the seat on the first login.
///
/// # Errors
///
/// Fails when the store does.
pub async fn sign_in(auth: &Auth<User>, user: &User, action: &str) -> laravel::Result<()> {
    auth.login(user).await?;
    auth::record(user, action, "").await?;
    if let (None, Some(name), Some(round)) = (user.seat, user.invited_name.clone(), user.round_id)
        && !user.needs_second_factor()
    {
        // A refused name leaves the join form to the player...
        let _ = seats::join(user, round, &name).await?;
    }
    Ok(())
}

/// The page of the second step.
///
/// # Errors
///
/// Fails when the store does.
pub async fn show_code(session: Session) -> laravel::Result<Response> {
    if pending(&session).await?.is_none() {
        return Ok(Redirect::to("/anmelden").into_response());
    }
    Ok(inertia::render("Konto/Code", props! {}).into_response())
}

/// Takes a code of the app or a recovery code, throttled per account.
///
/// # Errors
///
/// 429 after too many wrong codes, a validation error for a wrong one;
/// fails when the store does.
pub async fn store_code(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<SecondStep>,
) -> laravel::Result<Redirect> {
    let Some(user) = pending(&session).await? else {
        return Ok(Redirect::to("/anmelden"));
    };
    let numbers = Numbers::current().await?;
    let limit = Limit::per_minute(numbers.limit(Param::AccountCodeFailuresPerMinute));
    let throttle = format!("code:{}", user.id);
    rate_limit::check(&throttle, limit).await??;
    let entered = form.code.trim();
    let skew = numbers.value(Param::AccountCodeSkewSteps);
    let action = if factors::verify(&user, entered, skew).await? {
        "login.code"
    } else if factors::use_recovery(&user, entered).await? {
        "login.recovery"
    } else {
        rate_limit::hit(&throttle, limit).await?;
        auth::record(&user, "login.code_failed", "").await?;
        invalid!(code => "Der Code stimmt nicht");
    };
    rate_limit::clear(&throttle).await?;
    session.forget(PENDING);
    enter(&auth, &user, action).await
}

/// Logs out.
///
/// # Errors
///
/// Fails when the session store does.
pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    if let Some(user) = auth.user().await? {
        auth::record(&user, "logout", "").await?;
    }
    auth.logout().await?;
    Ok(Redirect::to("/anmelden"))
}
