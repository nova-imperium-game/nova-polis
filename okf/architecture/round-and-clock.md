---
type: Architecture
title: Round end, Runden-Rewind and game time
description: What Nova Polis takes over from nova-imperium - closing a round, the round archive, the Runden-Rewind and the game clock that can be paused (issue #94).
tags: [architecture, round, clock, rewind]
status: draft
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
  `e2e/clock.spec.ts`. Red until built: `e2e/round.spec.ts`.

# Rewind

* **[E]** The rewind is the Runden-Rewind of nova-imperium, the cards of a
  finished round; not a rewind of the world to an earlier state (owner,
  2026-12-12, #94).
