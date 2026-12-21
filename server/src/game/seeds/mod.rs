//! The situations of the study's scenarios for the e2e tests (`POST
//! /api/test/seed` with `szenario-<id>`). Every system keeps its seeds in its
//! own file here, with `SCENARIOS` and `seed`; build.rs lists it in
//! [`scenario`] (#173, okf/architecture/shell.md).

use laravel::db;
use polis_core::{Command, Event, PlayerId, Refusal, World};

use crate::game;

pub mod belts;
pub mod einstieg;
pub mod fleets;
pub mod gates;
pub mod ground;
pub mod guilds;
pub mod hanse;
pub mod houses;
pub mod intel;
pub mod missions;
pub mod politics;
pub mod pricing;
pub mod research;
pub mod shell;
pub mod trade;
pub mod universe;

/// A seeded round: the player of the scenario sits on seat 1 as „Lea“.
#[derive(Clone, Copy, Debug)]
pub struct Seed {
    /// The round.
    pub round: i64,
    /// The seat of the player of the scenario.
    pub player: PlayerId,
}

impl Seed {
    /// Plays a command as in the game.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    pub async fn play(&self, command: Command) -> laravel::Result<Result<Vec<Event>, Refusal>> {
        game::play(self.round, command).await
    }

    /// Sets the world directly: for a situation that no command reaches
    /// quickly (a fleet in flight, an uprising). Writes no event.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    pub async fn edit(&self, change: impl FnOnce(&mut World) + Send) -> laravel::Result<()> {
        let id = self.round;
        // Boxed: the round lives across the awaits; callers keep a pointer.
        Box::pin(db::transaction(async |transaction| {
            let mut round = game::lock(transaction, id).await?;
            let moment = round.game_time();
            round.world.advance(&round.settings, moment);
            change(&mut round.world);
            round.world.houses.quiet.forget();
            game::replace_world(transaction, &mut round).await
        }))
        .await
    }

    /// Like [`Seed::edit`], with the numbers and the game time of the round.
    ///
    /// # Errors
    ///
    /// Fails when the store does.
    pub async fn edit_with(
        &self,
        change: impl FnOnce(&mut World, &polis_core::Settings, polis_core::GameMs) + Send,
    ) -> laravel::Result<()> {
        let id = self.round;
        // Boxed: the round lives across the awaits; callers keep a pointer.
        Box::pin(db::transaction(async |transaction| {
            let mut round = game::lock(transaction, id).await?;
            let moment = round.game_time();
            round.world.advance(&round.settings, moment);
            change(&mut round.world, &round.settings, moment);
            round.world.houses.quiet.forget();
            game::replace_world(transaction, &mut round).await
        }))
        .await
    }
}

// `ALL_SCENARIOS` and `scenario`: every system of this folder with
// `pub const SCENARIOS` and `seed` (build.rs, #173).
include!(concat!(env!("OUT_DIR"), "/seed_scenarios.rs"));

#[cfg(test)]
mod tests {
    use super::ALL_SCENARIOS;

    #[test]
    fn every_scenario_belongs_to_one_system() {
        let mut ids: Vec<&str> = ALL_SCENARIOS.iter().flat_map(|ids| ids.iter().copied()).collect();
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count, "a scenario id is seeded by two systems");
    }
}
