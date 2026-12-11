//! The game page.

use laravel::inertia::{self, Page, props};
use polis_core::System;

/// Renders the game. The systems are listed with whether they are built, so
/// the page says honestly what exists.
pub async fn show() -> Page {
    let systems: Vec<serde_json::Value> = System::ALL
        .iter()
        .map(|system| serde_json::json!({ "key": system, "built": system.built() }))
        .collect();
    inertia::render("Spiel", props! { systems => systems })
}
