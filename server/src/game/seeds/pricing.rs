//! Seeds of the price scaling (#167, okf/features/pricing.md). The
//! measurements are test data in `server/seeds/pricing.json`.

use polis_core::pricing::Pricing;

use super::Seed;

/// The scenarios of the price scaling.
pub const SCENARIOS: &[&str] = &["preise-skaliert"];

const DATA: &str = include_str!("../../../seeds/pricing.json");

/// `preise-skaliert`: the money of the median realm stands at three times
/// the first measurement; Lea (seat 1) mines one and a half times the mean of
/// the realms (a second realm, already gone, mined half of it). The
/// measurement is set to now, so the next is a full period away and the test
/// sees these factors.
///
/// # Errors
///
/// Fails when the store does or the data do not read.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let mut scenarios: std::collections::BTreeMap<String, Pricing> = serde_json::from_str(DATA)?;
    let measured = scenarios.remove(scenario).unwrap_or_default();
    seed.edit_with(move |world, _, moment| {
        world.pricing = Pricing {
            measured: Some(moment),
            ..measured
        };
    })
    .await
}
