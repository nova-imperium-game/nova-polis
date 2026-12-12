//! Scouting over HTTP (okf/features/intel.md): an action in a report sends a
//! probe through the rules, the capital pays for it (coupling to the worlds
//! of the universe), the admin log names it, and the Abwehr is set from the
//! window „Aufklärung“.
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use app::models::User;
use laravel::testing::prelude::*;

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
async fn a_probe_is_sent_from_a_report_paid_by_the_capital_and_logged(app: Application) {
    let seeded = seed(&app, "szenario-bericht-lesen").await;
    let player = account(&seeded, "spieler").await;
    app.get("/fenster/report:1")
        .acting_as(&player)
        .await
        .assert_ok()
        .assert_json_path("title", "Auspex-Bericht Eisenfall");
    let before = app.get("/fenster/world:aur:ueber").acting_as(&player).await.json();
    app.post("/handeln")
        .acting_as(&player)
        .form([("window", "report:1"), ("name", "spy"), ("argument", "1:29:7")])
        .await
        .assert_redirect_to("/");
    let overview = app.get("/fenster/aufklaerung").acting_as(&player).await;
    overview.assert_ok();
    let shown = overview.json().to_string();
    assert!(shown.contains("Spähschädel nach Eisenfall"), "{shown}");
    let after = app.get("/fenster/world:aur:ueber").acting_as(&player).await.json();
    assert_ne!(before["sections"], after["sections"], "the capital paid the probe");
    app.post("/handeln")
        .acting_as(&player)
        .form([("window", "aufklaerung"), ("name", "guard"), ("argument", "watch")])
        .await
        .assert_redirect_to("/");
    let admin = account(&seeded, "admin").await;
    app.get("/admin/protokoll")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("lines", |lines: Vec<serde_json::Value>| {
            lines.iter().any(|line| {
                line["action"] == "Aufklärung"
                    && line["detail"] == "Lea schickt einen Spähschädel, um Eisenfall auszuspähen (500 Adamant)"
            }) && lines
                .iter()
                .any(|line| line["action"] == "Abwehr" && line["detail"] == "Lea stellt die Abwehr auf Wachen (2000 Adamant)")
        });
}

#[laravel::test(app = test_instance)]
async fn a_refused_probe_is_flashed(app: Application) {
    let seeded = seed(&app, "szenario-erkunden").await;
    let player = account(&seeded, "spieler").await;
    app.post("/handeln")
        .acting_as(&player)
        .form([("window", "auswahl"), ("name", "sysscout"), ("argument", "99:1")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("refusal", "Dieses System gibt es nicht");
}
