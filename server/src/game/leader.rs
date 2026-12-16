//! The world leader of a round (okf/architecture/ha.md): one node at a time
//! holds a lease on the round in `round_leaders`, renews it every step and
//! writes the snapshot of the world every N events (`ha.snapshot_events`).
//! When the lease runs out (`ha.lease_ms`, real time), a standby node takes
//! over with the next epoch; the takeover is logged. Correctness never hangs
//! on the leader: every node may apply commands under the row lock of the
//! round, so a lost leader only delays the next snapshot.

use std::collections::BTreeSet;

use laravel::db::{self, Transaction};
use polis_core::{GameMs, Param, Settings};

use super::{ENDED, audit, keep, peek, snapshot, world_of};

/// The role of the log entries the leader writes.
pub const ROLE_SYSTEM: &str = "system";

/// The outcome of one step of a node for one round.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lead {
    /// Whether this node leads the round after the step.
    pub leader: bool,
    /// The epoch of the lease: every takeover counts one up.
    pub epoch: i64,
    /// The node that holds the lease.
    pub node: String,
    /// The number of the last event of a snapshot written in this step.
    pub snapshot: Option<i64>,
    /// How long the node waits until its next step (`ha.step_ms`).
    pub step_ms: i64,
}

/// The name of this node: `POLIS_NODE`, otherwise host and process.
#[must_use]
pub fn node_name() -> String {
    std::env::var("POLIS_NODE").unwrap_or_else(|_| {
        let host = std::env::var("HOSTNAME").unwrap_or_else(|_| "knoten".to_owned());
        format!("{host}-{}", std::process::id())
    })
}

/// The ids of every round the game goes on in (running or closed).
///
/// # Errors
///
/// Fails when the store does.
pub async fn running_rounds() -> laravel::Result<Vec<i64>> {
    let ended = ENDED;
    let records = db::query!("SELECT id FROM rounds WHERE state <> {ended} ORDER BY id")
        .select()
        .await?;
    records.iter().map(|record| record.try_get("id")).collect()
}

/// One step of `node` for every running round. `leading` holds the rounds
/// this node led before and is updated; the answer is one German line per
/// change (lead taken, lead lost, snapshot written) and the pause until the
/// next step in ms.
///
/// # Errors
///
/// Fails when the store does.
pub async fn step_all(node: &str, wall: i64, leading: &mut BTreeSet<i64>) -> laravel::Result<(Vec<String>, i64)> {
    let mut lines = Vec::new();
    let mut pause = Settings::defaults().value(Param::HaStepMs, GameMs::default());
    for round in running_rounds().await? {
        let lead = Box::pin(step(round, node, wall)).await?;
        if lead.leader && leading.insert(round) {
            lines.push(format!("Runde {round}: Leader (Epoche {})", lead.epoch));
        }
        if !lead.leader && leading.remove(&round) {
            lines.push(format!("Runde {round}: Leader ist jetzt {}", lead.node));
        }
        if let Some(last_event) = lead.snapshot {
            lines.push(format!("Runde {round}: Schnappschuss bis Ereignis {last_event}"));
        }
        pause = pause.min(lead.step_ms);
    }
    Ok((lines, pause))
}

/// One step of `node` for a round at the wall time `wall` (ms since the Unix
/// epoch): take or renew the lease, and as the leader write a snapshot when
/// at least `ha.snapshot_events` events came after the last one.
///
/// # Errors
///
/// Fails when the store does.
pub async fn step(round_id: i64, node: &str, wall: i64) -> laravel::Result<Lead> {
    // boxed: the round holds the whole world, which makes the future large
    let (lead, kept) = Box::pin(db::transaction(async |transaction| {
        let head = peek(transaction, round_id).await?;
        let lease = head.value(Param::HaLeaseMs);
        let mut lead = claim(transaction, round_id, node, wall, lease).await?;
        lead.step_ms = head.value(Param::HaStepMs);
        if !lead.leader || head.last_event - head.snapshot_seq < head.value(Param::HaSnapshotEvents) {
            return Ok((lead, None));
        }
        let mut round = head;
        round.world = world_of(transaction, &round).await?;
        snapshot(transaction, &round).await?;
        round.snapshot_version = round.version;
        round.snapshot_seq = round.last_event;
        lead.snapshot = Some(round.last_event);
        Ok((lead, Some(round)))
    }))
    .await?;
    if let Some(round) = kept {
        keep(&round.world_key, round.version, &round.world);
    }
    Ok(lead)
}

async fn claim(
    transaction: &mut Transaction<'_>,
    round_id: i64,
    node: &str,
    wall: i64,
    lease: i64,
) -> laravel::Result<Lead> {
    let expires = wall + lease;
    let holder = db::query!(
        transaction,
        "SELECT node, epoch, expires_ms FROM round_leaders WHERE round_id = {round_id} FOR UPDATE"
    )
    .select_one()
    .await?;
    let Some(holder) = holder else {
        let epoch = 1;
        db::query!(
            transaction,
            "INSERT INTO round_leaders (round_id, node, epoch, expires_ms, updated_at)
             VALUES ({round_id}, {node}, {epoch}, {expires}, now())"
        )
        .insert()
        .await?;
        takeover(transaction, round_id, node, epoch).await?;
        return Ok(Lead {
            leader: true,
            epoch,
            node: node.to_owned(),
            snapshot: None,
            step_ms: 0,
        });
    };
    let current: String = holder.try_get("node")?;
    let epoch: i64 = holder.try_get("epoch")?;
    let until: i64 = holder.try_get("expires_ms")?;
    if current != node && until >= wall {
        return Ok(Lead {
            leader: false,
            epoch,
            node: current,
            snapshot: None,
            step_ms: 0,
        });
    }
    let epoch = if current == node { epoch } else { epoch + 1 };
    db::query!(
        transaction,
        "UPDATE round_leaders SET node = {node}, epoch = {epoch}, expires_ms = {expires}, updated_at = now()
         WHERE round_id = {round_id}"
    )
    .update()
    .await?;
    if current != node {
        takeover(transaction, round_id, node, epoch).await?;
    }
    Ok(Lead {
        leader: true,
        epoch,
        node: node.to_owned(),
        snapshot: None,
        step_ms: 0,
    })
}

async fn takeover(transaction: &mut Transaction<'_>, round_id: i64, node: &str, epoch: i64) -> laravel::Result<()> {
    let detail = format!("Epoche {epoch}");
    audit::record_system(transaction, round_id, node, "world.leader", "Welt-Leader", &detail).await
}
