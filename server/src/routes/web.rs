//! The web routes. The admin panel comes with the accounts: until then
//! `/admin` answers 404, so nothing unguarded is reachable.

use laravel::prelude::*;

use crate::http::handlers::game;

/// Registers the web routes.
pub fn routes(route: &mut Router) {
    route.get("/", game::show);

    route.fallback(async || laravel::abort(404));
}
