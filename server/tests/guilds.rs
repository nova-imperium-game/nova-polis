//! Missions and guilds over HTTP: the scenario seeds, the windows and their
//! actions (okf/features/missions-guilds.md).
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use app::models::User;
use laravel::testing::prelude::*;

fn test_instance() -> Application {
    app::testing::configure()
        .with_envs([("POLIS_INSTANCE", "test"), ("POLIS_TEST_SEED", "true")])
        .create()
}

async fn lea(app: &Application, situation: &str) -> User {
    let response = app.post("/api/test/seed").json(json!({ "situation": situation })).await;
    response.assert_ok();
    let seeded: serde_json::Value = response.json();
    let link = seeded["logins"]["spieler"].as_str().expect("a login link");
    let token = link.trim_start_matches("/anmelden/").to_owned();
    User::query()
        .filter(User::login_token.eq(token))
        .first()
        .await
        .expect("the store")
        .expect("the account")
}

async fn shows(app: &Application, player: &User, window: &str, fact: &str) {
    let response = app.get(format!("/fenster/{window}")).acting_as(player).await;
    response.assert_ok();
    let shown: serde_json::Value = response.json();
    assert!(shown.to_string().contains(fact), "{window}: {fact} in {shown}");
}

async fn press(app: &Application, player: &User, window: &str, name: &str, argument: &str) {
    app.post("/handeln")
        .acting_as(player)
        .form([("window", window), ("name", name), ("argument", argument)])
        .await
        .assert_redirect_to("/");
}

#[laravel::test(app = test_instance)]
async fn a_mission_is_seeded_open_and_chosen(app: Application) {
    let player = lea(&app, "szenario-mission").await;
    shows(&app, &player, "mis:eis", "DEINE MÖGLICHKEITEN").await;
    press(&app, &player, "mis:eis", "miopt", "0").await;
    shows(&app, &player, "missionen:fertig", "ABGESCHLOSSEN").await;
}

#[laravel::test(app = test_instance)]
async fn the_guild_scenarios_seed_the_eisenbund(app: Application) {
    let player = lea(&app, "szenario-gilde-mission").await;
    shows(&app, &player, "gilde", "Eisenbund").await;
    shows(&app, &player, "ruf:1", "Kaltmark").await;
    press(&app, &player, "ruf:1", "gcall", "1:ja").await;
    let player = lea(&app, "szenario-gilde-regeln").await;
    shows(&app, &player, "gilde:pol", "Lehre: Schwurbund").await;
    press(&app, &player, "gilde:pol", "gcons", "hilfe").await;
    let player = lea(&app, "szenario-gildenabgabe").await;
    shows(&app, &player, "gabgabe", "FÄLLIG").await;
    press(&app, &player, "gabgabe", "gpay", "alles").await;
    let player = lea(&app, "szenario-zeitleiste").await;
    shows(&app, &player, "gabgabe", "ANGEKÜNDIGT").await;
}
