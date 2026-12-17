//! The admin panel as its own surface (#170): the overview, the log with its
//! filters on the server and the export, the table of accounts.
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use app::game::audit;
use app::models::User;
use laravel::testing::prelude::*;

fn test_instance() -> Application {
    app::testing::configure()
        .with_envs([("POLIS_INSTANCE", "test"), ("POLIS_TEST_SEED", "true")])
        .create()
}

async fn seed(app: &Application, situation: &str) -> serde_json::Value {
    seed_with(app, situation, json!({})).await
}

async fn seed_with(app: &Application, situation: &str, numbers: serde_json::Value) -> serde_json::Value {
    let response = app
        .post("/api/test/seed")
        .json(json!({ "situation": situation, "numbers": numbers }))
        .await;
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

fn round_of(seeded: &serde_json::Value) -> i64 {
    seeded["round"].as_i64().expect("the round")
}

fn actions(lines: &[serde_json::Value]) -> Vec<String> {
    lines
        .iter()
        .map(|line| line["action"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[laravel::test(app = test_instance)]
async fn players_stay_out_of_the_new_pages(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let player = account(&seeded, "spieler").await;
    for page in ["/admin", "/admin/konten", "/admin/protokoll/export"] {
        app.get(page).acting_as(&player).await.assert_forbidden();
    }
    app.get("/admin").await.assert_forbidden();
}

#[laravel::test(app = test_instance)]
async fn the_overview_counts_what_happened(app: Application) {
    let seeded = seed(&app, "spieler-hat-gehandelt").await;
    let admin = account(&seeded, "admin").await;
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Uebersicht")
        .equals("round.number", 1)
        .equals("round.state", "running")
        .equals("clock.running", true)
        .equals("tiles.players", 1)
        .equals("tiles.active", 1)
        .satisfies("tiles.actions", |count: i64| count >= 2)
        .equals("tiles.changes", 0)
        .equals("tiles.interventions", 0)
        .equals("tiles.invitations", 0)
        .equals("window_ms", 3_600_000)
        .satisfies("activity", |hours: Vec<serde_json::Value>| {
            hours.len() == 24
                && hours
                    .last()
                    .and_then(|hour| hour["count"].as_i64())
                    .is_some_and(|count| count >= 2)
        })
        .equals("latest_actions.0.action", "Bau")
        .equals("latest_actions.0.actor", "Lea")
        .satisfies("latest_interventions", |lines: Vec<serde_json::Value>| lines.is_empty());

    // A change of the admin and an intervention of the game master count;
    // reads of admin pages do not.
    let round = round_of(&seeded);
    let mut master = admin.clone();
    master.role = "gm".to_owned();
    master.name = "Spielleitung Ada".to_owned();
    audit::record(
        round,
        &master,
        "gm.adjust",
        "Spieler 1 (Lea)",
        "Erz +50: Fehler beim Konvoi",
    )
    .await
    .expect("the store");
    app.put("/admin/zahlen/clock.tick_ms")
        .acting_as(&admin)
        .form([("value", "500")])
        .await
        .assert_redirect_to("/admin/zahlen");
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("tiles.changes", 1)
        .equals("tiles.interventions", 1)
        .equals("latest_interventions.0.action", "settings.change")
        .equals("latest_interventions.1.role", "gm")
        .equals("latest_interventions.1.actor", "Spielleitung Ada");
}

#[laravel::test(app = test_instance)]
async fn the_overview_follows_its_numbers(app: Application) {
    let seeded = seed_with(
        &app,
        "spieler-hat-gehandelt",
        json!({ "admin.overview_hours": 6, "admin.overview_rows": 3 }),
    )
    .await;
    let admin = account(&seeded, "admin").await;
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("activity", |hours: Vec<serde_json::Value>| hours.len() == 6)
        .satisfies("latest_actions", |lines: Vec<serde_json::Value>| lines.len() <= 3);
}

#[laravel::test(app = test_instance)]
async fn the_log_filters_on_the_server(app: Application) {
    let seeded = seed_with(&app, "zahl-geaendert", json!({ "clock.tick_ms": 500 })).await;
    let admin = account(&seeded, "admin").await;

    app.get("/admin/protokoll?rolle=spieler")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Protokoll")
        .equals("filters.role", "spieler")
        .satisfies("lines", |lines: Vec<serde_json::Value>| {
            !lines.is_empty()
                && lines.iter().all(|line| line["role"] == "spieler")
                && actions(&lines).contains(&"Beitritt".to_owned())
        });
    app.get("/admin/protokoll?rolle=admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("lines", |lines: Vec<serde_json::Value>| {
            !lines.is_empty() && lines.iter().all(|line| line["role"] == "admin")
        });
    app.get("/admin/protokoll?wer=lea")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("lines", |lines: Vec<serde_json::Value>| {
            !lines.is_empty() && lines.iter().all(|line| line["actor"] == "Lea")
        });
    app.get("/admin/protokoll?aktion=settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("lines", |lines: Vec<serde_json::Value>| {
            actions(&lines) == vec!["settings.change".to_owned()]
        });
    app.get("/admin/protokoll?suche=1000")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("lines", |lines: Vec<serde_json::Value>| {
            !lines.is_empty()
                && lines.iter().all(|line| {
                    let text = format!("{} {} {}", line["subject"], line["detail"], line["actor"]);
                    text.contains("1000")
                })
        });
    app.get("/admin/protokoll?von=2999-01-01")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("more", false)
        .satisfies("lines", |lines: Vec<serde_json::Value>| lines.is_empty());
    app.get("/admin/protokoll?bis=2000-01-01")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("lines", |lines: Vec<serde_json::Value>| lines.is_empty());
    // A date that is no date filters nothing rather than failing.
    app.get("/admin/protokoll?von=gestern")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("lines", |lines: Vec<serde_json::Value>| !lines.is_empty());
}

#[laravel::test(app = test_instance)]
async fn the_log_has_pages(app: Application) {
    let seeded = seed_with(&app, "laufende-runde", json!({ "admin.log_rows": 10 })).await;
    let admin = account(&seeded, "admin").await;
    for _ in 0..12 {
        app.get("/admin/konten").acting_as(&admin).await.assert_ok();
    }
    app.get("/admin/protokoll")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("page", 1)
        .equals("per_page", 10)
        .equals("more", true)
        .satisfies("lines", |lines: Vec<serde_json::Value>| lines.len() == 10);
    app.get("/admin/protokoll?seite=2")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("page", 2)
        .satisfies("lines", |lines: Vec<serde_json::Value>| {
            !lines.is_empty() && lines.len() <= 10
        });
    app.get("/admin/protokoll?seite=0")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("page", 1);
}

#[laravel::test(app = test_instance)]
async fn the_log_exports_as_csv_and_the_export_is_logged(app: Application) {
    let seeded = seed_with(&app, "zahl-geaendert", json!({ "clock.tick_ms": 500 })).await;
    let admin = account(&seeded, "admin").await;
    let response = app.get("/admin/protokoll/export?rolle=spieler").acting_as(&admin).await;
    response.assert_ok();
    response.assert_header_contains("content-type", "text/csv");
    response.assert_header_contains("content-disposition", "attachment");
    let text = response.text();
    let mut rows = text.lines();
    assert_eq!(rows.next(), Some("Zeit;Rolle;Wer;Aktion;Betreff;Einzelheiten"));
    assert!(text.contains(";spieler;Lea;Beitritt;"), "{text}");
    assert!(!text.contains(";admin;"), "{text}");
    app.get("/admin/protokoll?aktion=admin.export")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("lines.0.action", "admin.export")
        .equals("lines.0.subject", "Protokoll")
        .satisfies("lines.0.detail", |detail: String| detail.contains("rolle=spieler"));
}

#[laravel::test(app = test_instance)]
async fn the_accounts_table_lists_every_account(app: Application) {
    let seeded = seed(&app, "spieler-hat-gehandelt").await;
    let admin = account(&seeded, "admin").await;
    app.get("/admin/konten")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Konten")
        .satisfies("accounts", |rows: Vec<serde_json::Value>| {
            let admin_row = rows.iter().find(|row| row["role"] == "admin");
            let lea = rows.iter().find(|row| row["realm"] == "Lea");
            admin_row.is_some_and(|row| row["seat"].is_null() && row["status"] == "Verwaltung")
                && lea.is_some_and(|row| {
                    row["seat"] == 1
                        && row["status"] == "beigetreten"
                        && row["last_action"].is_string()
                        && row["actions"].as_i64().is_some_and(|count| count >= 2)
                })
        });
    let protocol = app.get("/admin/protokoll?aktion=admin.read").acting_as(&admin).await;
    protocol.assert_inertia().equals("lines.0.subject", "Konten");
}

#[laravel::test(app = test_instance)]
async fn an_invited_account_shows_as_invited(app: Application) {
    let seeded = seed(&app, "zwei-spieler").await;
    let admin = account(&seeded, "admin").await;
    app.get("/admin/konten")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("accounts", |rows: Vec<serde_json::Value>| {
            rows.iter()
                .filter(|row| row["role"] == "spieler")
                .all(|row| row["status"] == "eingeladen" && row["seat"].is_null() && row["last_action"].is_null())
        });
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("tiles.invitations", 2)
        .equals("tiles.players", 0);
}
