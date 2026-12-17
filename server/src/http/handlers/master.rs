//! The surface of the game master (#168): the table of the realms
//! (`/gm/reiche`), one realm (`/gm/reiche/{seat}`), the interventions
//! (`POST /gm/eingriff`) and the read-only view of the game as a player
//! sees it (`POST /gm/ansehen`). Only game masters and admins without a seat
//! get in; every page read and every step stands in the log, a step with its
//! reason and whether the realm was told.

use laravel::auth::Auth;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use polis_core::gm::{Note, Order};
use polis_core::{Command, EventKind, Good, Place, PlayerId};

use crate::game::windows::master;
use crate::game::{self, audit};
use crate::models::User;

/// The realm to look at; 0 looks at none.
#[laravel::input]
#[validate(authenticated)]
pub struct Viewing {
    pub seat: u32,
}

/// An intervention: `adjust` (a store of a world), `ore` (the home world)
/// or `message`.
#[laravel::input]
#[validate(authenticated)]
pub struct Intervention {
    #[validate(required)]
    pub order: String,
    pub seat: u32,
    /// The world of `adjust`, `g:s:p`.
    pub world: Option<String>,
    /// The good of `adjust`.
    pub good: Option<String>,
    /// Plus or minus, for `adjust` and `ore`.
    pub amount: Option<i64>,
    /// Why; the text of a message.
    pub reason: Option<String>,
    /// Whether the realm is told.
    #[serde(default)]
    pub notify: bool,
}

/// The logged-in game master (or admin without a seat) and its round.
///
/// # Errors
///
/// 403 for anyone else and for an account without a round.
pub async fn master_of(auth: &Auth<User>) -> laravel::Result<(User, i64)> {
    let user = auth
        .user()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    if !user.is_master() || user.seat.is_some() {
        return Err(laravel::abort(StatusCode::FORBIDDEN));
    }
    let round = user.round_id.ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    Ok((user, round))
}

/// `/gm` opens the table of the realms.
pub async fn index() -> Redirect {
    Redirect::to("/gm/reiche")
}

/// The table of the realms.
///
/// # Errors
///
/// 403 for anyone but a game master or an admin without a seat; fails when
/// the store does.
pub async fn realms(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round_id) = master_of(&auth).await?;
    let round = game::load(round_id).await?.pinned();
    audit::record(round_id, &user, "gm.read", "Reiche", "").await?;
    let admin = user.is_admin();
    Ok(inertia::render(
        "Gm/Reiche",
        props! { realms => master::realms(&round), admin => admin },
    ))
}

/// One realm with its stores, its actions and the interventions.
///
/// # Errors
///
/// 403 for anyone but a game master or an admin without a seat, 404 for an
/// empty seat; fails when the store does.
pub async fn realm(auth: Auth<User>, Params(seat): Params<u32>) -> laravel::Result<Page> {
    let (user, round_id) = master_of(&auth).await?;
    let round = game::load(round_id).await?.pinned();
    let realm = master::realm(&round, PlayerId(seat))
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    audit::record(round_id, &user, "gm.read", &round.name_of(PlayerId(seat)), "").await?;
    let admin = user.is_admin();
    Ok(inertia::render("Gm/Reich", props! { realm => realm, admin => admin }))
}

/// Looks at a realm as its player sees it.
///
/// # Errors
///
/// 403 for anyone but a game master or an admin without a seat; fails when
/// the store does.
pub async fn view(auth: Auth<User>, Valid(form): Valid<Viewing>) -> laravel::Result<Redirect> {
    let (user, round_id) = master_of(&auth).await?;
    let round = game::load(round_id).await?;
    let seat = PlayerId(form.seat);
    let chosen = round.world.players.contains_key(&seat).then_some(i64::from(form.seat));
    let account = user.id;
    db::query!("UPDATE users SET viewing_seat = {chosen} WHERE id = {account}")
        .update()
        .await?;
    let Some(_) = chosen else {
        audit::record(round_id, &user, "gm.view", "kein Reich", "").await?;
        return Ok(Redirect::to("/gm/reiche"));
    };
    audit::record(round_id, &user, "gm.view", &round.name_of(seat), "").await?;
    Ok(Redirect::to("/"))
}

fn order_of(form: &Intervention) -> Result<Order, String> {
    let player = PlayerId(form.seat);
    let note = Note {
        reason: form.reason.clone().unwrap_or_default(),
        notify: form.notify,
    };
    let amount = form.amount.unwrap_or_default();
    match form.order.as_str() {
        "adjust" => {
            let world: Place = form
                .world
                .as_deref()
                .unwrap_or_default()
                .parse()
                .map_err(|_| "Welche Welt?".to_owned())?;
            let good: Good = serde_json::from_value(serde_json::Value::from(form.good.clone().unwrap_or_default()))
                .map_err(|_| "Welches Gut?".to_owned())?;
            Ok(Order::Adjust {
                player,
                world,
                good,
                delta: amount,
                note,
            })
        }
        "ore" => Ok(Order::AdjustOre {
            player,
            delta: amount,
            note,
        }),
        "message" => Ok(Order::Message { player, note }),
        _ => Err("Diesen Eingriff gibt es nicht".to_owned()),
    }
}

/// Carries out an intervention as a command of the rules and logs it.
///
/// # Errors
///
/// 403 for anyone but a game master or an admin without a seat; fails when
/// the store does.
pub async fn store(auth: Auth<User>, Valid(form): Valid<Intervention>) -> laravel::Result<Redirect> {
    let (user, round_id) = master_of(&auth).await?;
    let back = format!("/gm/reiche/{}", form.seat);
    let order = match order_of(&form) {
        Ok(order) => order,
        Err(reason) => {
            inertia::flash("refusal", reason)?;
            return Ok(Redirect::to(&back));
        }
    };
    match game::play(round_id, Command::Gm(order)).await? {
        Ok(events) => {
            let round = game::load(round_id).await?;
            for event in &events {
                if let EventKind::Gm(happened) = &event.kind {
                    audit::record(
                        round_id,
                        &user,
                        master::verb(happened),
                        &round.name_of(happened.player()),
                        &master::describe(&round, happened),
                    )
                    .await?;
                }
            }
        }
        Err(refusal) => inertia::flash("refusal", refusal.to_string())?,
    }
    Ok(Redirect::to(&back))
}
