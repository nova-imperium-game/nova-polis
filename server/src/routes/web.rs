//! The web routes: the game, the login links and the admin panel.

use laravel::prelude::*;

use crate::http::handlers::admin::{self, clock, invitations, log, numbers, players};
use crate::http::handlers::{buildings, game, logins, seats, windows};

/// Registers the web routes.
pub fn routes(route: &mut Router) {
    route.get("/", game::show);
    route.get("/anmelden/{token}", logins::show);
    route.post("/beitritt", seats::store);
    route.post("/bauten", buildings::store);
    route.get("/fenster/{key}", windows::show);
    route.post("/handeln", windows::perform);
    route.post("/lage/markieren", windows::mark);

    route.get("/admin", admin::index);
    route.get("/admin/zahlen", numbers::index);
    route.put("/admin/zahlen/{code}", numbers::update);
    route.get("/admin/protokoll", log::index);
    route.get("/admin/spieler/{seat}", players::show);
    route.get("/admin/einladungen", invitations::index);
    route.post("/admin/einladungen", invitations::store);
    route.get("/admin/uhr", clock::show);
    route.post("/admin/uhr/anhalten", clock::pause);
    route.post("/admin/uhr/fortsetzen", clock::resume);
    route.post("/admin/uhr/vorspulen", clock::advance);

    route.fallback(async || laravel::abort(StatusCode::NOT_FOUND));
}
