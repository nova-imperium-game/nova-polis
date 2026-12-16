---
type: Architecture
title: Realtime - Sockudo as the websocket server
description: Which websocket server carries the push to the browsers in production (Sockudo), why, how it scales to 2,000 players with HA, and where Reverb of the framework is still used (issue #102).
tags: [architecture, realtime, websocket, sockudo, ha]
status: draft
generated: { by: "agent:claude", at: "2026-12-12T12:52:10Z" }
sources:
  - { id: nova-polis-102, resource: "https://github.com/nova-imperium-game/nova-polis/issues/102" }
---

# Decision of the owner

* **[E]** Production uses the Rust-compatible websocket server Sockudo, a
  Pusher-compatible server in Rust, hosted by ourselves (owner, 2026-12-12,
  #102: „Na dann nimm doch das Rust kompatible.“).

# Why a second server **[V]**

* `reverb:start` of Laravel for Rust is a development server: one process,
  all connections in memory, no scaling; the framework sends production to
  managed Reverb on Laravel Cloud. Nova Polis is hosted by ourselves.
* Sockudo speaks the same Pusher protocol, so the server publishes over the
  `reverb` broadcast connection of the framework unchanged
  (`BROADCAST_CONNECTION=reverb`, `REVERB_HOST`, `REVERB_PORT`, the three
  `REVERB_APP_*` values) and the browser connects with Laravel Echo as before.

# Checked on 2026-12-12 **[V]**

| Question | Finding |
|---|---|
| License | MIT (`LICENSE` of the crate `sockudo` 5.3.0) |
| Up to date | 5.3.0 of 2026-12-01 on crates.io; releases about monthly since 2025-05 (4.5 in June, 5.0 in August, 5.1 to 5.3 from October to December 2026); image `sockudo/sockudo` updated 2026-12-11 |
| Language | Rust (1.95), Tokio |
| Scale | adapters Redis, Redis Cluster, NATS (also Kafka, RabbitMQ and others): several nodes share channels; cache over Redis |
| HA test | two nodes on one Redis (`deploy/compose.yaml`): a browser on node B got the event published on node A |
| Game | all e2e tests green against Sockudo, the private channel of a round included |
| Not checked | contributors and issue handling on GitHub (the repository is outside the access of this session); load at 2,000 players (comes with the load run, KPIs `load-*`) |

# How it is wired **[V]**

* **Production and self hosting:** `deploy/compose.yaml` starts Postgres,
  Redis and two Sockudo nodes on one Redis (`ADAPTER_DRIVER=redis`); a load
  balancer in front of the nodes. For large rounds the same in Kubernetes,
  with Redis Sentinel or NATS as the adapter
  ([System architecture](/architecture/system.md), „Hosting“).
* **CI:** the e2e job runs Sockudo as a service container
  (`POLIS_SOCKET=sockudo`), so the tests check the server of production.
* **Local development:** without Docker the e2e tests and `npm run dev` keep
  `reverb:start` of the framework; `POLIS_SOCKET=sockudo` switches the tests
  to a running Sockudo on port 6001.
* The image is pinned by version and digest in the compose file and the CI;
  Renovate proposes updates.
