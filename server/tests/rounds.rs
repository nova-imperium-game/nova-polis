//! Round end, the next round, the archive and the Runden-Rewind over HTTP
//! (okf/architecture/round-and-clock.md).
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
async fn closing_archives_the_round_once_and_is_logged(app: Application) {
    let seeded = seed(&app, "spieler-hat-gehandelt").await;
    let admin = account(&seeded, "admin").await;
    app.get("/admin/runden")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Runden")
        .equals("closable", true)
        .equals("rounds.0.number", 1)
        .equals("rounds.0.state", "läuft");
    app.post("/admin/runden/abschliessen")
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("closable", false)
        .equals("rounds.0.state", "abgeschlossen")
        .equals("rounds.0.participants", 1);
    app.post("/admin/runden/abschliessen")
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("refused", "Runde 1 ist schon abgeschlossen");
    app.get("/admin/protokoll")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("lines", |lines: Vec<serde_json::Value>| {
            lines
                .iter()
                .any(|line| line["action"] == "round.close" && line["subject"] == "Runde 1")
                && lines
                    .iter()
                    .any(|line| line["action"] == "Rundenende" && line["subject"] == "Runde")
                && lines
                    .iter()
                    .any(|line| line["action"] == "Endstand" && line["subject"] == "Spieler 1")
        });
    let player = account(&seeded, "spieler").await;
    app.get("/")
        .acting_as(&player)
        .await
        .assert_inertia()
        .equals("player.name", "Lea")
        .equals("home.mines", 1)
        .equals("feed.0.text", "Runde 1 abgeschlossen, 1 Teilnehmer");
}

#[laravel::test(app = test_instance)]
async fn a_new_round_closes_the_old_one_and_moves_every_account(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let old = admin.round_id.expect("a round");
    app.post("/admin/runden/neu")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/runden");
    let admin = account(&seeded, "admin").await;
    let player = account(&seeded, "spieler").await;
    assert_ne!(admin.round_id, Some(old));
    assert_eq!(player.round_id, admin.round_id);
    assert_eq!(player.seat, None, "a new round, a new seat");
    app.get("/admin/runden")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("current", 2)
        .equals("rounds.0.state", "läuft")
        .equals("rounds.1.state", "abgeschlossen")
        .equals("rounds.1.participants", 1);
    app.get("/admin/protokoll")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("lines", |lines: Vec<serde_json::Value>| {
            lines
                .iter()
                .any(|line| line["action"] == "round.start" && line["detail"] == "folgt auf Runde 1")
        });
    app.get("/archiv")
        .acting_as(&player)
        .await
        .assert_inertia()
        .component("Archiv")
        .equals("rounds.0.running", true)
        .equals("rounds.0.rewind", false)
        .equals("rounds.1.rewind", true);
}

#[laravel::test(app = test_instance)]
async fn the_rewind_tells_the_facts_of_a_finished_round(app: Application) {
    let seeded = seed(&app, "runde-beendet").await;
    let player = account(&seeded, "spieler").await;
    let round = seeded["round"].as_i64().expect("the round");
    app.get(format!("/archiv/{round}"))
        .acting_as(&player)
        .await
        .assert_inertia()
        .component("Rewind")
        .equals("number", 1)
        .equals("cards.0.kind", "round")
        .equals("cards.0.participants", 1)
        .equals("cards.1.kind", "buildings")
        .equals("cards.1.mines", 1)
        .equals("cards.1.ore_spent", 100)
        .equals("cards.2.kind", "standing")
        .equals("cards.2.mines", 1);
    let admin = account(&seeded, "admin").await;
    app.get(format!("/archiv/{round}"))
        .acting_as(&admin)
        .await
        .assert_not_found();
}

#[laravel::test(app = test_instance)]
async fn the_running_round_and_other_lines_have_no_rewind(app: Application) {
    let running = seed(&app, "laufende-runde").await;
    let player = account(&running, "spieler").await;
    let round = running["round"].as_i64().expect("the round");
    app.get(format!("/archiv/{round}"))
        .acting_as(&player)
        .await
        .assert_not_found();
    let finished = seed(&app, "runde-beendet").await;
    let other = finished["round"].as_i64().expect("the round");
    app.get(format!("/archiv/{other}"))
        .acting_as(&player)
        .await
        .assert_not_found();
    app.get("/archiv").await.assert_forbidden();
}
