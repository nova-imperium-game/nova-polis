//! The situations of the study's scenarios for the e2e tests (`POST
//! /api/test/seed` with `szenario-<id>`). Every system keeps its seeds in its
//! own file here, with `SCENARIOS` and `seed`, and adds one line to
//! [`scenario`] (okf/architecture/shell.md).

use laravel::db;
use polis_core::{Command, Event, PlayerId, Refusal, World};

use crate::game;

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

/// Seeds the scenario `id`; `None` when no system has it yet. A system adds
/// one arm; every arm is boxed, as the world makes each seed future large.
pub async fn scenario(id: &str, seed: &Seed) -> Option<laravel::Result<()>> {
    match id {
        id if shell::SCENARIOS.contains(&id) => Some(Box::pin(shell::seed(id, seed)).await),
        id if einstieg::SCENARIOS.contains(&id) => Some(Box::pin(einstieg::seed(id, seed)).await),
        id if universe::SCENARIOS.contains(&id) => Some(Box::pin(universe::seed(id, seed)).await),
        id if ground::SCENARIOS.contains(&id) => Some(Box::pin(ground::seed(id, seed)).await),
        id if politics::SCENARIOS.contains(&id) => Some(Box::pin(politics::seed(id, seed)).await),
        id if trade::SCENARIOS.contains(&id) => Some(Box::pin(trade::seed(id, seed)).await),
        id if hanse::SCENARIOS.contains(&id) => Some(Box::pin(hanse::seed(id, seed)).await),
        id if missions::SCENARIOS.contains(&id) => Some(Box::pin(missions::seed(id, seed)).await),
        id if guilds::SCENARIOS.contains(&id) => Some(Box::pin(guilds::seed(id, seed)).await),
        id if intel::SCENARIOS.contains(&id) => Some(Box::pin(intel::seed(id, seed)).await),
        id if research::SCENARIOS.contains(&id) => Some(Box::pin(research::seed(id, seed)).await),
        id if gates::SCENARIOS.contains(&id) => Some(Box::pin(gates::seed(id, seed)).await),
        id if houses::SCENARIOS.contains(&id) => Some(Box::pin(houses::seed(id, seed)).await),
        id if fleets::SCENARIOS.contains(&id) => Some(Box::pin(fleets::seed(id, seed)).await),
        _ => None,
    }
}
