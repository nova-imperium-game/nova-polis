//! The shell over HTTP: scenario seeds, window views and actions, the marks
//! of the band (okf/architecture/shell.md).
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use app::game::seeds::Seed;
use app::models::User;
use laravel::testing::prelude::*;
use polis_core::{Building, Command, PlayerId};

fn test_instance() -> Application {
    app::testing::configure()
        .with_envs([("POLIS_INSTANCE", "test"), ("POLIS_TEST_SEED", "true")])
        .create()
}

async fn seed(app: &Application, situation: &str) -> serde_json::Value {
    let response = app.post("/api/test/seed").json(json!({ "situation": situation })).await;
    response.assert_ok();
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

#[laravel::test(app = test_instance)]
async fn a_scenario_seeds_lea_and_an_unknown_one_is_refused(app: Application) {
    let seeded = seed(&app, "szenario-menue-finden").await;
    let player = account(&seeded, "spieler").await;
    assert_eq!(player.seat, Some(1));
    app.get("/")
        .acting_as(&player)
        .await
        .assert_inertia()
        .component("Spiel")
        .equals("player.name", "Lea")
        .equals("notices.0.category", "Erste Schritte")
        .equals("notices.0.decision", false);
    app.post("/api/test/seed")
        .json(json!({ "situation": "szenario-gibt-es-nicht" }))
        .await
        .assert_unprocessable();
    app.post("/api/test/seed")
        .json(json!({ "situation": "szenario-menue-finden", "numbers": { "no.such": 1 } }))
        .await
        .assert_unprocessable();
}

#[laravel::test(app = test_instance)]
async fn a_window_no_system_has_is_not_found(app: Application) {
    let seeded = seed(&app, "szenario-menue-finden").await;
    let player = account(&seeded, "spieler").await;
    app.get("/fenster/nirgends").acting_as(&player).await.assert_not_found();
    app.get("/fenster/world:aur:bauen?a=x")
        .acting_as(&player)
        .await
        .assert_not_found();
    app.post("/handeln")
        .acting_as(&player)
        .form([("window", "nirgends"), ("name", "go"), ("argument", "")])
        .await
        .assert_not_found();
}

#[laravel::test(app = test_instance)]
async fn windows_need_a_seat(app: Application) {
    let seeded = seed(&app, "neuer-spieler").await;
    let newcomer = account(&seeded, "spieler").await;
    app.get("/fenster/tore").acting_as(&newcomer).await.assert_forbidden();
    app.post("/lage/markieren")
        .acting_as(&newcomer)
        .form([("notice", "x"), ("mark", "spaeter")])
        .await
        .assert_forbidden();
}

#[laravel::test(app = test_instance)]
async fn a_notice_is_put_off_or_seen_and_nothing_else(app: Application) {
    let seeded = seed(&app, "szenario-menue-finden").await;
    let player = account(&seeded, "spieler").await;
    for mark in ["spaeter", "gesehen"] {
        app.post("/lage/markieren")
            .acting_as(&player)
            .form([("notice", "aufstand:golgatha"), ("mark", mark)])
            .await
            .assert_redirect_to("/");
    }
    let marks = app::game::notices::marks(player.id).await.expect("the store");
    assert_eq!(marks.get("aufstand:golgatha").map(String::as_str), Some("gesehen"));
    app.post("/lage/markieren")
        .acting_as(&player)
        .form([("notice", "aufstand:golgatha"), ("mark", "vergessen")])
        .await
        .assert_unprocessable();
}

#[laravel::test(app = test_instance)]
async fn a_seed_plays_commands_and_sets_the_world(app: Application) {
    let seeded = seed(&app, "szenario-menue-finden").await;
    let round = seeded["round"].as_i64().expect("a round");
    let seed = Seed {
        round,
        player: PlayerId(1),
    };
    let built = seed
        .play(Command::Build {
            player: seed.player,
            building: Building::Mine,
        })
        .await
        .expect("the store");
    assert!(built.is_ok());
    seed.edit(|world| {
        if let Some(lea) = world.players.get_mut(&PlayerId(1)) {
            lea.name = "Lea von Aurelia".to_owned();
        }
    })
    .await
    .expect("the store");
    let player = account(&seeded, "spieler").await;
    app.get("/")
        .acting_as(&player)
        .await
        .assert_inertia()
        .equals("player.name", "Lea von Aurelia")
        .equals("home.mines", 1);
}

#[laravel::test(app = test_instance)]
async fn the_account_window_carries_the_sound_levels(app: Application) {
    let seeded = seed(&app, "szenario-ton-leiser").await;
    let player = account(&seeded, "spieler").await;
    let response = app.get("/fenster/konto").acting_as(&player).await;
    response.assert_ok();
    let shown: serde_json::Value = response.json();
    assert_eq!(shown["numbers"]["sound.volume_loud"], json!(1000));
    assert_eq!(shown["numbers"]["sound.volume_quiet"], json!(250));
    app.post("/handeln")
        .acting_as(&player)
        .form([("window", "konto"), ("name", "ton"), ("argument", "vol:1")])
        .await
        .assert_not_found();
}
