//! The tab „Einladungen“: the admin invites a player by name and email
//! (a mail with a link that sets the password), sends a link again, resets
//! a lost second factor and opens or closes self sign-up (issue #169).
//! A game master is invited the same way with the role `gm`: never a
//! player, no seat (#168).

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::prelude::*;
use laravel::time::ToSpan;
use polis_core::Param;
use serde_json::json;

use super::{admin, read};
use crate::auth::links::{self, Purpose};
use crate::auth::{factors, site_for};
use crate::game::numbers::{self, Outcome};
use crate::game::{self, accounts, audit};
use crate::mail::{FactorMail, InviteMail};
use crate::models::{ROLE_GM, ROLE_PLAYER, User};

/// The form of a new invitation.
#[laravel::input]
#[validate(authenticated)]
pub struct NewInvitation {
    #[validate(required)]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    /// `spieler` (the default) or `gm`.
    pub role: Option<String>,
}

/// The switch of self sign-up.
#[laravel::input]
#[validate(authenticated)]
pub struct SignUpSwitch {
    #[validate(required)]
    pub open: String,
}

/// Lists the invitations of the admin's round and the state of sign-up.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round_id) = admin(&auth).await?;
    read(&user, round_id, "Einladungen").await?;
    let invitations = accounts::invitations(round_id).await?;
    let round = game::load(round_id).await?;
    let signup_open = round.value(Param::AccountSelfSignup) > 0;
    Ok(inertia::render(
        "Admin/Einladungen",
        props! { invitations => invitations, signup_open => signup_open },
    ))
}

/// Mails an invitation link to `account`.
///
/// # Errors
///
/// Fails when the store or the mail does.
pub async fn send_invitation(account: &User, hours: i64) -> laravel::Result<()> {
    let token = links::issue(account.id, Purpose::Invite, hours.hours()).await?;
    let link = format!("{}/konto/passwort/{token}", site_for(account));
    mail::to(account).send_background(InviteMail {
        name: account.invited_name.clone().unwrap_or_else(|| account.name.clone()),
        link,
        hours,
    })
}

/// Invites a player or a game master: makes the account and mails the link.
///
/// # Errors
///
/// 403 for anyone but an admin, 422 for an unknown role; fails when the store or the mail does.
pub async fn store(auth: Auth<User>, Valid(form): Valid<NewInvitation>) -> laravel::Result<Redirect> {
    let (user, round_id) = admin(&auth).await?;
    let name = form.name.trim().to_owned();
    let round = game::load(round_id).await?;
    let longest = round.value(Param::RoundNameMaxChars);
    if i64::try_from(name.chars().count()).unwrap_or(i64::MAX) > longest {
        inertia::flash("refused", format!("Der Name ist länger als {longest} Zeichen"))?;
        return Ok(Redirect::to("/admin/einladungen"));
    }
    let role = match form.role.as_deref().unwrap_or(ROLE_PLAYER) {
        ROLE_PLAYER => ROLE_PLAYER,
        ROLE_GM => ROLE_GM,
        _ => return Err(laravel::abort(StatusCode::UNPROCESSABLE_ENTITY)),
    };
    let account = match accounts::open(round_id, &name, &form.email, role, Some(&name)).await? {
        Ok(account) => account,
        Err(refusal) => {
            inertia::flash("refused", refusal)?;
            return Ok(Redirect::to("/admin/einladungen"));
        }
    };
    send_invitation(&account, round.value(Param::AccountInviteHours)).await?;
    audit::record(
        round_id,
        &user,
        "account.invite",
        &name,
        &format!("Konto {}, {} ({role})", account.id, account.email),
    )
    .await?;
    Ok(Redirect::to("/admin/einladungen"))
}

/// An account of the admin's round, else 404.
async fn account_of(round_id: i64, id: u64) -> laravel::Result<User> {
    User::query()
        .filter(User::id.eq(id))
        .first()
        .await?
        .filter(|account| account.round_id == Some(round_id))
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))
}

/// Sends the invitation again (a new link; the old one stops working), as
/// long as the password is not set.
///
/// # Errors
///
/// 403 for anyone but an admin, 404 for an account of another round; fails
/// when the store or the mail does.
pub async fn resend(auth: Auth<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let (user, round_id) = admin(&auth).await?;
    let account = account_of(round_id, id).await?;
    if account.email_verified_at.is_some() {
        inertia::flash("refused", "Das Konto hat sein Passwort schon gesetzt")?;
        return Ok(Redirect::to("/admin/einladungen"));
    }
    let round = game::load(round_id).await?;
    send_invitation(&account, round.value(Param::AccountInviteHours)).await?;
    audit::record(round_id, &user, "account.invite_again", &account.name, &account.email).await?;
    Ok(Redirect::to("/admin/einladungen"))
}

/// Resets the second factor of an account after a loss: its app and its
/// recovery codes stop working, and the account gets a mail with a link that,
/// with its password, leads to the setup of a new one (Peter, issue #169).
///
/// # Errors
///
/// 403 for anyone but an admin, 404 for an account of another round; fails
/// when the store does.
pub async fn reset_factor(auth: Auth<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let (user, round_id) = admin(&auth).await?;
    let account = account_of(round_id, id).await?;
    factors::reset(&account).await?;
    let hours = game::load(round_id).await?.value(Param::AccountInviteHours);
    let token = links::issue(account.id, Purpose::Factor, hours.hours()).await?;
    let link = format!("{}/konto/zweiter-faktor/neu/{token}", site_for(&account));
    mail::to(&account).send_background(FactorMail {
        name: account.name.clone(),
        link,
        hours,
    })?;
    audit::record(round_id, &user, "factor.reset", &account.name, &account.email).await?;
    Ok(Redirect::to("/admin/einladungen"))
}

/// Opens (1) or closes (0) self sign-up: the number `account.self_signup`,
/// changed and logged like every number.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn signup(auth: Auth<User>, Valid(form): Valid<SignUpSwitch>) -> laravel::Result<Redirect> {
    let (user, round_id) = admin(&auth).await?;
    let value = i64::from(form.open.trim() == "1");
    if let Outcome::Refused(message) = numbers::change(&user, round_id, Param::AccountSelfSignup, value).await? {
        inertia::flash("refused", json!(message))?;
    }
    Ok(Redirect::to("/admin/einladungen"))
}
