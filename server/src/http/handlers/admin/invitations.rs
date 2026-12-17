//! The tab „Einladungen“: the admin invites a player under a name and hands
//! over the login link; the first visit takes the seat. A game master is
//! invited the same way with the role `gm`: never a player, no seat (#168).

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use polis_core::Param;

use super::{admin, read};
use crate::game::{self, accounts, audit};
use crate::models::{ROLE_GM, ROLE_PLAYER, User};

/// The form of a new invitation.
#[laravel::input]
#[validate(authenticated)]
pub struct NewInvitation {
    #[validate(required)]
    pub name: String,
    /// `spieler` (the default) or `gm`.
    pub role: Option<String>,
}

/// Lists the invitations of the admin's round.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round) = admin(&auth).await?;
    read(&user, round, "Einladungen").await?;
    let invitations = accounts::invitations(round).await?;
    Ok(inertia::render(
        "Admin/Einladungen",
        props! { invitations => invitations },
    ))
}

/// Invites a player or a game master.
///
/// # Errors
///
/// 403 for anyone but an admin, 422 for an unknown role; fails when the store does.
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
    let account = accounts::open(round_id, &name, role, Some(&name)).await?;
    audit::record(
        round_id,
        &user,
        "account.invite",
        &name,
        &format!("Konto {} ({role})", account.id),
    )
    .await?;
    Ok(Redirect::to("/admin/einladungen"))
}
