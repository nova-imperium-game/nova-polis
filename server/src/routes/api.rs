//! The API routes.

use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::test_seeds;

/// Registers the API routes.
pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(json!({ "laravel": laravel::VERSION, "game": env!("CARGO_PKG_VERSION") }))
    });
    route.post("/test/seed", test_seeds::store);
}
