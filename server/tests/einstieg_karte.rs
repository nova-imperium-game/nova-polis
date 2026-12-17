//! Einstieg und Tutorial, part 2 over HTTP: the star map of the first hours
//! and the easy first world (okf/features/v3-first-hours.md,
//! E/v3-first-hours/7 and /8).
//!
//! Contract written red before the system (okf/architecture/testing.md):
//!
//! * the prop `chart` of the game page `/` follows the stage of the player
//!   (derived, raised to the floor `stage.floor`):
//!   * below Koordinaten (stage 0) it holds only the own system, its galaxy
//!     as the frame and what lies in the system; no other system, galaxy or
//!     world is sent, so nobody reads them from the props of the page;
//!   * below the first flight (stages 0 and 1) the other worlds of the own
//!     system are greyed: `known` false, `owned` false, named „Unbekannte
//!     Welt“, the outermost `chart.question_worlds` (1) named „?“; their real
//!     name is nowhere in the prop;
//!   * from Koordinaten on the other systems lie in the fog as before; from
//!     the first flight on the own system is shown as before;
//! * the first world of a realm takes a workshop of every good on its
//!   `worlds.capital_slots` slots, whatever its kind; a second own world keeps
//!   the slots and the kind it was drawn with, and its kind is a hurdle.
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use std::sync::{Arc, Mutex};

use app::game::seeds::Seed;
use app::models::User;
use laravel::testing::prelude::*;
use polis_core::universe::PlanetKind;
use polis_core::{Command, GameMs, Good, Param, Place, Planet, PlayerId, Refusal, Settings, World};

/// The name of a world of the own system that is not known yet.
const UNKNOWN_WORLD: &str = "Unbekannte Welt";
/// The name of the outermost such world.
const QUESTION_WORLD: &str = "?";
/// Enough Adamant for any number of workshops.
const PLENTY: i64 = 1_000_000_000;

fn test_instance() -> Application {
    app::testing::configure()
        .with_envs([("POLIS_INSTANCE", "test"), ("POLIS_TEST_SEED", "true")])
        .create()
}

async fn seed(app: &Application, situation: &str) -> serde_json::Value {
    let response = app.post("/api/test/seed").json(json!({ "situation": situation })).await;
    assert_eq!(
        response.status().as_u16(),
        200,
        "the scenario „{situation}“ is seeded (POST /api/test/seed)"
    );
    response.json()
}

async fn account(seeded: &serde_json::Value, seat: &str) -> User {
    let link = seeded["logins"][seat].as_str().expect("a login link");
    let token = link.trim_start_matches("/anmelden/").to_owned();
    User::query()
        .filter(User::login_token.eq(token))
        .first()
        .await
        .expect("the store")
        .expect("the account")
}

fn seat_of(seeded: &serde_json::Value) -> Seed {
    Seed {
        round: seeded["round"].as_i64().expect("a round"),
        player: PlayerId(1),
    }
}

/// Reads the world of the round (a change that changes nothing).
async fn look<T: Send + 'static>(seed: &Seed, read: impl FnOnce(&World) -> T + Send) -> T {
    let found: Arc<Mutex<Option<T>>> = Arc::new(Mutex::new(None));
    let slot = Arc::clone(&found);
    seed.edit(move |world| {
        *slot.lock().expect("the lock") = Some(read(world));
    })
    .await
    .expect("the store");
    let value = found.lock().expect("the lock").take();
    value.expect("the world was read")
}

/// Gives the own system of the player two more worlds beyond its outermost
/// orbit; returns the capital and the outermost world.
async fn crowd_the_own_system(seed: &Seed) -> (Place, Place) {
    let player = seed.player;
    let found: Arc<Mutex<Option<(Place, Place)>>> = Arc::new(Mutex::new(None));
    let slot = Arc::clone(&found);
    seed.edit(move |world| {
        let capital = world.players[&player].capital.expect("a capital");
        let outermost = world
            .universe
            .planets
            .keys()
            .filter(|place| place.system_ref() == capital.system_ref())
            .map(|place| place.position)
            .max()
            .expect("the capital is in its system");
        let mut last = capital;
        for step in 1..=2 {
            last = Place {
                position: outermost + step,
                ..capital
            };
            world
                .universe
                .planets
                .insert(last, Planet::unclaimed(format!("Welt {last}"), PlanetKind::Gas, 0, 2));
        }
        *slot.lock().expect("the lock") = Some((capital, last));
    })
    .await
    .expect("the store");
    let value = found.lock().expect("the lock").take();
    value.expect("the system was crowded")
}

/// The prop `chart` of the game page of `player`.
async fn chart(app: &Application, player: &User) -> serde_json::Value {
    let mut found = serde_json::Value::Null;
    app.get("/")
        .acting_as(player)
        .await
        .assert_inertia()
        .component("Spiel")
        .satisfies("chart", |shown: serde_json::Value| {
            found = shown;
            true
        });
    assert!(found.is_object(), "the game page carries the prop „chart“");
    found
}

fn objects(chart: &serde_json::Value) -> Vec<serde_json::Value> {
    chart["objects"].as_array().cloned().unwrap_or_default()
}

fn of_kind(chart: &serde_json::Value, kind: &str) -> Vec<serde_json::Value> {
    objects(chart)
        .into_iter()
        .filter(|object| object["kind"] == kind)
        .collect()
}

/// The worlds of the system of `capital` other than the capital.
fn others(chart: &serde_json::Value, capital: Place) -> Vec<serde_json::Value> {
    let system = capital.system_ref().to_string();
    of_kind(chart, "planet")
        .into_iter()
        .filter(|world| world["parent"] == system.as_str() && world["path"] != capital.to_string().as_str())
        .collect()
}

async fn jump(app: &Application, admin: &User, stage: usize) {
    app.post("/admin/stufen")
        .acting_as(admin)
        .form([("stufe", stage.to_string())])
        .await
        .assert_redirect_to("/admin/stufen");
}

/// Checks that the other worlds of the own system are greyed, without their
/// real names, the outermost with the question mark.
fn assert_grey(chart: &serde_json::Value, capital: Place, outermost: Place, names: &[String]) {
    let others = others(chart, capital);
    assert!(
        others.len() >= 2,
        "the other worlds of the own system are drawn: {others:?}"
    );
    for world in &others {
        assert_eq!(world["known"], false, "greyed: {world}");
        assert_eq!(world["owned"], false, "no owner shown: {world}");
        assert!(
            world["name"] == UNKNOWN_WORLD || world["name"] == QUESTION_WORLD,
            "no real information: {world}"
        );
    }
    let questions: Vec<&serde_json::Value> = others.iter().filter(|world| world["name"] == QUESTION_WORLD).collect();
    assert_eq!(questions.len(), 1, "one question mark (chart.question_worlds)");
    assert_eq!(
        questions[0]["path"],
        outermost.to_string(),
        "on the outermost world, like Pluto"
    );
    let text = chart.to_string();
    for name in names {
        assert!(!text.contains(name.as_str()), "the real name {name} is not on the page");
    }
}

/// The real names of the other worlds of the own system.
async fn real_names(seed: &Seed, capital: Place) -> Vec<String> {
    look(seed, move |world| {
        world
            .universe
            .planets
            .iter()
            .filter(|(place, _)| place.system_ref() == capital.system_ref() && **place != capital)
            .map(|(_, planet)| planet.name.clone())
            .collect()
    })
    .await
}

#[laravel::test(app = test_instance)]
async fn the_landing_sends_only_the_own_system(app: Application) {
    let seeded = seed(&app, "szenario-einstieg-start").await;
    let player = account(&seeded, "spieler").await;
    let seat = seat_of(&seeded);
    let (capital, outermost) = crowd_the_own_system(&seat).await;
    let names = real_names(&seat, capital).await;
    let shown = chart(&app, &player).await;
    let system = capital.system_ref().to_string();
    let galaxy = capital.galaxy.to_string();
    for object in objects(&shown) {
        let inside = object["path"] == galaxy.as_str()
            || object["path"] == system.as_str()
            || object["parent"] == system.as_str();
        assert!(inside, "only the own system is sent at the landing: {object}");
    }
    let systems = of_kind(&shown, "sys");
    assert_eq!(systems.len(), 1, "no other system");
    assert_eq!(systems[0]["known"], true);
    assert_eq!(of_kind(&shown, "gal").len(), 1, "the own galaxy as the frame");
    assert_eq!(shown["home"], capital.to_string());
    let own: Vec<serde_json::Value> = of_kind(&shown, "planet")
        .into_iter()
        .filter(|world| world["path"] == capital.to_string().as_str())
        .collect();
    assert_eq!(own.len(), 1, "the own world");
    assert_eq!(own[0]["owned"], true);
    assert_eq!(own[0]["known"], true);
    assert_grey(&shown, capital, outermost, &names);
}

#[laravel::test(app = test_instance)]
async fn the_coordinates_open_the_fog_and_keep_the_own_system_grey(app: Application) {
    let seeded = seed(&app, "szenario-einstieg-start").await;
    let admin = account(&seeded, "admin").await;
    let player = account(&seeded, "spieler").await;
    let seat = seat_of(&seeded);
    let (capital, outermost) = crowd_the_own_system(&seat).await;
    let names = real_names(&seat, capital).await;
    jump(&app, &admin, 1).await;
    let shown = chart(&app, &player).await;
    let systems = of_kind(&shown, "sys");
    assert!(systems.len() > 1, "the other systems are on the map again");
    assert!(
        systems.iter().any(|system| system["known"] == false),
        "the fog as before"
    );
    assert!(of_kind(&shown, "gal").len() > 1, "every galaxy as before");
    assert_grey(&shown, capital, outermost, &names);
}

#[laravel::test(app = test_instance)]
async fn the_first_flight_shows_the_own_system_as_before(app: Application) {
    let seeded = seed(&app, "szenario-einstieg-start").await;
    let admin = account(&seeded, "admin").await;
    let player = account(&seeded, "spieler").await;
    let seat = seat_of(&seeded);
    let (capital, _) = crowd_the_own_system(&seat).await;
    let mut names = real_names(&seat, capital).await;
    jump(&app, &admin, 2).await;
    let shown = chart(&app, &player).await;
    let mut drawn: Vec<String> = others(&shown, capital)
        .iter()
        .inspect(|world| assert_eq!(world["known"], true, "known from the first flight on: {world}"))
        .filter_map(|world| world["name"].as_str().map(str::to_owned))
        .collect();
    names.sort();
    drawn.sort();
    assert_eq!(drawn, names, "the real names from the first flight on");
}

#[laravel::test(app = test_instance)]
async fn the_old_scenarios_see_the_whole_map(app: Application) {
    let seeded = seed(&app, "szenario-menue-finden").await;
    let player = account(&seeded, "spieler").await;
    let shown = chart(&app, &player).await;
    assert!(of_kind(&shown, "gal").len() > 1, "every galaxy on floor 11");
    assert!(of_kind(&shown, "sys").len() > 1, "every system on floor 11");
    assert!(
        of_kind(&shown, "planet").iter().all(|world| world["known"] == true),
        "no greyed world on floor 11"
    );
}

#[laravel::test(app = test_instance)]
async fn the_first_world_takes_every_workshop_the_second_has_its_hurdles(app: Application) {
    let seeded = seed(&app, "szenario-einstieg-start").await;
    let seat = seat_of(&seeded);
    let player = seat.player;
    let (capital, kind, slots) = look(&seat, move |world| {
        let capital = world.players[&player].capital.expect("a capital");
        let planet = &world.universe.planets[&capital];
        (capital, planet.kind, planet.slots)
    })
    .await;
    let settings = Settings::defaults();
    assert_eq!(
        slots,
        settings.value(Param::WorldsCapitalSlots, GameMs(0)),
        "the small buildable part of the first world: worlds.capital_slots"
    );
    seat.edit(move |world| {
        if let Some(planet) = world.universe.planets.get_mut(&capital) {
            planet.stock.insert(Good::Adamant, PLENTY);
        }
    })
    .await
    .expect("the store");
    for good in Good::ALL.iter().copied().filter(|good| !good.is_raw()) {
        let placed = seat
            .play(Command::PlaceWorkshop {
                player,
                world: capital,
                good,
            })
            .await
            .expect("the store");
        assert!(
            placed.is_ok(),
            "{good:?} on the first world (kind {kind:?}): {placed:?}"
        );
        seat.play(Command::ClearWorkshop {
            player,
            world: capital,
            good,
        })
        .await
        .expect("the store")
        .expect("the workshop comes down again");
    }
    let (second, drawn_kind, drawn_slots) = look(&seat, move |world| {
        let (place, planet) = world
            .universe
            .planets
            .iter()
            .find(|(place, planet)| **place != capital && planet.owner.is_none())
            .expect("a free world");
        (*place, planet.kind, planet.slots)
    })
    .await;
    seat.edit(move |world| {
        assert!(world.universe.grant(second, Some(player)), "the second world");
        if let Some(planet) = world.universe.planets.get_mut(&second) {
            planet.stock.insert(Good::Adamant, PLENTY);
        }
    })
    .await
    .expect("the store");
    let (kept_kind, kept_slots) = look(&seat, move |world| {
        let planet = &world.universe.planets[&second];
        (planet.kind, planet.slots)
    })
    .await;
    assert_eq!((kept_kind, kept_slots), (drawn_kind, drawn_slots), "as drawn");
    let barred = Good::ALL
        .iter()
        .copied()
        .find(|good| !good.is_raw() && !good.can_be_made_on(drawn_kind))
        .expect("every kind bars a good");
    let refused = seat
        .play(Command::PlaceWorkshop {
            player,
            world: second,
            good: barred,
        })
        .await
        .expect("the store");
    assert_eq!(
        refused.map(|_| ()),
        Err(Refusal::WrongWorld(barred.label())),
        "the kind of the second world is a hurdle"
    );
}

#[laravel::test(app = test_instance)]
async fn the_detail_of_a_grey_world_and_of_the_own_system_names_no_holder(app: Application) {
    let seeded = seed(&app, "szenario-einstieg-start").await;
    let player = account(&seeded, "spieler").await;
    let seat = seat_of(&seeded);
    let (capital, outermost) = crowd_the_own_system(&seat).await;
    let other = PlayerId(seat.player.0 + 1);
    seat.edit(move |world| {
        world.universe.planets.get_mut(&outermost).expect("the world").owner = Some(other);
    })
    .await
    .expect("the store");
    let names = real_names(&seat, capital).await;
    assert!(names.len() >= 2, "other worlds to hide");
    for target in [format!("planet:{outermost}"), format!("sys:{}", capital.system_ref())] {
        let shown = app.get(format!("/fenster/auswahl?a={target}")).acting_as(&player).await;
        shown.assert_ok();
        let text = shown.text();
        for name in &names {
            assert!(!text.contains(name.as_str()), "{target} names {name}: {text}");
        }
        assert!(!text.contains("Ausspähen"), "{target} offers a spy action: {text}");
        assert!(
            !text.contains("Frei, kein Besitzer"),
            "{target} tells who holds it: {text}"
        );
    }
}
