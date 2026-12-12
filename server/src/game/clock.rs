//! The game clock of a round: pause and resume everywhere, fast-forward on
//! demo and test instances only, never back (okf/features/game-clock.md of
//! nova-imperium). Every step is logged as an admin action.

use laravel::db;
use polis_core::Param;
use polis_core::clock::GameClock;

use super::{announce, audit, game_time_label, lock, save};
use crate::config::polis::polis;
use crate::models::User;

/// What the admin asks of the clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Stop the game time.
    Pause,
    /// Let it run on.
    Resume,
    /// Move it forward by ms.
    Advance(i64),
}

impl Step {
    fn action(self) -> &'static str {
        match self {
            Step::Pause => "clock.pause",
            Step::Resume => "clock.resume",
            Step::Advance(_) => "clock.advance",
        }
    }
}

/// Moves the clock of the admin's round. `Ok(Err(reason))` is a refusal.
///
/// # Errors
///
/// Fails when the store does.
pub async fn step(admin: &User, round_id: i64, step: Step) -> laravel::Result<Result<String, String>> {
    let allowed = polis().may_fast_forward();
    let outcome = db::transaction(async |transaction| {
        let mut round = lock(transaction, round_id).await?;
        let wall = round.wall();
        let before = round.clock.game_time(wall);
        let moved: Result<GameClock, _> = match step {
            Step::Pause => round.clock.pause(wall),
            Step::Resume => round.clock.resume(wall),
            Step::Advance(by) => {
                round
                    .clock
                    .advance(by, round.settings.value(Param::ClockAdvanceMaxMs, before), allowed)
            }
        };
        let clock = match moved {
            Ok(clock) => clock,
            Err(refusal) => return Ok(Err(refusal.to_string())),
        };
        round.clock = clock;
        save(transaction, &round).await?;
        Ok(Ok(format!(
            "{} → {}",
            game_time_label(before),
            game_time_label(round.clock.game_time(wall))
        )))
    })
    .await?;
    if let Ok(detail) = &outcome {
        audit::record(round_id, admin, step.action(), "Spieluhr", detail).await?;
        announce(round_id, None).await?;
    }
    Ok(outcome)
}
