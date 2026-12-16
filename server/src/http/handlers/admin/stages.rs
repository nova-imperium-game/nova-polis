//! The tab „Stufen“: the owner jumps between the stages of the round to try
//! out the game from the very beginning to the end game
//! (okf/features/v3-first-hours.md). The jump is the number `stage.floor`, so
//! it is logged like every number.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use polis_core::{Param, stages};
use serde_json::json;

use super::{admin, read};
use crate::game::numbers::{self, Outcome};
use crate::game::{self, game_time_label};
use crate::models::User;

/// The form of „Springen“.
#[laravel::input]
#[validate(authenticated)]
pub struct Jump {
    #[validate(required)]
    pub stufe: String,
}

/// Shows the stages and the floor of the round.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    let (user, round_id) = admin(&auth).await?;
    read(&user, round_id, "Stufen").await?;
    let round = game::load(round_id).await?;
    let moment = round.game_time();
    let list: Vec<serde_json::Value> = (0..=stages::LAST)
        .map(|stage| {
            json!({
                "index": stage,
                "name": stages::name(stage),
                "reason": stages::reason(stage, &round.settings, moment),
            })
        })
        .collect();
    Ok(inertia::render(
        "Admin/Stufen",
        props! {
            floor => round.settings.value(Param::StageFloor, moment),
            stages => list,
            time => game_time_label(moment),
        },
    ))
}

/// Sets the floor: nobody of the round stands below this stage.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn jump(auth: Auth<User>, Valid(form): Valid<Jump>) -> laravel::Result<Redirect> {
    let (user, round) = admin(&auth).await?;
    let outcome = match form.stufe.trim().parse::<i64>() {
        Ok(value) => numbers::change(&user, round, Param::StageFloor, value).await?,
        Err(_) => Outcome::Refused(format!("„{}“ ist keine Stufe", form.stufe)),
    };
    if let Outcome::Refused(message) = outcome {
        inertia::flash(
            "refused",
            json!({ "code": Param::StageFloor.spec().code, "message": message }),
        )?;
    }
    Ok(Redirect::to("/admin/stufen"))
}
