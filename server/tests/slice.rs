//! The first vertical slice over HTTP: seed, login link, joining, the home
//! world, the admin panel (numbers, log, players, clock) and its guards.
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

#[laravel::test]
async fn seeding_is_off_on_production(app: Application) {
    app.post("/api/test/seed")
        .json(json!({ "situation": "laufende-runde" }))
        .await
        .assert_not_found();
}

#[laravel::test(app = test_instance)]
async fn an_unknown_situation_is_refused(app: Application) {
    app.post("/api/test/seed")
        .json(json!({ "situation": "gibt-es-nicht" }))
        .await
        .assert_unprocessable();
    app.post("/api/test/seed")
        .json(json!({ "situation": "laufende-runde", "numbers": { "no.such": 1 } }))
        .await
        .assert_unprocessable();
}

#[laravel::test(app = test_instance)]
async fn a_login_link_opens_the_game_of_the_player(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let link = seeded["logins"]["spieler"].as_str().expect("link").to_owned();
    let player = account(&seeded, "spieler").await;
    app.get(&link)
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&player);
    app.get("/anmelden/unbekannt").await.assert_not_found();
    app.get("/")
        .acting_as(&player)
        .await
        .assert_inertia()
        .component("Spiel")
        .equals("player.name", "Lea")
        .equals("player.seat", 1)
        .satisfies("home.ore", |ore: i64| ore >= 200)
        .equals("home.mines", 0)
        .equals("home.mine_cost", 100)
        .equals("home.tick_ms", 1000)
        .satisfies("feed.0.text", |text: String| {
            text.starts_with("Lea gründet ein Reich auf ")
        })
        .equals("feed.1.text", "Lea ist der Runde beigetreten")
        .equals("clock.running", true);
}

#[laravel::test(app = test_instance)]
async fn an_invited_player_joins_on_the_first_visit(app: Application) {
    let seeded = seed(&app, "zwei-spieler").await;
    let link = seeded["logins"]["tom"].as_str().expect("link").to_owned();
    app.get(&link).await.assert_redirect_to("/");
    let tom = account(&seeded, "tom").await;
    assert_eq!(tom.seat, Some(1));
}

#[laravel::test(app = test_instance)]
async fn a_new_player_joins_with_a_name(app: Application) {
    let seeded = seed(&app, "neuer-spieler").await;
    let player = account(&seeded, "spieler").await;
    app.get("/")
        .acting_as(&player)
        .await
        .assert_inertia()
        .equals("player", serde_json::Value::Null);
    app.post("/beitritt")
        .acting_as(&player)
        .form([("name", "  ")])
        .await
        .assert_redirect();
    app.post("/beitritt")
        .acting_as(&player)
        .form([("name", "Lea")])
        .await
        .assert_redirect_to("/");
    let player = account(&seeded, "spieler").await;
    assert_eq!(player.seat, Some(1));
    app.post("/beitritt")
        .acting_as(&player)
        .form([("name", "Lea2")])
        .await
        .assert_forbidden();
}

#[laravel::test(app = test_instance)]
async fn a_mine_is_built_and_a_second_one_is_too_expensive(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let player = account(&seeded, "spieler").await;
    app.post("/bauten")
        .acting_as(&player)
        .form([("building", "mine")])
        .await
        .assert_redirect_to("/");
    app.post("/bauten")
        .acting_as(&player)
        .form([("building", "mine")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("home.mines", 1)
        .flash("refusal", "Zu wenig Erz: 150 nötig, 100 da");
    app.post("/bauten")
        .acting_as(&player)
        .form([("building", "palast")])
        .await
        .assert_unprocessable();
    let admin = account(&seeded, "admin").await;
    app.post("/bauten")
        .acting_as(&admin)
        .form([("building", "mine")])
        .await
        .assert_forbidden();
}

#[laravel::test(app = test_instance)]
async fn players_stay_out_of_the_admin_panel(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let player = account(&seeded, "spieler").await;
    for page in ["/admin/zahlen", "/admin/protokoll", "/admin/uhr", "/admin/spieler/1"] {
        app.get(page).acting_as(&player).await.assert_forbidden();
    }
    app.put("/admin/zahlen/clock.tick_ms")
        .acting_as(&player)
        .form([("value", "500")])
        .await
        .assert_forbidden();
}

#[laravel::test(app = test_instance)]
async fn the_admin_changes_a_number_from_now_on(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    app.get("/admin/zahlen")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Zahlen")
        .equals("rows.0.code", "account.code_failures_per_minute");
    app.put("/admin/zahlen/clock.tick_ms")
        .acting_as(&admin)
        .form([("value", "500")])
        .await
        .assert_redirect_to("/admin/zahlen");
    app.put("/admin/zahlen/clock.tick_ms")
        .acting_as(&admin)
        .form([("value", "99")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("refused.code", "clock.tick_ms")
        .flash("refused.message", "clock.tick_ms: 99 liegt außerhalb von 100 bis 60000");
    app.put("/admin/zahlen/clock.tick_ms")
        .acting_as(&admin)
        .form([("value", "viel")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("refused.message", "clock.tick_ms: „viel“ ist keine ganze Zahl");
    app.put("/admin/zahlen/ordal.worlds")
        .acting_as(&admin)
        .form([("value", "1")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "refused.message",
            "ordal.worlds kann nur zwischen zwei Runden geändert werden",
        );
    app.put("/admin/zahlen/no.such")
        .acting_as(&admin)
        .form([("value", "1")])
        .await
        .assert_not_found();
    app.get("/admin/zahlen")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("rows", |rows: Vec<serde_json::Value>| {
            rows.iter()
                .any(|row| row["code"] == "clock.tick_ms" && row["value"] == 500 && row["from"].is_string())
        });
    app.get("/admin/protokoll")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Protokoll")
        .satisfies("lines", |lines: Vec<serde_json::Value>| {
            lines.iter().any(|line| {
                line["action"] == "settings.change"
                    && line["subject"] == "clock.tick_ms"
                    && line["detail"]
                        .as_str()
                        .is_some_and(|detail| detail.starts_with("1000 → 500"))
                    && line["role"] == "admin"
            }) && lines
                .iter()
                .any(|line| line["action"] == "Beitritt" && line["actor"] == "Lea" && line["subject"] == "Spieler 1")
                && lines
                    .iter()
                    .any(|line| line["action"] == "admin.read" && line["subject"] == "Zahlen")
        });
}

#[laravel::test(app = test_instance)]
async fn the_admin_reads_a_player_and_the_read_is_logged(app: Application) {
    let seeded = seed(&app, "spieler-hat-gehandelt").await;
    let admin = account(&seeded, "admin").await;
    app.get("/admin/spieler/1")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Spieler")
        .equals("player.name", "Lea")
        .equals("player.mines", 1);
    app.get("/admin/spieler/9").acting_as(&admin).await.assert_not_found();
    app.get("/admin/protokoll")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("lines", |lines: Vec<serde_json::Value>| {
            lines[0]["action"] == "admin.read"
                && lines[0]["subject"] == "Spieler 1 (Lea)"
                && lines
                    .iter()
                    .any(|line| line["action"] == "Bau" && line["detail"] == "Lea baut Mine (Stufe 1) für 100 Erz")
        });
}

#[laravel::test(app = test_instance)]
async fn the_clock_pauses_resumes_and_moves_forward(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    app.get("/admin/uhr")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Uhr")
        .equals("running", true)
        .equals("may_fast_forward", true);
    app.post("/admin/uhr/anhalten")
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("running", false);
    app.post("/admin/uhr/anhalten")
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("refused", "Die Spieluhr steht bereits");
    app.post("/admin/uhr/vorspulen")
        .acting_as(&admin)
        .form([("by", "1h")])
        .follow_redirects()
        .await
        .assert_inertia()
        .satisfies("time", |time: String| time.starts_with("1h"));
    app.post("/admin/uhr/vorspulen")
        .acting_as(&admin)
        .form([("by", "bald")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("refused", "„bald“ ist keine Dauer wie 1h oder 2d 3h");
    app.post("/admin/uhr/fortsetzen")
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("running", true);
    let player = account(&seeded, "spieler").await;
    app.get("/")
        .acting_as(&player)
        .await
        .assert_inertia()
        .satisfies("home.ore", |ore: i64| ore >= 200 + 2 * 3600);
}

#[laravel::test]
async fn fast_forward_is_refused_on_production(app: Application) -> laravel::Result<()> {
    let round = app::game::start_round().await?;
    let admin = laravel::model::create!(User {
        name: "admin",
        email: "admin@test.invalid",
        password: "geheim-genug",
        role: "admin",
        round_id: round,
        second_factor_at: laravel::now(),
    })
    .await?;
    app.post("/admin/uhr/vorspulen")
        .acting_as(&admin)
        .form([("by", "1h")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("may_fast_forward", false)
        .flash("refused", "Vorspulen geht nur auf Demo- und Testinstanzen");
    Ok(())
}

#[laravel::test(app = test_instance)]
async fn the_admin_invites_a_player(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    app.post("/admin/einladungen")
        .acting_as(&admin)
        .form([("name", "Mara"), ("email", "mara@example.org")])
        .await
        .assert_redirect_to("/admin/einladungen");
    app.post("/admin/einladungen")
        .acting_as(&admin)
        .form([("name", "M".repeat(41)), ("email", "lang@example.org".to_owned())])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("refused", "Der Name ist länger als 40 Zeichen");
    let page = app.get("/admin/einladungen").acting_as(&admin).await;
    let listed = page.assert_inertia();
    listed
        .component("Admin/Einladungen")
        .has_count("invitations", 1)
        .equals("invitations.0.name", "Mara")
        .equals("invitations.0.seat", serde_json::Value::Null);
    let player = account(&seeded, "spieler").await;
    app.get("/admin/einladungen")
        .acting_as(&player)
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn the_console_starts_a_round_with_its_admin(app: Application) {
    app.command("polis:start Ada ada@example.org")
        .await
        .assert_successful()
        .assert_output_contains("Passwort setzen für Ada:");
    let admin = User::query()
        .filter(User::name.eq("Ada"))
        .first()
        .await
        .expect("the store")
        .expect("the admin");
    assert!(admin.is_admin());
    assert!(admin.round_id.is_some());
}

#[laravel::test(app = test_instance)]
async fn the_player_gets_the_map_with_the_home_and_its_numbers(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let player = account(&seeded, "spieler").await;
    app.get("/")
        .acting_as(&player)
        .await
        .assert_inertia()
        .component("Spiel")
        .satisfies("chart.home", |home: String| home.split(':').count() == 3)
        .equals("chart.angle_steps", 1000)
        .equals("chart.objects.0.kind", "gal")
        .equals("chart.objects.0.path", "1")
        .equals("chart.objects.1.kind", "sys")
        .equals("chart.objects.1.parent", "1")
        .satisfies("chart.numbers", |numbers: serde_json::Value| {
            numbers["map.hit_min_px"] == 24
        })
        .satisfies("chart.objects", |objects: Vec<serde_json::Value>| {
            objects.iter().filter(|object| object["owned"] == true).count() == 1
        });
}
