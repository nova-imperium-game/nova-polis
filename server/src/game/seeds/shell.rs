//! Scenarios of the shell itself: the plain round of the player is enough.

use super::Seed;

/// The scenarios of the shell.
pub const SCENARIOS: &[&str] = &["menue-finden", "ton-leiser"];

/// Nothing to add to the plain round.
///
/// # Errors
///
/// Never; the signature is the one of every system's seeds.
#[expect(clippy::unused_async, reason = "the signature of every system's seeds")]
pub async fn seed(_scenario: &str, _seed: &Seed) -> laravel::Result<()> {
    Ok(())
}
