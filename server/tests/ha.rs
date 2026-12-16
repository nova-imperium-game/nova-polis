//! High availability (okf/architecture/ha.md): commands append to a log
//! instead of rewriting the world, the world leader writes a snapshot every
//! N events, a node without the world in memory rebuilds it from snapshot and
//! log, and a standby takes over when the lease of the leader runs out.
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use app::game::{self, leader};
use laravel::db;
use laravel::testing::prelude::*;
use polis_core::{Building, Command, Param, PlayerId};

fn test_instance() -> Application {
    app::testing::configure()
        .with_envs([("POLIS_INSTANCE", "test"), ("POLIS_TEST_SEED", "true")])
        .create()
}

/// A round with one player whose mines cost nothing, a snapshot every
/// `every` events and the lease of `lease` ms.
async fn round(app: &Application, every: i64, lease: i64) -> i64 {
    let numbers: serde_json::Map<String, serde_json::Value> = [
        (Param::HaSnapshotEvents, every),
        (Param::HaLeaseMs, lease),
        (Param::EconomyMineCost, 0),
        (Param::EconomyMineCostGrowth, 0),
    ]
    .into_iter()
    .map(|(param, value)| (param.to_string(), json!(value)))
    .collect();
    let response = app
        .post("/api/test/seed")
        .json(json!({ "situation": "laufende-runde", "numbers": numbers }))
        .await;
    response.assert_ok();
    response.json()["round"].as_i64().expect("a round")
}

async fn build(round: i64, times: usize) {
    for _ in 0..times {
        let command = Command::Build {
            player: PlayerId(1),
            building: Building::Mine,
        };
        game::play(round, command).await.expect("the store").expect("a mine");
    }
}

async fn stored(round: i64) -> (i64, i64, i64, i64) {
    let record = db::query!("SELECT version, seq, snapshot_version, snapshot_seq FROM rounds WHERE id = {round}")
        .select_one()
        .await
        .expect("the store")
        .expect("the round");
    (
        record.try_get("version").expect("version"),
        record.try_get("seq").expect("seq"),
        record.try_get("snapshot_version").expect("snapshot_version"),
        record.try_get("snapshot_seq").expect("snapshot_seq"),
    )
}

#[laravel::test(app = test_instance)]
async fn the_leader_writes_a_snapshot_every_n_events(app: Application) {
    let round = round(&app, 3, 5_000).await;
    let (_, joined, _, at_start) = stored(round).await;
    assert_eq!(
        (joined, at_start),
        (2, 0),
        "the join (seat and realm) is logged, not snapshotted"
    );
    build(round, 2).await;
    let lead = leader::step(round, "knoten-a", 0).await.expect("the store");
    assert!(lead.leader);
    assert_eq!(lead.snapshot, Some(4), "four events since the start");
    build(round, 2).await;
    let lead = leader::step(round, "knoten-a", 1).await.expect("the store");
    assert_eq!(lead.snapshot, None, "two events are fewer than three");
    let (version, seq, snapshot_version, snapshot_seq) = stored(round).await;
    assert_eq!((version, seq, snapshot_version, snapshot_seq), (5, 6, 3, 4));
}

#[laravel::test(app = test_instance)]
async fn a_fresh_node_rebuilds_the_world_from_snapshot_and_log(app: Application) {
    let round = round(&app, 2, 5_000).await;
    build(round, 3).await;
    leader::step(round, "knoten-a", 0).await.expect("the store");
    build(round, 1).await;
    let held = game::load(round).await.expect("the store").world;
    assert_eq!(held.players[&PlayerId(1)].home.mines, 4);
    game::forget_worlds();
    let rebuilt = game::load(round).await.expect("the store").world;
    assert_eq!(rebuilt, held);
}

#[laravel::test(app = test_instance)]
async fn a_standby_takes_over_when_the_lease_runs_out(app: Application) {
    let lease = 5_000;
    let round = round(&app, 100, lease).await;
    let first = leader::step(round, "knoten-a", 0).await.expect("the store");
    assert_eq!((first.leader, first.epoch), (true, 1));
    let standby = leader::step(round, "knoten-b", lease).await.expect("the store");
    assert!(!standby.leader, "the lease holds to its last ms");
    assert_eq!(standby.node, "knoten-a");
    let renewed = leader::step(round, "knoten-a", 1_000).await.expect("the store");
    assert_eq!((renewed.leader, renewed.epoch), (true, 1));
    let still = leader::step(round, "knoten-b", lease + 1).await.expect("the store");
    assert!(!still.leader, "a renewed lease holds longer");
    let taken = leader::step(round, "knoten-b", 1_000 + lease + 1)
        .await
        .expect("the store");
    assert_eq!((taken.leader, taken.epoch), (true, 2));
    let old = leader::step(round, "knoten-a", 1_000 + lease + 2)
        .await
        .expect("the store");
    assert!(!old.leader, "the old leader stands by");
    assert_eq!(old.node, "knoten-b");
    let logged = db::query!(
        "SELECT actor, detail FROM audit_entries WHERE round_id = {round} AND action = 'world.leader' ORDER BY id"
    )
    .select()
    .await
    .expect("the store");
    let entries: Vec<(String, String)> = logged
        .iter()
        .map(|entry| {
            (
                entry.try_get("actor").expect("actor"),
                entry.try_get("detail").expect("detail"),
            )
        })
        .collect();
    assert_eq!(
        entries,
        [
            ("knoten-a".to_owned(), "Epoche 1".to_owned()),
            ("knoten-b".to_owned(), "Epoche 2".to_owned())
        ]
    );
}

#[laravel::test(app = test_instance)]
async fn the_running_rounds_are_led(app: Application) {
    let round = round(&app, 100, 5_000).await;
    assert!(leader::running_rounds().await.expect("the store").contains(&round));
    assert_ne!(leader::node_name(), "");
}

#[laravel::test(app = test_instance)]
async fn the_load_run_seeds_many_seated_players(app: Application) {
    let response = app
        .post("/api/test/seed")
        .json(json!({ "situation": "lastlauf", "players": 3, "numbers": { "economy.mine_slots": 50 } }))
        .await;
    response.assert_ok();
    let seeded = response.json();
    let round = seeded["round"].as_i64().expect("a round");
    for seat in ["s1", "s2", "s3"] {
        assert!(seeded["logins"][seat].as_str().is_some(), "a login for {seat}");
    }
    let held = game::load(round).await.expect("the store");
    assert_eq!(held.world.players.len(), 3);
    assert_eq!(held.value(Param::EconomyMineSlots), 50);
}

#[laravel::test(app = test_instance)]
async fn a_node_steps_through_every_running_round(app: Application) {
    let round = round(&app, 1, 5_000).await;
    let mut leading = std::collections::BTreeSet::new();
    let (lines, pause) = Box::pin(leader::step_all("knoten-c", 0, &mut leading))
        .await
        .expect("the store");
    assert!(leading.contains(&round));
    assert!(
        lines.contains(&format!("Runde {round}: Leader (Epoche 1)")),
        "{lines:?}"
    );
    assert!(
        lines.contains(&format!("Runde {round}: Schnappschuss bis Ereignis 2")),
        "{lines:?}"
    );
    assert_eq!(pause, Param::HaStepMs.spec().default);
    let mut of_d = std::collections::BTreeSet::new();
    Box::pin(leader::step_all("knoten-d", 10_000, &mut of_d))
        .await
        .expect("the store");
    assert!(of_d.contains(&round), "the lease of knoten-c ran out");
    let (lines, _) = Box::pin(leader::step_all("knoten-c", 10_001, &mut leading))
        .await
        .expect("the store");
    assert!(!leading.contains(&round));
    assert!(
        lines.contains(&format!("Runde {round}: Leader ist jetzt knoten-d")),
        "{lines:?}"
    );
}

#[laravel::test(app = test_instance)]
async fn a_node_behind_replays_only_the_commands_it_missed(app: Application) {
    let round = round(&app, 1_000, 5_000).await;
    build(round, 1).await;
    let older = game::load(round).await.expect("the store");
    build(round, 2).await;
    let current = game::load(round).await.expect("the store").world;
    game::forget_worlds();
    game::keep(&older.world_key, older.version, &older.world);
    let caught_up = game::load(round).await.expect("the store");
    assert_eq!(caught_up.version, older.version + 2);
    assert_eq!(caught_up.world, current);
    assert_eq!(caught_up.world.players[&PlayerId(1)].home.mines, 3);
}

#[laravel::test(app = test_instance)]
async fn a_closed_round_survives_a_fresh_node(app: Application) {
    let response = app
        .post("/api/test/seed")
        .json(json!({ "situation": "runde-beendet" }))
        .await;
    response.assert_ok();
    let round = response.json()["round"].as_i64().expect("a round");
    let held = game::load(round).await.expect("the store").world;
    game::forget_worlds();
    assert_eq!(game::load(round).await.expect("the store").world, held);
    assert!(
        leader::running_rounds().await.expect("the store").contains(&round),
        "a closed round is still led"
    );
}
