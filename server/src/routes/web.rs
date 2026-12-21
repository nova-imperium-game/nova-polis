//! The web routes: the game, the login and the account, and the admin panel.

use laravel::prelude::*;

use crate::http::handlers::admin::{
    accounts, clock, invitations, log, mehrfachkonten, numbers, overview, players, rounds, stages,
};
use crate::http::handlers::{archive, buildings, factor, game, konto, login, logins, master, password, seats, signup, windows};

/// Registers the web routes.
pub fn routes(route: &mut Router) {
    route.get("/", game::show);
    route.get("/anmelden", login::show);
    route.post("/anmelden", login::store);
    route.get("/anmelden/code", login::show_code);
    route.post("/anmelden/code", login::store_code);
    route.get("/anmelden/{token}", logins::show);
    route.post("/abmelden", login::logout);
    route.get("/registrieren", signup::show);
    route.post("/registrieren", signup::store);
    route.get("/konto/bestaetigen/{token}", signup::verify);
    route.get("/passwort-vergessen", password::show_forgotten);
    route.post("/passwort-vergessen", password::store_forgotten);
    route.get("/konto/passwort/{token}", password::show);
    route.post("/konto/passwort/{token}", password::store);
    route.get("/konto/zweiter-faktor", factor::show);
    route.post("/konto/zweiter-faktor", factor::store);
    route.post("/konto/zweiter-faktor/entfernen", factor::destroy);
    route.get("/konto/zweiter-faktor/neu/{token}", factor::show_link);
    route.post("/konto/zweiter-faktor/neu/{token}", factor::store_link);
    route.get("/konto/codes", factor::codes);
    route.post("/beitritt", seats::store);
    route.post("/bauten", buildings::store);
    route.get("/archiv", archive::index);
    route.get("/archiv/{round}", archive::rewind);
    route.get("/fenster/{key}", windows::show);
    route.post("/handeln", windows::perform);
    route.post("/konto/alles-zeigen", konto::show_all);
    route.post("/lage/markieren", windows::mark);
    route.get("/gm", master::index);
    route.get("/gm/reiche", master::realms);
    route.get("/gm/reiche/{seat}", master::realm);
    route.post("/gm/eingriff", master::store);
    route.post("/gm/ansehen", master::view);

    route.get("/admin", overview::show);
    route.get("/admin/konten", accounts::index);
    route.get("/admin/mehrfachkonten", mehrfachkonten::index);
    route.put("/admin/mehrfachkonten/erkennung", mehrfachkonten::switch);
    route.post("/admin/mehrfachkonten/{id}/erledigt", mehrfachkonten::done);
    route.get("/admin/zahlen", numbers::index);
    route.put("/admin/zahlen/{code}", numbers::update);
    route.get("/admin/protokoll", log::index);
    route.get("/admin/protokoll/export", log::export);
    route.get("/admin/spieler/{seat}", players::show);
    route.get("/admin/einladungen", invitations::index);
    route.post("/admin/einladungen", invitations::store);
    route.post("/admin/einladungen/registrierung", invitations::signup);
    route.post("/admin/einladungen/{id}/neu-senden", invitations::resend);
    route.post(
        "/admin/einladungen/{id}/zweiter-faktor-zuruecksetzen",
        invitations::reset_factor,
    );
    route.get("/admin/stufen", stages::show);
    route.post("/admin/stufen", stages::jump);
    route.get("/admin/uhr", clock::show);
    route.post("/admin/uhr/anhalten", clock::pause);
    route.post("/admin/uhr/fortsetzen", clock::resume);
    route.post("/admin/uhr/vorspulen", clock::advance);
    route.get("/admin/runden", rounds::index);
    route.post("/admin/runden/abschliessen", rounds::close);
    route.post("/admin/runden/neu", rounds::next);

    route.fallback(async || laravel::abort(StatusCode::NOT_FOUND));
}
