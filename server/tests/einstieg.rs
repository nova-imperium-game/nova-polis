//! Einstieg und Tutorial, part 1 over HTTP: the menu state of each player
//! (open, locked with its reason, hidden), the option „Alles zeigen“, the
//! stage floor of a round and the admin's jump between stages
//! (okf/features/v3-first-hours.md, v3-progressive-disclosure.md).
//!
//! Contract written red before the system (okf/architecture/testing.md):
//!
//! * the game page `/` carries the prop `menu`: `stage` (the stage shown,
//!   derived and raised to the floor), `show_all` (the option „Alles
//!   zeigen“) and `entries`, one per entry of `resources/js/shell/menu.ts`:
//!   `{ key, stage, state: "open" | "locked" | "hidden", reason }`; `reason`
//!   names the trigger („Öffnet mit Astronomie 1“) and is `null` when open;
//! * `POST /konto/alles-zeigen` with `zeigen=an|aus` sets the option of the
//!   player (per account, no game command);
//! * `GET /admin/stufen` (page `Admin/Stufen`, props `floor` and `stages`) and
//!   `POST /admin/stufen` with `stufe=<n>` set the stage floor of the round,
//!   owner (admin) only, logged in the Protokoll;
//! * scenarios `szenario-einstieg-*` play on floor 0, every other scenario on
//!   floor 11 (everything open).
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use app::game::seeds::Seed;
use app::models::User;
use laravel::testing::prelude::*;
use polis_core::PlayerId;

/// The first start: at most this many operating elements (catalogue A1);
/// the open menu entries are a part of them.
const FIRST_START_ELEMENTS: usize = 5;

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

/// The window keys of the menu (`resources/js/shell/menu.ts`).
fn menu_keys() -> Vec<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/resources/js/shell/menu.ts");
    let text = std::fs::read_to_string(path).expect("the menu");
    text.split("key: '")
        .skip(1)
        .filter_map(|rest| rest.split('\'').next())
        .map(str::to_owned)
        .collect()
}

/// The prop `menu` of the game page of `player`.
async fn menu(app: &Application, player: &User) -> serde_json::Value {
    let mut found = serde_json::Value::Null;
    app.get("/")
        .acting_as(player)
        .await
        .assert_inertia()
        .component("Spiel")
        .satisfies("menu", |shown: serde_json::Value| {
            found = shown;
            true
        });
    assert!(found.is_object(), "the game page carries the prop „menu“");
    found
}

fn entries(menu: &serde_json::Value) -> Vec<serde_json::Value> {
    menu["entries"].as_array().cloned().unwrap_or_default()
}

fn entry(menu: &serde_json::Value, key: &str) -> serde_json::Value {
    let found = entries(menu).into_iter().find(|entry| entry["key"] == key);
    assert!(found.is_some(), "the menu state names „{key}“");
    found.unwrap_or_default()
}

fn keys_in(menu: &serde_json::Value, state: &str) -> Vec<String> {
    entries(menu)
        .iter()
        .filter(|entry| entry["state"] == state)
        .filter_map(|entry| entry["key"].as_str().map(str::to_owned))
        .collect()
}

#[laravel::test(app = test_instance)]
async fn every_menu_entry_has_a_stage_and_the_old_scenarios_see_everything(app: Application) {
    let seeded = seed(&app, "szenario-menue-finden").await;
    let player = account(&seeded, "spieler").await;
    let shown = menu(&app, &player).await;
    assert_eq!(shown["stage"], 11, "the old scenarios play on floor 11");
    let mut listed: Vec<String> = entries(&shown)
        .iter()
        .filter_map(|entry| entry["key"].as_str().map(str::to_owned))
        .collect();
    let mut keys = menu_keys();
    listed.sort();
    keys.sort();
    assert_eq!(listed, keys, "one state per entry of menu.ts");
    for each in entries(&shown) {
        assert!(each["stage"].is_u64(), "a stage for {each}");
        assert_eq!(each["state"], "open", "everything open on floor 11: {each}");
        assert!(each["reason"].is_null(), "an open entry needs no reason: {each}");
    }
}

#[laravel::test(app = test_instance)]
async fn a_new_realm_sees_only_the_entries_of_the_landing(app: Application) {
    let seeded = seed(&app, "szenario-einstieg-start").await;
    let player = account(&seeded, "spieler").await;
    let shown = menu(&app, &player).await;
    assert_eq!(shown["stage"], 0, "the landing");
    assert_eq!(shown["show_all"], false, "„Alles zeigen“ is off at first");
    let open = keys_in(&shown, "open");
    assert!(open.contains(&"cmd".to_owned()), "the Kommando leads in: {open:?}");
    assert!(
        open.contains(&"konto".to_owned()),
        "the option „Alles zeigen“ lives in konto: {open:?}"
    );
    assert!(open.len() < FIRST_START_ELEMENTS, "a slim first start (A1): {open:?}");
    assert!(
        keys_in(&shown, "locked").is_empty(),
        "nothing greyed without „Alles zeigen“"
    );
    for key in ["boerse", "gilde", "soziales"] {
        let hidden = entry(&shown, key);
        assert_eq!(hidden["state"], "hidden", "{key} waits for its stage");
    }
    assert_eq!(
        entry(&shown, "gilde")["stage"],
        3,
        "the guild comes with the first contact"
    );
    assert_eq!(
        entry(&shown, "boerse")["stage"],
        4,
        "the exchange comes with the colonies"
    );
    for each in entries(&shown) {
        if each["state"] == "hidden" {
            let reason = each["reason"].as_str().unwrap_or_default();
            assert!(
                reason.starts_with("Öffnet mit "),
                "the reason names the trigger: {each}"
            );
        }
    }
    assert!(
        entries(&shown)
            .iter()
            .any(|each| each["reason"] == "Öffnet mit Astronomie 1"),
        "Astronomie 1 opens the coordinates"
    );
}

#[laravel::test(app = test_instance)]
async fn alles_zeigen_shows_the_locked_entries_with_their_reason(app: Application) {
    let seeded = seed(&app, "szenario-einstieg-start").await;
    let player = account(&seeded, "spieler").await;
    let before = menu(&app, &player).await;
    app.post("/konto/alles-zeigen")
        .acting_as(&player)
        .form([("zeigen", "an")])
        .await
        .assert_redirect_to("/");
    let shown = menu(&app, &player).await;
    assert_eq!(shown["show_all"], true);
    assert_eq!(shown["stage"], 0, "the option shows, it opens nothing");
    assert!(
        keys_in(&shown, "hidden").is_empty(),
        "nothing hidden with „Alles zeigen“"
    );
    assert_eq!(keys_in(&shown, "open"), keys_in(&before, "open"));
    let exchange = entry(&shown, "boerse");
    assert_eq!(exchange["state"], "locked");
    assert_eq!(exchange["reason"], entry(&before, "boerse")["reason"]);
    assert!(
        exchange["reason"]
            .as_str()
            .is_some_and(|reason| reason.starts_with("Öffnet mit ")),
        "greyed out with its reason (A3): {exchange}"
    );
    app.post("/konto/alles-zeigen")
        .acting_as(&player)
        .form([("zeigen", "aus")])
        .await
        .assert_redirect_to("/");
    let again = menu(&app, &player).await;
    assert_eq!(again["show_all"], false);
    assert_eq!(entry(&again, "boerse")["state"], "hidden");
    app.post("/konto/alles-zeigen")
        .acting_as(&player)
        .form([("zeigen", "vielleicht")])
        .await
        .assert_unprocessable();
}

#[laravel::test(app = test_instance)]
async fn alles_zeigen_belongs_to_one_player(app: Application) {
    let seeded = seed(&app, "szenario-einstieg-start").await;
    let player = account(&seeded, "spieler").await;
    app.post("/konto/alles-zeigen")
        .acting_as(&player)
        .form([("zeigen", "an")])
        .await
        .assert_redirect_to("/");
    let other = seed(&app, "szenario-einstieg-start").await;
    let newcomer = account(&other, "spieler").await;
    assert_eq!(menu(&app, &newcomer).await["show_all"], false);
}

#[laravel::test(app = test_instance)]
async fn astronomie_1_opens_the_entries_of_the_coordinates(app: Application) {
    let seeded = seed(&app, "szenario-einstieg-start").await;
    let player = account(&seeded, "spieler").await;
    let before = menu(&app, &player).await;
    let waiting: Vec<String> = entries(&before)
        .iter()
        .filter(|each| each["reason"] == "Öffnet mit Astronomie 1")
        .filter_map(|each| each["key"].as_str().map(str::to_owned))
        .collect();
    assert!(!waiting.is_empty(), "some entries wait for Astronomie 1");
    let round = seeded["round"].as_i64().expect("a round");
    let seed = Seed {
        round,
        player: PlayerId(1),
    };
    seed.edit(|world| {
        world.research.realms.entry(PlayerId(1)).or_default().astronomy = 1;
    })
    .await
    .expect("the store");
    let after = menu(&app, &player).await;
    assert_eq!(after["stage"], 1, "the coordinates");
    for key in &waiting {
        assert_eq!(entry(&after, key)["state"], "open", "{key} opens with Astronomie 1");
    }
    assert_eq!(entry(&after, "boerse")["state"], "hidden", "the exchange still waits");
}

#[laravel::test(app = test_instance)]
async fn the_admin_jumps_between_stages_and_it_is_logged(app: Application) {
    let seeded = seed(&app, "szenario-einstieg-start").await;
    let admin = account(&seeded, "admin").await;
    let player = account(&seeded, "spieler").await;
    app.get("/admin/stufen")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Stufen")
        .equals("floor", 0)
        .equals("stages.0.name", "Landung")
        .equals("stages.4.name", "Kolonien")
        .equals("stages.11.name", "Der Sturm");
    app.post("/admin/stufen")
        .acting_as(&admin)
        .form([("stufe", "4")])
        .await
        .assert_redirect_to("/admin/stufen");
    let jumped = menu(&app, &player).await;
    assert_eq!(jumped["stage"], 4, "the floor raises the stage of the round");
    assert_eq!(entry(&jumped, "boerse")["state"], "open");
    assert_eq!(entry(&jumped, "gilde")["state"], "open");
    app.get("/admin/protokoll")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .satisfies("lines", |lines: Vec<serde_json::Value>| {
            lines.iter().any(|line| {
                let text = |field: &str| line[field].as_str().unwrap_or_default().to_owned();
                line["role"] == "admin"
                    && (text("action").contains("stage") || text("subject").contains("stage"))
                    && text("detail").contains("0 → 4")
            })
        });
    app.post("/admin/stufen")
        .acting_as(&admin)
        .form([("stufe", "0")])
        .await
        .assert_redirect_to("/admin/stufen");
    assert_eq!(menu(&app, &player).await["stage"], 0, "back to the very beginning");
}

#[laravel::test(app = test_instance)]
async fn only_the_owner_jumps_and_only_to_a_stage_that_exists(app: Application) {
    let seeded = seed(&app, "szenario-einstieg-start").await;
    let admin = account(&seeded, "admin").await;
    let player = account(&seeded, "spieler").await;
    app.get("/admin/stufen").acting_as(&player).await.assert_forbidden();
    app.post("/admin/stufen")
        .acting_as(&player)
        .form([("stufe", "11")])
        .await
        .assert_forbidden();
    let _ = app
        .post("/admin/stufen")
        .acting_as(&admin)
        .form([("stufe", "12")])
        .await;
    app.get("/admin/stufen")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Stufen")
        .equals("floor", 0);
    assert_eq!(menu(&app, &player).await["stage"], 0);
}
