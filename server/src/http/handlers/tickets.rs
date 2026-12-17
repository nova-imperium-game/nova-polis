//! The tickets of a player (Sys/Tickets, #729): file one with the context of
//! the moment, read the own ones and write back and forth with the game
//! master (the player's view never carries the account of the master).

use laravel::auth::Auth;
use laravel::prelude::*;
use polis_core::Param;
use serde_json::{Value, json};

use crate::game::tickets::{self, Detail, Filing};
use crate::game::{self, audit, game_time_label};
use crate::models::User;

/// The window of the ticket itself is not part of the context.
const OWN_WINDOW: &str = "ticket";

/// A ticket to file: the category, the text and the keys of the windows open
/// in the shell.
#[laravel::input]
#[validate(authenticated)]
pub struct NewTicket {
    pub category: i64,
    /// Empty text arrives as none: the handler answers it with 422.
    pub text: Option<String>,
    #[serde(default)]
    pub windows: Vec<String>,
}

/// A message of the player in a ticket.
#[laravel::input]
#[validate(authenticated)]
pub struct Reply {
    /// Empty text arrives as none: the handler answers it with 422.
    pub text: Option<String>,
}

/// The account, its round and its seat; 403 without a seat.
async fn seated(auth: &Auth<User>) -> laravel::Result<(User, i64, i64)> {
    let user = auth
        .user()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    let (Some(round), Some(seat)) = (user.round_id, user.seat) else {
        return Err(laravel::abort(StatusCode::FORBIDDEN));
    };
    Ok((user, round, seat))
}

/// The id of an account as the store counts it.
///
/// # Errors
///
/// Fails for an id no store row can have.
pub fn account(user: &User) -> laravel::Result<i64> {
    i64::try_from(user.id).map_err(|_| laravel::abort(StatusCode::FORBIDDEN))
}

/// The text of a message: trimmed, not empty and not longer than
/// `tickets.text_max_chars`.
///
/// # Errors
///
/// 422 when it is not.
pub fn checked(text: Option<&str>, longest: i64) -> laravel::Result<String> {
    let text = text.unwrap_or_default().trim();
    let length = i64::try_from(text.chars().count()).unwrap_or(i64::MAX);
    if text.is_empty() || length > longest {
        return Err(laravel::abort(StatusCode::UNPROCESSABLE_ENTITY));
    }
    Ok(text.to_owned())
}

/// The categories on offer and the own tickets.
///
/// # Errors
///
/// 403 without a seat; fails when the store does.
pub async fn index(auth: Auth<User>) -> laravel::Result<Json<Value>> {
    let (user, round, _seat) = seated(&auth).await?;
    let account = account(&user)?;
    let rows = game::load(round).await?.value(Param::TicketsListRows);
    Ok(Json(json!({
        "categories": tickets::categories(false).await?,
        "tickets": tickets::of_user(account, round, rows).await?,
    })))
}

/// One own ticket with its conversation; the game master has no name here.
///
/// # Errors
///
/// 403 without a seat, 404 for a ticket of someone else; fails when the store does.
pub async fn show(auth: Auth<User>, Params(ticket): Params<i64>) -> laravel::Result<Json<Detail>> {
    let (user, round, _seat) = seated(&auth).await?;
    let account = account(&user)?;
    let detail = tickets::detail(round, ticket)
        .await?
        .filter(|found| found.user == account)
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    Ok(Json(detail))
}

/// Files a ticket with its context: the windows open, the round, the game
/// time and the realm.
///
/// # Errors
///
/// 403 without a seat, 422 for an empty or too long text or a category that is
/// not on offer; fails when the store does.
pub async fn store(auth: Auth<User>, Valid(form): Valid<NewTicket>) -> laravel::Result<Json<Value>> {
    let (user, round_id, seat) = seated(&auth).await?;
    let account = account(&user)?;
    let round = game::load(round_id).await?;
    let text = checked(form.text.as_deref(), round.value(Param::TicketsTextMaxChars))?;
    if !tickets::offered(form.category).await? {
        return Err(laravel::abort(StatusCode::UNPROCESSABLE_ENTITY));
    }
    let widest = usize::try_from(round.value(Param::TicketsKeyMaxChars)).unwrap_or_default();
    let count = usize::try_from(round.value(Param::TicketsWindowsMax)).unwrap_or_default();
    let windows: Vec<&String> = form
        .windows
        .iter()
        .filter(|window| window.as_str() != OWN_WINDOW && window.chars().count() <= widest)
        .take(count)
        .collect();
    let realm =
        u32::try_from(seat).map_or_else(|_| String::new(), |number| round.name_of(polis_core::PlayerId(number)));
    let context = json!({
        "realm": realm,
        "windows": windows,
        "round": round.number,
        "time": game_time_label(round.game_time()),
    });
    let ticket = tickets::file(Filing {
        round: round_id,
        user: account,
        seat,
        category: form.category,
        text: text.clone(),
        context,
    })
    .await?;
    audit::record(round_id, &user, "ticket.open", &realm, &text).await?;
    Ok(Json(json!({ "id": ticket })))
}

/// The player writes in an own ticket; it is open again.
///
/// # Errors
///
/// 403 without a seat, 404 for a ticket of someone else, 422 for an empty or
/// too long text and for a closed ticket; fails when the store does.
pub async fn reply(
    auth: Auth<User>,
    Params(ticket): Params<i64>,
    Valid(form): Valid<Reply>,
) -> laravel::Result<Json<Value>> {
    let (user, round_id, _seat) = seated(&auth).await?;
    let account = account(&user)?;
    let longest = game::load(round_id).await?.value(Param::TicketsTextMaxChars);
    let text = checked(form.text.as_deref(), longest)?;
    tickets::detail(round_id, ticket)
        .await?
        .filter(|found| found.user == account)
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    if !tickets::speak(ticket, false, account, &text).await? {
        return Err(laravel::abort(StatusCode::UNPROCESSABLE_ENTITY));
    }
    Ok(Json(json!({ "id": ticket })))
}
