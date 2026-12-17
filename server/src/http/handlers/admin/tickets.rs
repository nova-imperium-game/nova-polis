//! The tab „Tickets“: the admin keeps the categories of the tickets (add,
//! rename, switch off and on), live and for all rounds (Sys/Tickets, #729).

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use polis_core::Param;

use super::{admin, read};
use crate::game::tickets::{self, Category};
use crate::game::{self, audit};
use crate::models::User;

/// The name of a category.
#[laravel::input]
#[validate(authenticated)]
pub struct Name {
    pub name: String,
}

/// Whether a category is on offer.
#[laravel::input]
#[validate(authenticated)]
pub struct Switch {
    pub active: bool,
}

const PAGE: &str = "/admin/tickets";

/// Lists the categories, those that are off included.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round) = admin(&auth).await?;
    read(&user, round, "Tickets").await?;
    let categories = tickets::categories(true).await?;
    Ok(inertia::render("Admin/Tickets", props! { categories => categories }))
}

/// The name, trimmed; `None` (and a note to the admin) when it is empty or
/// longer than `round.name_max_chars`.
async fn named(round: i64, given: &str) -> laravel::Result<Option<String>> {
    let name = given.trim();
    let longest = game::load(round).await?.value(Param::RoundNameMaxChars);
    if name.is_empty() || i64::try_from(name.chars().count()).unwrap_or(i64::MAX) > longest {
        inertia::flash(
            "refused",
            format!("Der Name ist leer oder länger als {longest} Zeichen"),
        )?;
        return Ok(None);
    }
    Ok(Some(name.to_owned()))
}

/// The category with its id, 404 when there is none.
async fn category(number: i64) -> laravel::Result<Category> {
    tickets::categories(true)
        .await?
        .into_iter()
        .find(|candidate| candidate.id == number)
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))
}

/// Adds a category.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn store(auth: Auth<User>, Valid(form): Valid<Name>) -> laravel::Result<Redirect> {
    let (user, round) = admin(&auth).await?;
    if let Some(name) = named(round, &form.name).await? {
        tickets::add_category(&name).await?;
        audit::record(round, &user, "ticket.category", &name, "angelegt").await?;
    }
    Ok(Redirect::to(PAGE))
}

/// Renames a category.
///
/// # Errors
///
/// 403 for anyone but an admin, 404 for an unknown category; fails when the
/// store does.
pub async fn rename(
    auth: Auth<User>,
    Params(number): Params<i64>,
    Valid(form): Valid<Name>,
) -> laravel::Result<Redirect> {
    let (user, round) = admin(&auth).await?;
    let before = category(number).await?;
    if let Some(name) = named(round, &form.name).await? {
        tickets::rename_category(number, &name).await?;
        audit::record(
            round,
            &user,
            "ticket.category",
            &name,
            &format!("umbenannt: {} → {name}", before.name),
        )
        .await?;
    }
    Ok(Redirect::to(PAGE))
}

/// Switches a category off or on.
///
/// # Errors
///
/// 403 for anyone but an admin, 404 for an unknown category; fails when the
/// store does.
pub async fn switch(
    auth: Auth<User>,
    Params(number): Params<i64>,
    Valid(form): Valid<Switch>,
) -> laravel::Result<Redirect> {
    let (user, round) = admin(&auth).await?;
    let before = category(number).await?;
    tickets::set_category(number, form.active).await?;
    let detail = if form.active { "eingeschaltet" } else { "abgeschaltet" };
    audit::record(round, &user, "ticket.category", &before.name, detail).await?;
    Ok(Redirect::to(PAGE))
}
