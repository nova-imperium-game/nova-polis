---
type: Architecture
title: The first vertical slice
description: The foundation every system builds on - game clock, home world with ore per tick, building a mine, numbers live in the admin panel, the log, Postgres and the websocket push; how it is built and what is left open (issue #100).
tags: [architecture, slice, clock, economy, admin, audit, realtime]
status: draft
generated: { by: "agent:claude", at: "2026-12-12T15:11:11Z" }
sources:
  - { id: nova-polis-100, resource: "https://github.com/nova-imperium-game/nova-polis/issues/100" }
  - { id: nova-polis-102, resource: "https://github.com/nova-imperium-game/nova-polis/issues/102" }
  - { id: nova-polis-169, resource: "https://github.com/nova-imperium-game/nova-polis/issues/169" }
---

# Decision of the owner

* **[E]** The first slice is chosen so that the other systems can be built
  on it in parallel; the owner left the cut to Claude (owner, 2026-12-12,
  #100).

# The cut **[V]**

Not a feature but the foundation every system needs, through all layers:

| Part | Where | Tests |
|---|---|---|
| Game clock: pause, resume, fast-forward on demo and test, never back | `polis_core::clock`, `server/src/game/clock.rs`, `/admin/uhr` | `e2e/clock.spec.ts` |
| Home world with ore per tick of the game clock | `polis_core::economy`, `World::advance` | `e2e/game.spec.ts` |
| One player action: build a mine | `Command::Build`, `POST /bauten` | `e2e/game.spec.ts`, `server/tests/slice.rs` |
| Every number live in the admin panel, from now on, before and after | `/admin/zahlen`, `server/src/game/numbers.rs` | `e2e/admin.spec.ts` |
| The log of admin and player actions, every admin read included | `/admin/protokoll`, `server/src/game/audit.rs` | `e2e/admin.spec.ts` |
| Postgres: rounds, events, audit | `server/database/migrations/2026_12_12_000000_create_game_tables.rs` | `server/tests/slice.rs` |
| Push to the browser | Reverb, private channel `round.{id}`, event `RoundChanged` | `e2e/realtime.spec.ts` |

# How it is built **[V]**

* **Ticks without a scheduler.** Production is no event and needs no
  background job: `World::advance(settings, until)` lets every whole tick
  that ends by `until` yield, in closed form per stretch of unchanged
  numbers, so a fast-forward of a year costs as much as a second. A tick
  takes the numbers valid at its start; the ticks keep the grid of the
  round (0, tick, 2·tick, …) until the tick length changes.
* **One row per round.** `rounds` holds clock, world and settings as JSON.
  A command locks the row (`FOR UPDATE`), settles the world to the game time
  now, applies the rules and appends its events to `game_events` in the same
  transaction. Web nodes stay stateless; this is the simple form of the
  single writer of [System architecture](/architecture/system.md) until the
  world leader is built.
* **Accounts belong to a round.** `users` got `role` (`admin` or
  `spieler`), `round_id`, `seat`, `invited_name` and `login_token`. The admin
  panel shows the admin's own round, so parallel e2e tests do not touch each
  other. A login link (`/anmelden/{token}`) signs an account in; an account
  invited under a name takes its seat on the first visit.
* **Numbers.** New numbers in `params.toml`: `economy.*` (start ore, base
  output, output per mine, cost of the first mine, extra cost per mine,
  slots), `round.name_max_chars`, `game.feed_rows`, `admin.log_rows`. The
  values are first guesses; the simulation lets 20 bots fill their slots.
* **Log.** `audit_entries` keeps every admin action (`settings.change`,
  `clock.pause`, `clock.resume`, `clock.advance`) and every page an admin
  opens (`admin.read`); the actions of players are read from `game_events`.
  The Protokoll shows both, newest first; the read of the Protokoll itself
  shows up from the next visit on.
* **Push.** After the commit the server broadcasts `RoundChanged` on the
  private channel of the round (Reverb, `immediately`, so no queue worker is
  needed). The page reloads only the props that change, and once more when
  the channel opens, so nothing is lost while it connects. Where the browser
  finds the websocket server is shared at runtime (`realtime`), not baked
  into the build.
* **Test data.** `POST /api/test/seed` exists only with
  `POLIS_INSTANCE=test` or `demo` and `POLIS_TEST_SEED=true`; the numbers a
  situation changes come from the test (`e2e/support.ts`), not from server
  code.

# Decided after the slice **[V]**

The owner left these to Claude (owner, 2026-12-12, #102: „Mach die
Entscheidungen. So das du den Durchstich schaffst.“).

* **Accounts.** A player gets an account by invitation: the admin enters a
  name in the tab „Einladungen“ (`/admin/einladungen`), the panel shows the
  login link, the admin hands it over; the first visit takes the seat under
  that name. Every invitation is logged (`account.invite`). The first admin
  of a round comes from the console: `polis-server polis:start <name>`
  starts a round and prints the admin's login link. No passwords and no
  self sign-up in the slice; sign-up comes with the first open round.
  Replaced 2026-12-16 by email, password, invitation by mail and the second
  factor ([Accounts, login and the second factor](/architecture/accounts.md),
  #169); the login link stays for the test seeds only.
* **Websocket server.** Sockudo ([Realtime](/architecture/realtime.md)).
* **Starting values.** The `economy.*` defaults stay as they are: 200 ore
  at the start, 2 ore per tick without a mine, 3 more per mine, the first
  mine for 100 ore, every further one 50 more, 10 slots. They are live
  numbers; the system thread of the economy sets them with the KPIs of the
  simulation once the rules know points.

# Open **[U]**

* Snapshot every N events and the world leader with failover are built
  since A4 ([Load and high availability](/architecture/ha.md)); a command no
  longer writes the whole world.
* A shown tick length changes with the next tick, not at once: the tick in
  progress keeps its numbers.
