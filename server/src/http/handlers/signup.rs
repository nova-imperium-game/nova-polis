//! Self sign-up, when the admin opened it („Selbstregistrierung“), and the
//! confirmation of its address (issue #169, okf/architecture/accounts.md).

use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};
use polis_core::Param;

use crate::auth::links::{self, Purpose};
use crate::auth::{self, Numbers, password_problem, site_for};
use crate::game::{self, accounts};
use crate::mail::{KnownAddressMail, VerifyMail};
use crate::models::{ROLE_PLAYER, User};

/// The status after a sign-up; the same whether the address was free or not.
pub const SENT: &str = "Fast geschafft: Bestätige deine Adresse über den Link in der Mail";

/// The form of the sign-up.
#[laravel::input]
#[validate(anyone)]
pub struct SignUp {
    #[validate(required)]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: String,
    #[serde(default)]
    pub password_confirmation: String,
}

/// The round a sign-up joins: the newest running one, if the admin opened sign-up there.
async fn open_round() -> laravel::Result<Option<(Numbers, i64)>> {
    let numbers = Numbers::current().await?;
    Ok(match numbers.round {
        Some(round) if numbers.value(Param::AccountSelfSignup) > 0 => Some((numbers, round)),
        _ => None,
    })
}

/// The form; 404 while sign-up is closed.
///
/// # Errors
///
/// 404 while closed; fails when the store does.
pub async fn show() -> laravel::Result<Page> {
    let Some((numbers, _)) = open_round().await? else {
        return Err(laravel::abort(StatusCode::NOT_FOUND));
    };
    Ok(inertia::render(
        "Konto/Registrieren",
        props! { min_chars => numbers.value(Param::AccountPasswordMinChars) },
    ))
}

/// Makes the account and mails the confirmation. A known address gets a
/// note instead, and the form tells the same. Throttled per IP.
///
/// # Errors
///
/// 404 while closed, 429 after too many requests, a validation error for a
/// bad name or password; fails when the store or the mail does.
pub async fn store(request: ValidRequest<SignUp>) -> laravel::Result<Redirect> {
    let Some((numbers, round_id)) = open_round().await? else {
        return Err(laravel::abort(StatusCode::NOT_FOUND));
    };
    let throttle = format!("mails:{}", request.request().ip());
    rate_limit::attempt(&throttle, Limit::per_hour(numbers.limit(Param::AccountMailsPerHour))).await??;
    let name = request.name.trim().to_owned();
    let round = game::newest_running()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    let longest = round.value(Param::RoundNameMaxChars);
    if name.is_empty() || i64::try_from(name.chars().count()).unwrap_or(i64::MAX) > longest {
        invalid!(name => format!("Der Name braucht 1 bis {longest} Zeichen"));
    }
    let min_chars = numbers.value(Param::AccountPasswordMinChars);
    let max_bytes = numbers.value(Param::AccountPasswordMaxBytes);
    if let Some(problem) = password_problem(&request.password, &request.password_confirmation, min_chars, max_bytes) {
        invalid!(password => problem);
    }
    match accounts::open(round_id, &name, &request.email, ROLE_PLAYER, Some(&name)).await? {
        Ok(mut account) => {
            let password = request.password.as_str();
            update!(account { password: password }).await?;
            let hours = numbers.value(Param::AccountVerifyHours);
            let token = links::issue(account.id, Purpose::Verify, hours.hours()).await?;
            let link = format!("{}/konto/bestaetigen/{token}", site_for(&account));
            mail::to(&account).send_background(VerifyMail {
                name: account.name.clone(),
                link,
                hours,
            })?;
            auth::record(&account, "account.signup", "").await?;
        }
        Err(_) => {
            if let Some(known) = accounts::by_address(&request.email).await? {
                let link = format!("{}/passwort-vergessen", site_for(&known));
                mail::to(&known).send_background(KnownAddressMail { link })?;
                auth::record(&known, "account.signup_known", "").await?;
            }
        }
    }
    inertia::flash("status", SENT)?;
    Ok(Redirect::to("/anmelden"))
}

/// Confirms the address of a sign-up.
///
/// # Errors
///
/// Fails when the store does.
pub async fn verify(Params(token): Params<String>) -> laravel::Result<Response> {
    let link = links::find(&token)
        .await?
        .filter(|link| link.purpose == Purpose::Verify);
    let Some(link) = link else {
        return Ok(inertia::render("Konto/LinkUngueltig", props! {}).into_response());
    };
    let account = User::query().filter(User::id.eq(link.user_id)).first().await?;
    let Some(account) = account else {
        return Ok(inertia::render("Konto/LinkUngueltig", props! {}).into_response());
    };
    if links::consume(&link).await? {
        let mut account = account;
        update!(account {
            email_verified_at: laravel::now()
        })
        .await?;
        auth::record(&account, "account.verify", "").await?;
    }
    inertia::flash("status", "Deine Adresse ist bestätigt. Du kannst dich jetzt anmelden.")?;
    Ok(Redirect::to("/anmelden").into_response())
}
