//! Trade over HTTP: the scenario seeds of trade, their windows, an action of
//! a window and the coupling of trade with the stock of the worlds
//! (okf/features/trade-convoys-pirates.md).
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

async fn account(seeded: &serde_json::Value) -> User {
    let link = seeded["logins"]["spieler"].as_str().expect("a login link");
    let token = link.trim_start_matches("/anmelden/").to_owned();
    User::query()
        .filter(User::login_token.eq(token))
        .first()
        .await
        .expect("the store")
        .expect("the account")
}

async fn window(app: &Application, player: &User, key: &str) -> String {
    let response = app.get(format!("/fenster/{key}")).acting_as(player).await;
    response.assert_ok();
    response.text()
}

#[laravel::test(app = test_instance)]
async fn every_scenario_of_trade_seeds_its_situation(app: Application) {
    for (scenario, key, fact) in [
        ("boerse", "boerse", "Kaltmark gibt"),
        ("route-neu", "handel", "Risiko 70 %"),
        ("nachschub-automatisch", "verwalt", "kommt von"),
        ("nachschub", "nachschub:flotte:raub", "Versorgungsroute legen"),
        ("konvoi", "handel", "Frachtläufer"),
        ("route-gepluendert", "handel", "Aschenweg"),
        ("piraten", "handel", "Werkzeugzug"),
    ] {
        let seeded = seed(&app, &format!("szenario-{scenario}")).await;
        let player = account(&seeded).await;
        let shown = window(&app, &player, key).await;
        assert!(shown.contains(fact), "{scenario}: {fact} in {shown}");
    }
}

#[laravel::test(app = test_instance)]
async fn an_escort_from_the_window_cuts_the_loss_and_is_logged(app: Application) {
    let seeded = seed(&app, "szenario-route-gepluendert").await;
    let player = account(&seeded).await;
    let round = seeded["round"].as_i64().expect("a round");
    let world = app::game::load(round).await.expect("the round").world;
    let (id, _) = world
        .trade
        .routes
        .iter()
        .find(|(_, route)| route.name == "Aschenweg")
        .expect("the Aschenweg");
    let key = format!("route:{id}");
    app.post("/handeln")
        .acting_as(&player)
        .form([
            ("window", key.as_str()),
            ("name", "geleit"),
            ("argument", id.to_string().as_str()),
        ])
        .await
        .assert_redirect_to("/");
    let shown = window(&app, &player, &key).await;
    assert!(shown.contains("Ein Geleitschiff fliegt mit"), "{shown}");
    assert!(shown.contains("Geleit abziehen"), "{shown}");
    let world = app::game::load(round).await.expect("the round").world;
    assert!(world.trade.routes[id].escorted);
}

#[laravel::test(app = test_instance)]
async fn a_shipment_leaves_the_stock_of_its_world(app: Application) {
    let seeded = seed(&app, "szenario-boerse").await;
    let player = account(&seeded).await;
    let round = seeded["round"].as_i64().expect("a round");
    let before = app::game::load(round).await.expect("the round");
    let capital = before.world.players[&polis_core::PlayerId(1)]
        .capital
        .expect("a capital");
    let adamant = before
        .world
        .as_of(&before.settings, before.game_time())
        .universe
        .planets[&capital]
        .stock_of(polis_core::Good::Adamant);
    app.post("/handeln")
        .acting_as(&player)
        .form([
            ("window", "boerse"),
            ("name", "tauschen"),
            ("argument", "adamant:psikristall:2000"),
        ])
        .await
        .assert_redirect_to("/");
    let after = app::game::load(round).await.expect("the round");
    let stock = after.world.universe.planets[&capital].stock_of(polis_core::Good::Adamant);
    assert!(stock <= adamant - 2000 + adamant / 10, "{adamant} → {stock}");
    assert_eq!(after.world.trade.flights.len(), 1, "the freighters bring Psikristall");
}

#[laravel::test(app = test_instance)]
async fn a_pirate_area_on_the_map_names_the_threatened_route_and_takes_an_escort(app: Application) {
    let seeded = seed(&app, "szenario-piratengebiet").await;
    let player = account(&seeded).await;
    let round = seeded["round"].as_i64().expect("a round");
    let world = app::game::load(round).await.expect("the round").world;
    let (area, _) = world
        .trade
        .areas
        .iter()
        .find(|(_, area)| area.name == "Aschennest")
        .expect("the nest");
    let (route, _) = world
        .trade
        .routes
        .iter()
        .find(|(_, route)| route.name == "Aschenweg")
        .expect("the Aschenweg");
    let shown = app
        .get(format!("/fenster/auswahl?a=piraten:piraten-{area}"))
        .acting_as(&player)
        .await;
    shown.assert_ok();
    let text = shown.text();
    for fact in [
        "Bedroht Aschenweg",
        "70 % der Fracht",
        "sinkt von 70 auf 21 %",
        "12 Jäger",
        "Einfluss",
        "Geleit für „Aschenweg“ stellen",
    ] {
        assert!(text.contains(fact), "{fact} in {text}");
    }
    app.post("/handeln")
        .acting_as(&player)
        .form([
            ("window", "auswahl"),
            ("name", "geleit"),
            ("argument", route.to_string().as_str()),
        ])
        .await
        .assert_redirect_to("/");
    let world = app::game::load(round).await.expect("the round").world;
    assert!(world.trade.routes[route].escorted);
    let convoy = app
        .get(format!("/fenster/auswahl?a=konvoi:route-{route}"))
        .acting_as(&player)
        .await
        .text();
    assert!(convoy.contains("Route ansehen"), "{convoy}");
    let flow = app
        .get(format!("/fenster/auswahl?a=strom:strom-{route}"))
        .acting_as(&player)
        .await
        .text();
    assert!(flow.contains("je Fahrt"), "{flow}");
}
