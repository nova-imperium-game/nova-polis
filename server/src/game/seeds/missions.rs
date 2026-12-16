//! The scenario of the missions: Lea's realm of the study, and the first
//! mission of the catalog open now.

use polis_core::missions::{MISSIONS, Open};

use super::Seed;
use super::universe::{furnish, worlds};

/// The scenarios of the missions.
pub const SCENARIOS: &[&str] = &["mission"];

/// The worlds of the realm the scenario plays in (test data).
const WORLDS: &str = "mine-ausbauen";

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(_scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let specs = worlds(WORLDS)?;
    let player = seed.player;
    let start = crate::game::load(seed.round).await?.game_time();
    seed.edit(move |world| {
        furnish(world, player, &specs);
        if let Some(first) = MISSIONS.first() {
            std::sync::Arc::make_mut(world.journals.entry(player).or_default())
                .open
                .insert(
                    first.code.to_owned(),
                    Open {
                        step: first.start.to_owned(),
                        since: start,
                        history: Vec::new(),
                        waiting: None,
                        shared: false,
                    },
                );
        }
    })
    .await
}
