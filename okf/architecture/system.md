---
type: Architecture
title: System architecture of the game Nova Polis
description: The crates, the determinism of the rules, Laravel for Rust as the shell, Postgres, realtime, HA from 10 to 2,000 players and hosting (issue #94).
tags: [architecture, rust, laravel, ha, scale]
status: draft
generated: { by: "agent:claude", at: "2026-12-12T15:11:11Z" }
sources:
  - { id: nova-polis-94, resource: "https://github.com/nova-imperium-game/nova-polis/issues/94" }
---

# Decisions of the owner

* **[E]** The whole V3 study becomes the standalone game „Nova Polis“ in
  this repository; the study code is integrated or deleted (owner,
  2026-12-11, #94).
* **[E]** The server is Rust with Laravel for Rust
  (<https://laravel.com/rust/docs/installation>), kept although it is beta;
  rework after breaking changes is acceptable (owner, 2026-12-11, #94).
* **[E]** 10 to 2,000 players; the backend scales with HA techniques; a
  performant frontend (owner, 2026-12-11, #94).
* **[E]** The rules are a pure Rust crate without the framework; Postgres;
  the frontend is Inertia, React and TypeScript with a WebGL map (owner,
  2026-12-11, #94: the proposals were accepted with „Leg los“).

# Facts about Laravel for Rust (checked 2026-12-11)

* Crate `laravel-rust` 0.3.0 (MIT), on crates.io since 2026-11-29, beta:
  breaking changes before 1.0 are announced. Built on Axum and Tokio, needs
  Rust 1.99 (the workspace pins 1.100.1 in `rust-toolchain.toml`).
* Brings routing, sessions, auth, models and migrations (Postgres, MySQL,
  SQLite), queues (database, Redis, SQS), Reverb websockets, broadcasting,
  OpenTelemetry, testing helpers. The application skeleton is
  <https://github.com/laravel/rust>; `server/` was taken from it at commit
  `9d98610` (2026-12-10). Agent notes of the framework: `server/.agents/`.

# The crates **[V]**

| Crate | Folder | Role |
|---|---|---|
| `polis-config` | `crates/polis-config` | Every tunable number: `params.toml`, the typed `Param`, ranges, changes by game time ([Numbers](/architecture/config.md)) |
| `polis-core` | `crates/polis-core` | The rules: world, commands, events, game clock, seeded chance. Pure and deterministic |
| `polis-sim` | `crates/polis-sim` | Bots that play whole rounds against `polis-core`, and the KPIs ([Tests](/architecture/testing.md)) |
| `polis-arch` | `crates/polis-arch` | Architecture tests: crate boundaries and determinism |
| `polis-server` | `server` | Laravel for Rust: HTTP, Inertia pages, admin panel, audit, store, realtime |

* **[V]** Boundaries, checked by `crates/polis-arch/tests/boundaries.rs`:
  `polis-config` depends on serde and thiserror only; `polis-core` adds only
  `polis-config`; `polis-sim` plays against the rules only; only the server
  knows `laravel-rust`; nothing depends on the server. A breaking change of
  the beta framework touches `server/` only.
* **[V]** Determinism, checked by `crates/polis-arch/tests/determinism.rs`:
  no wall clock, no outside chance (`polis_core::rng`, SplitMix64), no
  floating point (whole numbers, fractions in per mille), no unordered maps,
  no IO in `polis-config` and `polis-core`. The same commands in the same
  order give the same events on every machine.

# Events as the source **[V]**

* Every change of the world is an event with its number, game time and
  the version of the settings it was computed with. The server appends the
  events in the same transaction as the command. The admin log of player
  actions, the round archive and the Runden-Rewind are read from them, as
  in nova-imperium (#235 there: statistics come from stored events).
* A snapshot of the world every N events (`ha.snapshot_events`) lets a node
  take over without replaying the whole round.

# HA and scale from 10 to 2,000 players **[V]**

* One world per round (one Ordal in the universe). Commands are serialized
  by the row lock of the round in Postgres and stored as a log; every node
  keeps the world in memory by version and rebuilds it from the latest
  snapshot and the log ([Load and high availability](/architecture/ha.md)).
* The **world leader** (`polis:leader`, two or more nodes) holds a lease in
  Postgres, writes a snapshot every N events and is replaced by a standby
  when its lease runs out. Commands are not forwarded to it.
* Web nodes are stateless (several behind a load balancer). Sockudo fans
  out the events over Redis pub/sub.
* Postgres with a streaming replica; Redis (or Valkey) with Sentinel.
* Measured, not assumed: the load run over the API with 2,000 players
  ([Load and high availability](/architecture/ha.md)).

# Hosting **[V]**

* One container image (`ghcr.io/nova-imperium-game/nova-polis`, the name of
  2026-12-09) for every node kind. Small rounds (10 to 50 players): Docker
  Compose on one host, no HA. Large rounds: Kubernetes with a Helm chart,
  CloudNativePG for Postgres and Redis Sentinel; Sockudo nodes on Redis for
  the websockets (`deploy/compose.yaml`). No image is built yet:
  that comes with the first playable system, and its release flow is decided
  then (owner, 2026-12-09: no image until there is game code to ship).

# Realtime **[V]**

* Websockets in the Pusher protocol for events to the browser: Sockudo in
  production and in the CI, `reverb:start` of the framework for local
  development ([Realtime](/architecture/realtime.md)); Inertia pages for
  menus and windows; the map draws with WebGL. The e2e test
  `e2e/realtime.spec.ts` holds the requirement.

# Risks **[U]**

* Laravel for Rust is 12 days old on crates.io; APIs may break. Mitigation:
  the rules and the simulation do not depend on it.
* The world leader and the load run are built and measured
  ([Load and high availability](/architecture/ha.md)); the HA of Postgres and
  Redis themselves is not yet tried.
