//! Changing a number of the registry during a round: it applies from the
//! current game time on, never backwards, and the log keeps before and after
//! (okf/architecture/config.md).

use laravel::db;
use polis_core::Param;

use super::{Round, announce, audit, game_time_label, lock, save};
use crate::models::User;

/// What became of a change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The new value applies from the given game time.
    Applied {
        /// The value before.
        before: i64,
        /// The game time it applies from, as text.
        from: String,
    },
    /// The rules of the registry refused it; the German reason.
    Refused(String),
}

/// Sets `param` to `value` from now on in the admin's round.
///
/// # Errors
///
/// Fails when the store does.
pub async fn change(admin: &User, round_id: i64, param: Param, value: i64) -> laravel::Result<Outcome> {
    change_named(admin, round_id, param, value, |number| number.to_string()).await
}

/// Like [`change`], with the values written as `name` writes them in the
/// log: the pace of the director as „stetig → hart“.
///
/// # Errors
///
/// Fails when the store does.
pub async fn change_named(
    admin: &User,
    round_id: i64,
    param: Param,
    value: i64,
    name: impl Fn(i64) -> String + Send,
) -> laravel::Result<Outcome> {
    let outcome = db::transaction(async |transaction| {
        let mut round: Round = lock(transaction, round_id).await?;
        let moment = round.game_time();
        let running = round.in_play();
        match round.settings.change(param, value, moment, running) {
            Ok(change) => {
                save(transaction, &round).await?;
                Ok(Outcome::Applied {
                    before: change.before,
                    from: game_time_label(change.from),
                })
            }
            Err(refusal) => Ok(Outcome::Refused(refusal.to_string())),
        }
    })
    .await?;
    if let Outcome::Applied { before, from } = &outcome {
        let detail = format!("{} → {} ab Spielzeit {from}", name(*before), name(value));
        audit::record(round_id, admin, "settings.change", param.spec().code, &detail).await?;
        announce(round_id, None).await?;
    }
    Ok(outcome)
}
