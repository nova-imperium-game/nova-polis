---
type: Architecture
title: Tests first - e2e, simulation and the red list
description: The e2e tests and the bot simulation written red before the systems, the red list that keeps the CI Gate green and may only shrink, the study scenarios as acceptance tests, and the KPIs (issue #94).
tags: [tests, e2e, simulation, kpi, red-list]
status: draft
generated: { by: "agent:claude", at: "2026-12-18T01:15:00Z" }
sources:
  - { id: nova-polis-173, resource: "https://github.com/nova-imperium-game/nova-polis/issues/173" }
  - { id: nova-polis-94, resource: "https://github.com/nova-imperium-game/nova-polis/issues/94" }
  - { id: nova-polis-141, resource: "https://github.com/nova-imperium-game/nova-polis/issues/141" }
  - { id: nova-polis-182, resource: "https://github.com/nova-imperium-game/nova-polis/issues/182" }
  - { id: nova-polis-179, resource: "https://github.com/nova-imperium-game/nova-polis/issues/179" }
---

# Decisions of the owner

* **[E]** e2e tests and a simulation come first, written failing; then the
  systems are built until more and more is green (owner, 2026-12-11, #94).
* **[E]** The KPIs of the simulation are Claude's to decide (owner,
  2026-12-11, #94).
* **[E]** The whole V3 study is compared with the game, checkable in the
  CI Gate, so nothing is forgotten (owner, 2026-12-14, #141).
* **[E]** Regular play-test rounds: bots play a whole round on focuses and
  strategies Claude chooses, and a report shows how they acted (anomalies,
  balance, stuck states, exploits) so the owner can look in (owner,
  2026-12-16, #182).
* **[E]** A red list of expected failures that may only shrink; one e2e
  test per system plus the 76 scenarios of the study as acceptance tests;
  the simulation on two levels (bots against the rules for balance, a load
  run over the API for scale) (owner, 2026-12-11, #94: proposals accepted).

# The red list **[V]**

* `tests/red-list/` names every test that is expected to fail,
  `tests/inventory/` every test there is; each is a folder with one generated
  file per source (`e2e-<spec>.txt` per e2e spec, `sim.txt`, `load.txt`,
  `cost.txt`), so pull requests of different systems touch different files
  (`scripts/test-lists.ts`, #173). `scripts/red-list.ts` checks a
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

# Play-test rounds **[V]**

* `cargo run --release -p polis-sim -- testrunde
  crates/polis-sim/playtests.toml reports/testrunde` plays every focus of
  the file and writes `bericht.md` and `bericht.json` (#182). A focus has a
  title, the question it asks, its run (rounds, seats, steps a day, first
  seed) and the strategies its seats take in turn (`seats`, empty is all).
* The findings: Auffälligkeit (rules not deterministic, a system the bots
  want that is not built, no score yet), Balance (a strategy that never
  wins, or wins more than `dominance_factor` times its share of seats),
  Festgefahren (a system that refuses more than `refusal_share_max`, a
  strategy idle in more than `idle_share_max` of its steps, a seat whose
  score stands still for `stagnation_days`, a seat without one taken
  command) and Exploit-Verdacht (a winner above `outlier_factor` times the
  median of its round in more than `outlier_rounds_max` of the rounds). The
  limits are in the `[limits]` table of the file. Findings are hints of the
  bots, not verdicts; they are not a gate.
* `.github/workflows/testrunde.yml` runs it every Saturday 04:41 UTC and on
  demand, and files the report as an issue with the label `testrunde`, in
  the job summary and as an artifact. Claude reads the newest report,
  writes its reading as a comment, turns real problems into requirements
  and chooses the focuses of the next week in `playtests.toml`.

# The study against the game **[V]**

* Every requirement is one file under [okf/requirements/](/requirements/index.md)
  (owner, 2026-12-16, #179). The file holds only the content: id, system,
  the number of its GitHub issue, the link to the study and its OKF
  context, a hand state with its reason, the fingerprint of an E line. The
  functions of the game the owner discussed (`Sys/<name>`, folder
  `system/`, with `x-polis-source` and `x-polis-related`) are requirements
  too, so nothing discussed is lost. A spec is merged on main (an
  okf/-only pull request) before it is built.
* The status lives in the issue of the requirement (label `anforderung`, a
  `system: …` label): `status: in arbeit` while a thread builds it, part
  pull requests say „Part of #N“ and never „Closes #N“; the acceptance
  sets `status: abgenommen` and only then closes the issue, a rejection
  sets `status: abgelehnt` with the finding as a comment. The board of all
  requirements is the report `node scripts/requirements.ts report` (in the
  summary of the job); it reads the issues and is never a gate, so CI
  stays offline. `scripts/requirements.ts check` fails when a requirement
  has no file or no issue number, a file sits in the wrong place, holds
  status or tests, or the generated list `okf/requirements/index.md` is
  not in sync.
* `tests/study-trace.json` maps requirements to tests (#141; code, outside
  okf/). `scripts/study-trace.ts` reads the requirements from their
  sources, so a new one cannot be missed:
  * sections 1 to 89 of [the ideas](/features/v3-study-ideas.md) (`§N`) and
    the mechanics of section 90 that were taken (`§90/<name>`; the dropped
    and deferred ones are not in the section as mechanics);
  * the catalogue `anforderungen/v3-anforderungen.md` (`Kat/Q-01` …,
    `Kat/A1` …) and [V3 gaps](/features/v3-gaps.md) (`Gap/G1` …);
  * the couplings of `studie-v3/metrik/zusammenspiel.js` (`Z/Z01` …), the
    design rules of [the design system](/features/v3-design-system.md)
    (`D/D1` …), the overview questions of `fragen.js` (`Frage/<id>`) and
    the [UX checks](/design/ux-checks.md) (`UX/UX1` …);
  * every line of `okf/features/v3-*.md` (other than the ideas) and of
    `okf/design/` that opens
    with an E mark of the owner (`E/<page>/<n>`, with the start of its text, so a moved
    list is noticed).
* An entry names tests of `tests/inventory/` (e2e, simulation, load),
  or prefixes in `muster` that take every test starting with them;
  a scenario of the study counts for the sections in its `req`. The state
  follows from the red list: offen (no test or no entry), rot, teilweise,
  grün. Grün needs the acceptance in the issue, because a scenario checks
  only one decision; the report reads it, the gate cannot. What is missing
  or deviates goes into `luecken`. By hand, in the file, only `verworfen`,
  `ersetzt` or `prozess` (no requirement of the game), always with a reason.
* The check in the job „Format, update log and OKF v0.3“ fails on an entry
  without requirement, an unknown test, a hand state without reason, a
  moved decision line, and when more of the requirements that exist on the
  base are open than on the base without the label `owner-review` (the
  base is evaluated by its own script in a worktree). A new requirement
  is open, not an error, so an okf/-only pull request passes; `report`
  writes the gap report (also in the summary of the job).
* A system thread that turns a test green maps it in
  `tests/study-trace.json` and records what is missing in `luecken`; a
  separate checker accepts or rejects in the issue.
