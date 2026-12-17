//! Scenarios of the first hours: a new realm at the landing. The floor of the
//! stages stays at the start (`stage.floor` 0), so the menu is slim; every
//! other scenario plays with every stage open (`http/handlers/test_seeds.rs`).

use polis_core::universe::{Facility, Good};
use polis_core::{Param, PlayerId, World};

use super::Seed;

/// The scenarios of the first hours.
pub const SCENARIOS: &[&str] = &["einstieg-start", "einstieg-astronomie"];

/// The stock of the second scenario: far more than Astronomie 1 costs.
const PLENTY: i64 = i64::MAX / i64::MAX.ilog2() as i64;

/// Seeds `scenario`: the first start needs nothing beyond the plain round;
/// the second has the drill built and the means for Astronomie 1, so the next
/// step is that research.
///
/// # Errors
///
/// Fails when the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    if scenario != "einstieg-astronomie" {
        return Ok(());
    }
    let player = seed.player;
    seed.edit_with(move |world, settings, moment| {
        let drilled = settings.value(Param::WorldsStartExtractorLevel, moment) + 1;
        enrich(world, player, drilled);
    })
    .await
}

fn enrich(world: &mut World, player: PlayerId, drill: i64) {
    let Some(capital) = world.players.get(&player).and_then(|seat| seat.capital) else {
        return;
    };
    if let Some(planet) = world.universe.planets.get_mut(&capital) {
        planet.facilities.insert(Facility::AdamantDrill, drill);
        for good in [Good::Adamant, Good::Psikristall] {
            planet.stock.insert(good, PLENTY);
        }
    }
}
