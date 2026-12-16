//! `polis:leader`: the process of a world leader (okf/architecture/ha.md).
//! It runs on two or more nodes; for every running round one of them holds
//! the lease and writes the snapshots, the others stand by and take over when
//! the lease runs out.

use std::collections::BTreeSet;

use laravel::console::{Console, command};
use laravel::task;
use laravel::time::SignedDuration;

use crate::game::leader;

/// Lead the running rounds: renew the lease, write snapshots, take over.
#[command("polis:leader")]
pub async fn lead(console: &mut Console) -> laravel::Result<()> {
    let node = leader::node_name();
    console.success(format!("Welt-Leader {node} läuft."));
    let mut leading = BTreeSet::new();
    loop {
        let wall = laravel::now().timestamp().as_millisecond();
        let (lines, pause) = Box::pin(leader::step_all(&node, wall, &mut leading)).await?;
        for line in lines {
            console.line(line);
        }
        task::sleep(SignedDuration::from_millis(pause)).await;
    }
}
