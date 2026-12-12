//! The tab „Einladungen“: the admin invites a player under a name and hands
//! over the login link; the first visit takes the seat.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use polis_core::Param;

use super::{admin, read};
use crate::game::{self, accounts, audit};
use crate::models::{ROLE_PLAYER, User};

/// The form of a new invitation.
#[laravel::input]
#[validate(authenticated)]
pub struct NewInvitation {
    #[validate(required)]
    pub name: String,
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

/// Invites a player.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn store(auth: Auth<User>, Valid(form): Valid<NewInvitation>) -> laravel::Result<Redirect> {
    let (user, round_id) = admin(&auth).await?;
    let name = form.name.trim().to_owned();
    let round = game::load(round_id).await?;
    let longest = round.value(Param::RoundNameMaxChars);
    if i64::try_from(name.chars().count()).unwrap_or(i64::MAX) > longest {
        inertia::flash("refused", format!("Der Name ist länger als {longest} Zeichen"))?;
        return Ok(Redirect::to("/admin/einladungen"));
    }
    let player = accounts::open(round_id, &name, ROLE_PLAYER, Some(&name)).await?;
    audit::record(
        round_id,
        &user,
        "account.invite",
        &name,
        &format!("Konto {}", player.id),
    )
    .await?;
    Ok(Redirect::to("/admin/einladungen"))
}
