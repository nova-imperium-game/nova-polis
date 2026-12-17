---
type: Architecture
title: Every number in the admin panel
description: The registry of all tunable numbers (params/), changes during a running round from now on, audit with before and after, and the ratchet against magic numbers (issue #94).
tags: [architecture, config, admin, audit]
status: draft
generated: { by: "agent:claude", at: "2026-12-17T17:40:00Z" }
sources:
  - { id: nova-polis-173, resource: "https://github.com/nova-imperium-game/nova-polis/issues/173" }
  - { id: nova-polis-94, resource: "https://github.com/nova-imperium-game/nova-polis/issues/94" }
---

# Decisions of the owner

* **[E]** Every number and magic number is configurable in the admin panel
  (owner, 2026-12-11, #94).
* **[E]** Numbers can be changed during a running round (owner, 2026-12-11,
  #94).
* **[E]** The admin panel logs everything, shows the actions of the players
  and lists the admin actions clearly, as in nova-imperium (owner,
  2026-12-11, #94).
* **[E]** A change applies from now on, never backwards; every number is
  versioned by game time; the audit holds before and after (owner,
  2026-12-11, #94: proposal accepted).

# How it is built **[V]**

* `crates/polis-config/params/<group>.toml` holds every number with label
  (German), system, unit, range, default and `live`; one file per group
  (`trade.toml` holds `trade.*`), so systems built in parallel touch no
  common file (#173). `build.rs` makes the typed
  `Param` enum from it, so a missing key does not compile.
* `Settings::change(param, value, from, round_running)` refuses a value
  outside the range, a number with `live = false` during a round („nur
  zwischen zwei Runden“) and a change before the last change of the same
  number. The `Change` carries before, value, from and the version.
* Every event names the settings version it was computed with, so a replay
  takes the numbers of its time.
* Magic numbers: `scripts/ratchet.ts` counts numeric literals other than 0
  and 1 in production code of the rules, the simulation, the server and the
  frontend (`ratchets/magic-numbers.txt`, empty today, so it is a hard rule).
  Constants fixed from outside (an algorithm, a unit, an HTTP status) are on
  `ratchets/magic-number-allow.txt`.
* The admin panel is built with the first slice (#100): the tab „Zahlen“
  lists every number with its range and changes a live number from the game
  time now on; the tab „Protokoll“ shows admin actions with before and after
  and the actions of players; only accounts with the role `admin` get in,
  every other account gets 403 ([The first vertical slice](/architecture/first-slice.md)).
