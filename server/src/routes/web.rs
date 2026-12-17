//! The web routes: the game, the login links and the admin panel.

use laravel::prelude::*;

use crate::http::handlers::admin::{
    accounts, clock, invitations, log, numbers, overview, players, rounds, tickets as ticket_categories,
};
use crate::http::handlers::{archive, buildings, game, gm_tickets, logins, master, seats, tickets, windows};

/// Registers the web routes.
pub fn routes(route: &mut Router) {
    route.get("/", game::show);
    route.get("/anmelden/{token}", logins::show);
    route.post("/beitritt", seats::store);
    route.post("/bauten", buildings::store);
    route.get("/archiv", archive::index);
    route.get("/archiv/{round}", archive::rewind);
    route.get("/fenster/{key}", windows::show);
    route.post("/handeln", windows::perform);
    route.post("/lage/markieren", windows::mark);
    route.get("/tickets", tickets::index);
    route.post("/tickets", tickets::store);
    route.get("/tickets/{ticket}", tickets::show);
    route.post("/tickets/{ticket}/antworten", tickets::reply);
    route.get("/gm", master::index);
    route.get("/gm/reiche", master::realms);
    route.get("/gm/reiche/{seat}", master::realm);
    route.post("/gm/eingriff", master::store);
    route.post("/gm/ansehen", master::view);
    route.get("/gm/tickets", gm_tickets::index);
    route.get("/gm/tickets/{ticket}", gm_tickets::show);
    route.post("/gm/tickets/{ticket}/antworten", gm_tickets::answer);
    route.post("/gm/tickets/{ticket}/schliessen", gm_tickets::close);

    route.get("/admin", overview::show);
    route.get("/admin/konten", accounts::index);
    route.get("/admin/zahlen", numbers::index);
    route.put("/admin/zahlen/{code}", numbers::update);
    route.get("/admin/protokoll", log::index);
    route.get("/admin/protokoll/export", log::export);
    route.get("/admin/spieler/{seat}", players::show);
    route.get("/admin/einladungen", invitations::index);
    route.post("/admin/einladungen", invitations::store);
    route.get("/admin/uhr", clock::show);
    route.post("/admin/uhr/anhalten", clock::pause);
    route.post("/admin/uhr/fortsetzen", clock::resume);
    route.post("/admin/uhr/vorspulen", clock::advance);
    route.get("/admin/runden", rounds::index);
    route.post("/admin/runden/abschliessen", rounds::close);
    route.post("/admin/runden/neu", rounds::next);
    route.get("/admin/tickets", ticket_categories::index);
    route.post("/admin/tickets", ticket_categories::store);
    route.post("/admin/tickets/{category}/name", ticket_categories::rename);
    route.post("/admin/tickets/{category}/schalter", ticket_categories::switch);

    route.fallback(async || laravel::abort(StatusCode::NOT_FOUND));
}
