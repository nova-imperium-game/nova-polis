---
type: Architecture
title: Round end, Runden-Rewind and game time
description: What Nova Polis takes over from nova-imperium - closing a round, the round archive, the Runden-Rewind and the game clock that can be paused (issue #94).
tags: [architecture, round, clock, rewind]
status: draft
generated: { by: "agent:claude", at: "2026-12-12T14:47:42Z" }
sources:
  - { id: nova-polis-94, resource: "https://github.com/nova-imperium-game/nova-polis/issues/94" }
---

# Decision of the owner

* **[E]** How rounds are ended, the rewind and how the game time is computed
  follow nova-imperium (owner, 2026-12-11, #94).

# What that means, read from nova-imperium **[V]**

Sources: `okf/features/game-clock.md` and `okf/features/round-archive.md` of
nova-imperium (commit `9e1e1d2`).

* **Game time:** two clocks, the game clock (production, flights, rounds)
  and the wall clock (sessions, audit, mail). The operator pauses and
  resumes the game clock everywhere and fast-forwards it on demo and test
  instances only; players can act while it stands, at the frozen time.
  **No rewind of the time.** Built as `polis_core::clock::GameClock`
  (`pause`, `resume`, `advance`, `game_time`); the longest jump is the number
  `clock.advance_max_ms`.
* **Round end:** the admin's „Runde abschließen“ archives the round; the
  game goes on in it until „Neue Runde“, which closes the old round
  automatically so nothing is lost. An incomplete event history blocks the
  destructive reset.
* **Runden-Rewind:** the personal story cards of a finished round, derived
  from the events on read, only for players who took part, never for the
  running round.
* The clock is built into the admin panel (`/admin/uhr`, #100); green:
  `e2e/clock.spec.ts`. Round end and Rewind are built (#104), see below;
  green: `e2e/round.spec.ts`, `server/tests/rounds.rs`.

# Rewind

* **[E]** The rewind is the Runden-Rewind of nova-imperium, the cards of a
  finished round; not a rewind of the world to an earlier state (owner,
  2026-12-12, #94).

# Built (#104) **[V]**

The owner left the details to Claude (build plan of 2026-12-12, A3).

* **A line of rounds.** `rounds` got `realm_id` (the first round of the
  line), `number` (1, 2, …) and `closed_ms`. The states are `running`,
  `closed` (after „Runde abschließen“: archived, the game goes on in it) and
  `ended` (after „Neue Runde“). Both archived states read „abgeschlossen“.
* **„Runde abschließen“** (`/admin/runden`, with „Abschließen bestätigen“)
  settles the world to the game time now and appends, in the transaction of
  the close, one event `Standing` per player (ore and mines at the cutoff) and
  one `Closed` (participants); it writes `round_participants` (round, account,
  seat, name). A second close is refused. Logged as `round.close`.
* **„Neue Runde“** (with „Neue Runde bestätigen“) closes the old round first
  when it still runs, starts round n+1 of the same line with the numbers as
  they stand at that moment (`Settings::carried`: one change at 0 per number
  that differs from its default), marks the old round `ended` and moves every
  account of the old round over without a seat (an invited account takes its
  seat again with its link). Logged as `round.close`, `round.new` (old round)
  and `round.start` (new round).
* **Archive** (`/archiv`, link „Rundenarchiv“ in the game): a player sees the
  rounds of the line they took part in and the running one with the line
  „Nach Rundenende verfügbar“; the admin list shows every round. The newest
  `round.archive_rows` rounds (number, default 100).
* **Runden-Rewind** (`/archiv/{round}`): `polis_core::rewind::cards` derives
  the cards on read from the events up to `Closed` (what happens after the
  cutoff does not count): **Round** (game time to the cutoff, when the player
  joined, participants), **Buildings** (mines and the ore they cost, only when
  the player built), **Standing** (ore and mines at the cutoff). Only for a
  participant of an archived round of the reader's line; otherwise 404,
  checked on every request. „Zurück“, „Weiter“, the arrow keys, progress
  segments, the card heading takes the focus, an `aria-live` line „Karte 2
  von 3“. The texts are drafts.

# Open **[U]**

* A rank or winner card needs points; `World::score` has none yet.
* Autoplay, swipe and the full report of a round (nova-imperium view B) are
  not built.
* A number that is not `live` can still not be changed between two rounds:
  the admin is always in the running round.
* The Rewind reads every event of the round; with 2,000 players it needs an
  index by seat or a snapshot at the cutoff (load run, A4).
