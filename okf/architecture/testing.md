---
type: Architecture
title: Tests first - e2e, simulation and the red list
description: The e2e tests and the bot simulation written red before the systems, the red list that keeps the CI Gate green and may only shrink, the study scenarios as acceptance tests, and the KPIs (issue #94).
tags: [tests, e2e, simulation, kpi, red-list]
status: draft
generated: { by: "agent:claude", at: "2026-12-15T14:22:09Z" }
sources:
  - { id: nova-polis-94, resource: "https://github.com/nova-imperium-game/nova-polis/issues/94" }
---

# Decisions of the owner

* **[E]** e2e tests and a simulation come first, written failing; then the
  systems are built until more and more is green (owner, 2026-12-11, #94).
* **[E]** The KPIs of the simulation are Claude's to decide (owner,
  2026-12-11, #94).
* **[E]** A red list of expected failures that may only shrink; one e2e
  test per system plus the 76 scenarios of the study as acceptance tests;
  the simulation on two levels (bots against the rules for balance, a load
  run over the API for scale) (owner, 2026-12-11, #94: proposals accepted).

# The red list **[V]**

* `tests/red-list.txt` names every test that is expected to fail,
  `tests/inventory.txt` every test there is. `scripts/red-list.ts` checks a
  report of Playwright or of `polis-sim`:
  * a failing test that is not on the list fails the CI;
  * a test on the list that passes fails the CI until it is taken off
    (`node scripts/red-list.ts write <reports>`), so green stays green;
  * only a new test (not in the inventory of the base) may join the list; a
    green test that turns red needs the label `owner-review`.
* At the start (2026-12-11): 92 e2e tests and 9 KPIs, of which 1 e2e test
  (the game page) and 1 KPI (determinism) are green.

# e2e tests **[V]**

* Playwright in `e2e/`, against the real server with Postgres
  (`npm run e2e`; the config starts the server).
* `e2e/scenarios.spec.ts` turns each scenario of
  `studie-v3/metrik/szenarien.js` into a test: seed the situation, take the
  steps, see every fact the decision needs and an enabled button for the
  action. The contract with the frontend: a window carries
  `data-window="<key>"`, a menu entry `data-open="<key>"` (the keys of the
  study), the counter of the band `data-band-counter`. Map steps and CSS
  selectors of the study fail as „nicht portiert“ until the game gives them
  a stable handle.
* `admin.spec.ts`, `round.spec.ts`, `clock.spec.ts`, `realtime.spec.ts`,
  `game.spec.ts`: the owner's requirements outside the scenarios.
* Test data come from a test-only endpoint `POST /api/test/seed` with a
  named situation; it does not exist yet, so the tests fail there first.
  The UI names in the tests are proposals; a system thread may rename them
  together with the test.

# Simulation **[V]**

* `cargo run --release -p polis-sim -- crates/polis-sim/kpis.toml
  reports/sim.json`: 100 rounds of 20 bots, 24 steps a game day, five
  strategies (builder, trader, warlord, diplomat, miner) that act in their
  systems. A KPI whose facts do not exist yet fails with the reason.
* The KPIs (limits in `kpis.toml`):

| KPI | Limit |
|---|---|
| determinism | the same seed gives the same round |
| systems-built | every system accepts commands of the bots |
| no-runaway | the first has at most 1.5 times the points of the second in at least 80 % of the rounds |
| catch-up | someone of the last quarter at day 7 ends in the upper half in at least 20 % of the rounds |
| uprisings | 1 to 3 per round, none in at most 10 % of the rounds |
| richtquarz-concentration | nobody holds more than 40 % of the Richtquarz for more than 3 game days, as the median over 5 runs (`seeds`) |
| no-dead-strategy | every strategy wins at least 5 % of the rounds |

* `richtquarz-concentration` judges the median of 5 runs whose rounds do
  not overlap (run k starts at seed + k × rounds) **[V]** (2026-12-13, O61).
  Its value is the longest reign in one round out of a hundred, so a single
  run swung with the seed: main gave 2, 1, 3, 7, 3 days over five runs, the
  trade branch 4, 0, 2, 3, 6. Ordal stays as B7 built it; the median sits at
  the limit (3); balancing Ordal is left open in O61.
* The load KPIs over the API (`load:tick`, `load:actions`, `load:failover`)
  are measured by `scripts/load.ts` against the release build with limits in
  `tests/load-kpis.json` ([Load and high availability](/architecture/ha.md)).
