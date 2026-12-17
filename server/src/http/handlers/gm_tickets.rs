//! The tickets on the surface of the game master (Sys/Tickets, #729): the
//! table of the tickets of the round, one ticket with its context and its
//! conversation, the answer (which also reaches the player as a notice in
//! „Funk“) and the closing. Every read and every step stands in the log.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use polis_core::gm::{Note, Order};
use polis_core::{Command, Param, PlayerId};

use super::master::master_of;
use super::tickets::{account, checked};
use crate::game::tickets::{self, Detail};
use crate::game::{self, audit};
use crate::models::User;

/// The answer of the game master.
#[laravel::input]
#[validate(authenticated)]
pub struct Answer {
    /// Empty text arrives as none: the handler answers it with 422.
    pub text: Option<String>,
}

/// The ticket `ticket` of the round, 404 when the round has none.
async fn found(round: i64, ticket: i64) -> laravel::Result<Detail> {
    tickets::detail(round, ticket)
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))
}

/// The table of the tickets, the newest first.
///
/// # Errors
///
/// 403 for anyone but a game master or an admin without a seat; fails when
/// the store does.
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round) = master_of(&auth).await?;
    let rows = game::load(round).await?.value(Param::TicketsListRows);
    audit::record(round, &user, "gm.read", "Tickets", "").await?;
    let admin = user.is_admin();
    Ok(inertia::render(
        "Gm/Tickets",
        props! { tickets => tickets::of_round(round, rows).await?, admin => admin },
    ))
}

/// One ticket with its context and its conversation.
///
/// # Errors
///
/// 403 for anyone but a game master or an admin without a seat, 404 for an
/// unknown ticket; fails when the store does.
pub async fn show(auth: Auth<User>, Params(ticket): Params<i64>) -> laravel::Result<Page> {
    let (user, round) = master_of(&auth).await?;
    let detail = found(round, ticket).await?;
    audit::record(round, &user, "gm.read", &format!("Ticket {ticket}"), "").await?;
    let admin = user.is_admin();
    Ok(inertia::render(
        "Gm/Ticket",
        props! { ticket => detail, admin => admin },
    ))
}

/// Answers a ticket: the answer joins the conversation and reaches the
/// realm as a message of the game master.
///
/// # Errors
///
/// 403 for anyone but a game master or an admin without a seat, 404 for an
/// unknown ticket, 422 for an empty or too long text; a closed ticket or a
/// player who left the realm is refused with a note; fails when the store does.
pub async fn answer(
    auth: Auth<User>,
    Params(ticket): Params<i64>,
    Valid(form): Valid<Answer>,
) -> laravel::Result<Redirect> {
    let (user, round_id) = master_of(&auth).await?;
    let detail = found(round_id, ticket).await?;
    let longest = game::load(round_id).await?.value(Param::TicketsTextMaxChars);
    let text = checked(form.text.as_deref(), longest)?;
    let back = format!("/gm/tickets/{ticket}");
    let seat = u32::try_from(detail.entry.seat).map_err(|_| laravel::abort(StatusCode::NOT_FOUND))?;
    // the answer goes to the account that filed the ticket, never to a new
    // holder of its old seat
    if !tickets::holds(detail.user, round_id, detail.entry.seat).await? {
        inertia::flash("refusal", "Der Spieler sitzt nicht mehr in diesem Reich".to_owned())?;
        return Ok(Redirect::to(&back));
    }
    // stored first and in one step, so a failing store sends no notice
    if !tickets::speak(ticket, true, account(&user)?, &text).await? {
        inertia::flash("refusal", "Das Ticket ist geschlossen".to_owned())?;
        return Ok(Redirect::to(&back));
    }
    let note = Note {
        reason: text.clone(),
        notify: true,
    };
    let order = Order::Message {
        player: PlayerId(seat),
        note,
    };
    if let Err(refusal) = game::play(round_id, Command::Gm(order)).await? {
        inertia::flash("refusal", refusal.to_string())?;
    }
    audit::record(round_id, &user, "gm.ticket.answer", &detail.entry.realm, &text).await?;
    Ok(Redirect::to(&back))
}

/// Closes a ticket.
///
/// # Errors
///
/// 403 for anyone but a game master or an admin without a seat, 404 for an
/// unknown ticket; fails when the store does.
pub async fn close(auth: Auth<User>, Params(ticket): Params<i64>) -> laravel::Result<Redirect> {
    let (user, round_id) = master_of(&auth).await?;
    let detail = found(round_id, ticket).await?;
    tickets::close(ticket).await?;
    audit::record(
        round_id,
        &user,
        "gm.ticket.close",
        &detail.entry.realm,
        &detail.entry.text,
    )
    .await?;
    Ok(Redirect::to(format!("/gm/tickets/{ticket}")))
}
