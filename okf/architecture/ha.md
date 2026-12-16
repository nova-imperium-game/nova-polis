---
type: Architecture
title: Load and high availability
description: How a round survives the loss of a node and carries 2,000 players - the command log instead of a world write per command, snapshots every N events, the world leader with lease and failover, the load run over the API and its measured values (issue A4).
tags: [architecture, ha, scale, load, snapshot, leader, failover]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T02:51:01Z" }
sources:
  - { id: nova-polis-94, resource: "https://github.com/nova-imperium-game/nova-polis/issues/94" }
  - { id: nova-polis-146, resource: "https://github.com/nova-imperium-game/nova-polis/issues/146" }
  - { id: nova-polis-119, resource: "https://github.com/nova-imperium-game/nova-polis/issues/119" }
  - { id: nova-polis-123, resource: "https://github.com/nova-imperium-game/nova-polis/issues/123" }
---

# Decisions of the owner

* **[E]** 10 to 2,000 players; the backend scales with HA techniques
  (owner, 2026-12-11, #94).
* **[E]** Every number in the admin panel, also during a running round
  (owner, 2026-12-11, #94); here: the snapshot interval and the lease.

# The store of a round **[V]**

* **A command writes the log, not the world.** An accepted command is
  stored in `round_commands` (version, game time, version of the settings,
  the command as JSON) together with its events in `game_events`; `rounds`
  only gets the new `version` and `seq`. Before this, every command wrote the
  whole world (about 0.4 MB of JSON at 2,000 players).
* **Every node holds the world in memory**, keyed by the version of the
  round. A command locks the record of the round (`FOR UPDATE`, without the
  world column), takes the world from memory when the version matches and
  otherwise rebuilds it: the snapshot in `round_snapshots` (older rounds:
  `rounds.world`) plus every command
  after it, each applied with the settings of its own version
  (`Settings::until_version`), so a change of a number made later at the same
  game time (paused clock) does not alter the replay. The rules are
  deterministic (`polis-arch/tests/determinism.rs`), so the replay gives the
  same world.
* **Snapshot every N events.** `ha.snapshot_events` (default 200) in the
  admin panel. The world leader writes it, not the command, so no player
  waits for the big write. A rebuild replays at most N commands plus what
  came while no leader was alive.
* **The snapshot holds no lock of the round** (2026-12-15, B6 follow-up,
  issue #123). The leader builds the world of the version it read without
  locking (cache plus catch-up), writes it to its own table
  `round_snapshots` (one row per round, only ever a newer version) and only
  then moves `rounds.snapshot_version`/`snapshot_seq`, a write of
  milliseconds. Before, it locked the round and wrote the 2 MB world into
  `rounds.world`: about 130 ms under the lock every one to two seconds, and
  every action queued behind it (realistic load run: actions p95 294 ms,
  after 31 ms).
* Admin changes of the clock and the numbers write clock and settings only.
* The close of a round (`World::close`) and a seed that edits the world
  outside the rules (test data,
  `Seed::edit`) calls `game::replace_world`: a new snapshot under a new
  `world_key`, so no node keeps or catches up its old world.

# The world leader **[V]**

* `polis-server polis:leader` runs on two or more nodes. For every running
  round one node holds a lease in `round_leaders` (node, epoch, expiry):
  every `ha.step_ms` (default 1,000 ms) it renews the lease for
  `ha.lease_ms` (default 5,000 ms, real time) and writes the snapshot when it
  is due.
* When the lease runs out, the next standby takes it with the epoch one
  higher. Every takeover is an entry of the Protokoll (role `system`,
  action `world.leader`, detail „Epoche n“).
* Correctness never depends on the leader: commands are serialized by the
  row lock of the round in Postgres, on any web node. A dead leader only
  delays the next snapshot. That is why commands are not forwarded to the
  leader (the earlier plan of a Redis stream as command bus): the row lock
  is simpler, measured fast enough (below) and has no second failure mode.
* The lease uses the wall clock of the nodes, as the game clock already
  does; the nodes need NTP.

# Web nodes **[V]**

* Stateless: sessions in the store, the world cache only an optimisation.
  Any web node answers any request; a load balancer needs no stickiness.
  Interleaved writes on several nodes cost only the replay of the commands
  a node missed. The first version rebuilt from the snapshot on every miss:
  that gave p95 431 ms in one CI run and 8 ms in another, so the catch-up
  is part of the design, not an option.
* The cache holds each world behind an `Arc`: the lock is held only to
  take a handle, never to copy a world (a copy of 2,000 home worlds costs
  milliseconds and serialised every request of a node). The game page
  computes the world of its moment once (`Round::pinned`) and every view and
  notice shares it (`Round::world_now` returns `Arc<World>`); before, each
  of the six notice sources copied and advanced the world again. Measured
  with 2 cores (2026-12-14, B4 #119): read p95 23 s before, 1.0 s after.

# The load run **[V]**

* `node scripts/load.ts target/release/polis-server` (CI job „Load run and
  failover“, limits in `tests/load-kpis.json`): two web nodes of the
  release build, Sockudo, two world leaders; seeds a round with 2,000
  players (`POST /api/test/seed` situation `lastlauf`), a realistic round
  **[V]** (2026-12-15, issue #123): every player has a mission open from the
  start (`missions.eis_offer_ms` 0) and half of them are in guilds of 20
  (`run.guild_members`, `run.guild_size`); logs every player
  in, then for 60 s fires 100 actions/s (build a mine) and 20 reads/s of
  the game page over both nodes at random, after 5 s warm-up. After 30 s it
  kills the first leader. It does all this three times (`run.runs`) and
  judges the median run of each KPI; errors count in every run **[V]**
  (2026-12-13). One run alone swung on the shared CI runners: the same code
  gave p95 137 ms and 749 ms for the actions, and a local first run after
  starting Postgres 2,210 ms against 86 and 57 ms for the next two. The
  limits stay.

| KPI | Limit | Measured 2026-12-12 (load tool and nodes on 2 cores) |
|---|---|---|
| `load:tick` p95 of the game page (settles every tick of the 2,000 home worlds) | 100 ms | 7 ms over 1,200 reads |
| `load:actions` p95 of the actions, no error | 200 ms | 9 ms over 6,000 actions, 0 errors |
| `load:failover` the standby leads after the leader died | 4,000 ms (lease + 2 steps) | 3,139 ms |

Realistic round, 2026-12-15 (4 local cores, median of 3 runs): tick
p95 34 ms, actions p95 31 ms, failover 3,455 ms. On the way there: the
mission journals of all players doubled the cost of a world copy (1.6 to
3.5 ms at 2,000 players); they are now shared between copies
(`Arc<Journal>`, copied on write), which took the tick p95 from 1,947 to
130 ms; the snapshot without a lock (above) did the rest.

* 100 actions/s is about three actions a minute for each of 2,000
  players, the upper end of the estimate in
  [System architecture](/architecture/system.md).
* In the CI the data of Postgres lies in memory (tmpfs) **[V]**: with
  data on the runner's disk a synced write stalled now and then for up to
  156 ms (iowait up to 20 %); every action commits while it holds the
  round, so the run piled up to seconds of p95 although the processors were
  only 35 to 57 % busy (2026-12-15, 12 runs side by side, issue #146). With
  tmpfs no such pile-up in 6 of 6 runs. The job names the runner's processor:
  the p95 differs by type (Xeon 6975P about 35 ms, EPYC 9V74 about 50 ms,
  EPYC 7763 80 to 111 ms for the same code).

# Open **[U]**

* Postgres and Redis themselves are single in the CI; their HA (streaming
  replica with CloudNativePG, Redis Sentinel) comes with the Helm chart and
  the first image.
* The headroom above 100 actions/s and the size of the world beyond the
  first slice (more systems make the world and the replay bigger) are to be
  measured again by every system thread.
* The p95 of the load run depends on the processor of the runner: on
  2026-12-15 with tmpfs the same code took 80 to 111 ms on one EPYC 7763,
  540 to 1,437 ms on another and 43 ms on an EPYC 9V45. The cost check
  `server/tests/costs.rs` counts the copies of the whole world per request
  instead (20 players, warm): game page 7 before #132, 9 after it, 7 with
  #148, 8 with #127 (the trade window read the world once more, like every
  window), 2 with #119 (`Round::pinned`: one copy out of memory, one world of
  now shared by all windows); an action 2. The count is the same on every runner, so a rise is
  red at once (`ratchets/world-copies.txt`,
  [Code checks](/ops/code-checks.md)).
* The cost check **[V]** (`scripts/cost.ts`, budget in
  `tests/cost-budget.json`, red list id `cost:mix`, in the job „Load run and
  failover“): a second web node runs under callgrind and counts the
  instructions of 10 game pages and 10 actions of the load run's round
  (2,000 players), after two warm requests of each. Two runs of the same
  binary differed by 0.02 %. The KPI is the mix of the load run:
  20 reads/s × instructions per game page + 100 actions/s × instructions
  per action. Derivation of the budget (2026-12-15):

  | Code | per game page | per action | mix per s | tick p95 on EPYC 7763 |
  |---|---|---|---|---|
  | #127 (754cbef) | 358 M | 16.4 M | 8,806 M | 101 ms (queue run, limit 100) |
  | main 2b8df78 | 335 M | 15.5 M | 8,247 M | — |
  | main after #148 | 299 M | 15.6 M | 7,535 M | — |
  | with #153 (map) | 179 M | 16.9 M | 5,269 M | — |

  #127 sat at the limit of the tick on the slowest runner measured, so the
  mix at the limit is 8,806 M × 100 / 101 = 8,719 M/s; less 5 % for the
  spread of runners of that class the budget is **8,283 M/s**. It assumes
  the p95 scales with the mix near the limit and leaves out the leader and
  Postgres. #127 is red against it, main after #148 green.
* The load run in the CI measures no disk: how long a commit under the
  lock of the round may take on the disk of production is to be measured
  with the first image.
* The command log grows for the whole round; pruning before the oldest
  snapshot that is kept is not built.
