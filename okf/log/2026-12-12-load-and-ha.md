---
type: log-entry
x-polis-date: 2026-12-12T14:30:00Z
x-polis-kind: Decision
x-polis-issues: [110]
---

Load and high availability are built (issue #110): a command writes a log instead of the whole world, the world leader (`polis:leader`) writes a snapshot every N events (`ha.snapshot_events`) and a standby takes over when its lease runs out (`ha.lease_ms`, `ha.step_ms`, all in the admin panel). The load run over the API with 2,000 players on two web nodes measured p95 9 ms for actions, 7 ms for the game page and a takeover after 3.1 s; a node that missed commands of another node replays only those. See [Load and high availability](/architecture/ha.md).
