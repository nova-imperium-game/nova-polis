//! The tab „Zahlen“: every number of the registry with its range; a live
//! number changes during the round from moment on, the others wait for the
//! next round.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use polis_core::Param;
use serde_json::json;

use super::{admin, read};
use crate::game::numbers::{self, Outcome};
use crate::game::{self, game_time_label};

/// The form of one record.
#[laravel::input]
#[validate(authenticated)]
pub struct NewValue {
    #[validate(required)]
    pub value: String,
}

/// Lists the numbers.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn index(auth: Auth<crate::models::User>) -> laravel::Result<Page> {
    let (user, round_id) = admin(&auth).await?;
    read(&user, round_id, "Zahlen").await?;
    let round = game::load(round_id).await?;
    let moment = round.game_time();
    let rows: Vec<serde_json::Value> = Param::ALL
        .iter()
        .map(|param| {
            let spec = param.spec();
            let last = round
                .settings
                .changes()
                .iter()
                .rev()
                .find(|change| change.param == *param);
            json!({
                "code": spec.code,
                "label": spec.label,
                "system": spec.system,
                "unit": spec.unit,
                "lowest": spec.lowest,
                "highest": spec.highest,
                "value": round.settings.value(*param, moment),
                "editable": spec.live || !round.is_running(),
                "from": last.map(|change| game_time_label(change.from)),
            })
        })
        .collect();
    Ok(inertia::render("Admin/Zahlen", props! { rows => rows }))
}

/// Changes one number.
///
/// # Errors
///
/// 403 for anyone but an admin, 404 for an unknown number; fails when the store does.
pub async fn update(
    auth: Auth<crate::models::User>,
    Params(code): Params<String>,
    Valid(form): Valid<NewValue>,
) -> laravel::Result<Redirect> {
    let (user, round) = admin(&auth).await?;
    let param = Param::from_code(&code).ok_or_else(|| laravel::abort(StatusCode::NOT_FOUND))?;
    let outcome = match form.value.trim().parse::<i64>() {
        Ok(value) => numbers::change(&user, round, param, value).await?,
        Err(_) => Outcome::Refused(format!("{code}: „{}“ ist keine ganze Zahl", form.value)),
    };
    if let Outcome::Refused(message) = outcome {
        inertia::flash("refused", json!({ "code": code, "message": message }))?;
    }
    Ok(Redirect::to("/admin/zahlen"))
}
