//! The cost check (okf/architecture/ha.md): how often a request copies the
//! whole world. A copy costs milliseconds at 2,000 players, and its count does
//! not depend on the speed of the runner, unlike the load run. The counts of
//! the requests of the load run, measured in the warm state, must equal
//! `ratchets/world-copies.txt`; that file may only shrink (scripts/ratchet.ts).
//! This binary holds one test only: the counter is global to the process.
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use app::game::world_copies;
use app::models::User;
use laravel::testing::prelude::*;
use std::collections::BTreeMap;

const LISTED: &str = include_str!("../../ratchets/world-copies.txt");

fn test_instance() -> Application {
    app::testing::configure()
        .with_envs([("POLIS_INSTANCE", "test"), ("POLIS_TEST_SEED", "true")])
        .create()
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

fn listed() -> BTreeMap<String, u64> {
    LISTED
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (request, count) = line.split_once(' ').expect("`<request> <count>`");
            (request.to_owned(), count.trim().parse().expect("a count"))
        })
        .collect()
}

#[laravel::test(app = test_instance)]
async fn the_requests_of_the_load_run_copy_the_world_no_more_than_listed(app: Application) {
    // As in tests/load-kpis.json: mines cost nothing, so every action builds.
    let numbers = json!({ "economy.mine_cost": 0, "economy.mine_cost_growth": 0, "economy.mine_slots": 1000 });
    let response = app
        .post("/api/test/seed")
        .json(json!({ "situation": "lastlauf", "players": 20, "numbers": numbers }))
        .await;
    response.assert_ok();
    let seeded = response.json();
    let player = account(&seeded, "s1").await;
    let other = account(&seeded, "s2").await;
    let mut measured = BTreeMap::new();
    for _ in 0..2 {
        let before = world_copies();
        app.get("/").acting_as(&player).await.assert_ok();
        measured.insert("read".to_owned(), world_copies() - before);
        let before = world_copies();
        app.post("/bauten")
            .acting_as(&other)
            .form([("building", "mine")])
            .await
            .assert_redirect_to("/");
        measured.insert("action".to_owned(), world_copies() - before);
    }
    assert_eq!(
        measured,
        listed(),
        "copies of the whole world per request (second, warm round) against ratchets/world-copies.txt"
    );
}
