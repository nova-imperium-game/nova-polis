---
type: Policy
title: Code checks, ratchets and architecture tests of the game
description: The checks of the Rust workspace and the frontend that nova-polis takes over from nova-imperium - clippy, mutation tests, coverage floor, cargo-deny, cargo-machete, the ratchets of magic numbers and short names, the architecture tests (issue #94).
tags: [ci, lint, ratchet, mutation, coverage, architecture]
status: draft
generated: { by: "agent:claude", at: "2026-12-17T15:40:00Z" }
sources:
  - { id: nova-polis-94, resource: "https://github.com/nova-imperium-game/nova-polis/issues/94" }
  - { id: nova-polis-150, resource: "https://github.com/nova-imperium-game/nova-polis/issues/150" }
  - { id: nova-polis-173, resource: "https://github.com/nova-imperium-game/nova-polis/issues/173" }
---

# Decision of the owner

* **[E]** The same ratchets and code-quality mechanics as nova-imperium,
  and architecture tests (owner, 2026-12-11, #94).

# The checks **[V]**

All of them run in the CI and count for the CI Gate.

| Check | Where | Rule |
|---|---|---|
| rustfmt | job Rust | `cargo fmt --all --check` |
| clippy | job Rust | pedantic, `unwrap`, `expect`, `panic`, float arithmetic and printing warned outside tests; every warning fails (`-D warnings`); `unsafe` forbidden |
| cargo-deny | job Rust, `deny.toml` | no known holes, no yanked crates, allowed licenses, crates.io only |
| cargo-machete | job Rust | no unused dependency |
| coverage floor | job Rust, `ratchets/coverage-floor.txt` | line coverage of the workspace (`cargo llvm-cov`); 93 % at the start; may only rise |
| architecture tests | job Rust, `crates/polis-arch` | crate boundaries and determinism ([System](/architecture/system.md)) |
| magic numbers | job Rust, `scripts/ratchet.ts` | [Numbers](/architecture/config.md) |
| short names | job Rust, `scripts/ratchet.ts` | names of at least 4 characters (i, j, k, id fine), bindings, parameters, functions and fields, Rust and TypeScript; `ratchets/name-allow.txt` for names fixed from outside (`new`, `fmt`) |
| world copies | job Rust, `server/tests/costs.rs`, `ratchets/world-copies.txt` | copies of the whole world per request of the load run (game page, action) in the warm state; a count does not depend on the runner, unlike the load run's p95 [V]; held tight by the test, may only shrink (`scripts/ratchet.ts`) |
| instructions | job Load run and failover, `scripts/cost.ts`, `tests/cost-budget.json` | instructions (callgrind) per second of the load run's mix of game pages and actions within a budget derived from the tick limit on the slowest runner [V] ([HA](/architecture/ha.md)); does not depend on the runner; judged by the red list (`cost:mix`) |
| mutation tests | workflow `mutants.yml` (Shard 0..7 joined by Missed mutants), `.cargo/mutants.toml` | cargo-mutants over `polis-config`, `polis-core`, `polis-sim` in eight shards, 60 s test time per mutant [V]. **[E]** Since 2026-12-16 the pull request runs no mutants; the merge queue mutates only the lines that differ from the base of the merge group (`--in-diff`, a file may show fewer missed mutants than listed, a rise still fails, `MUTANTS_IN_DIFF`); the complete run is daily on main (`daily.yml`, 23:13 UTC, before the night of nova-imperium on the same 20 runners) and on demand with „Run workflow“; a release is allowed only on a commit with a green complete run (`scripts/mutation-proof.ts`) (owner, 2026-12-16, #173). **[E]** The heavy checks run with it once a day: CodeQL and the load run (p95 and failover) leave the merge queue and run on main and in the daily run, which calls the whole CI; CodeQL still runs in the pull request, because the ruleset of main needs code scanning results of its head, the load run does not [V]; the cost check (instruction budget) stays in every run; findings are worked off in bundled follow-up pull requests (owner, 2026-12-16, #173). A red daily run opens or comments the issue „Täglicher Volllauf rot“, a green one closes it [V]. Incremental builds without debug info (8.6 s to 2.4 s build per mutant, same outcome) [V]; a complete shard takes over the outcome of an earlier run whose mutated crates, build settings and workflow are the same (cache keyed by their hash), and a complete shard that did not test every mutant fails; missed mutants per file in `ratchets/mutants-missed.txt` may only shrink |
| CI runner time | workflow `ci-time.yml` (daily), `scripts/ci-time.ts`, `ratchets/ci-minutes.txt` | the median runner minutes (time all jobs of a run hold a runner, not the wait) of the last 20 green CI runs per event stay within the budget of `ratchets/ci-minutes.txt`; the log names the five slowest jobs; `scripts/ratchet.ts check` keeps a line from rising without `owner-review` [V] (#173; budget 2026-12-16: pull request 35, merge queue 50, measured 28.8 and 42.0 without the mutants of the pull request) |
| pull request shape | job Sources of decisions, `scripts/pr-shape.ts`; daily `pr-age.yml` | **[E]** A pull request is in the merge queue at the latest 24 hours after its first commit, else it is split into parts that name their issue with „Part of #N“; more than about 1,500 changed lines only warn, as the model errs more often above that (owner, 2026-12-16, #173). The age check is red on a pull request run whose oldest own commit is older than 24 h, the label `owner-review` excepts it; lockfiles, generated lists, `ratchets/` and `okf/log/` are not counted; the daily run comments once on an open pull request past 24 h [V] |
| specification only | job What changed, CI Gate | **[E]** A pull request or merge group that changes only `okf/` runs the light checks only (secrets, format, update log, OKF, sources); Rust, mutants, simulation, frontend, e2e and the load run are skipped and the CI Gate counts that as passed, so a specification lands quickly (owner, 2026-12-16, #173). CodeQL still runs in its pull request (not in the queue), because the ruleset of main needs code scanning results of the head; without them the pull request never enters the queue [V]. A push to main and the nightly run always run everything [V]. Renames count with both paths (`git diff --no-renames`), so moving a file from the code into `okf/` is not okf-only (nacht-review 2026-12-18, #846) [V] |
| okf/ or code | job Sources of decisions, `scripts/pr-shape.ts` | **[E]** A pull request changes either `okf/` or code, never both: documentation goes into its own okf-only pull request with the light checks (owner, 2026-12-16, #173). Red when the diff mixes `okf/` with any other path, a move counted with both paths (#846); the label `owner-review` excepts it [V] |
| container images | `scripts/images.test.ts`, workflow `mirror-images.yml` | **[E]** Every container image comes from ghcr.io, none from Docker Hub (owner, 2026-12-16, #173). gitleaks and sockudo from their own ghcr.io packages, actionlint as the checked release binary; `mirror-images.yml` copies the official Postgres and Redis images weekly to `ghcr.io/nova-imperium-game/nova-polis/*` (public); the test fails on any other image [V] |
| frontend | job Frontend | `tsc`, `vp check` (lint and format of vite-plus), build, `npm audit` |
| red list | jobs Simulation and E2E | [Tests first](/architecture/testing.md) |
| UX checks | job E2E, `scripts/ux-score.ts`, `ratchets/ux-mean.txt` | [UX checks](/design/ux-checks.md): click limit, decision readiness (mean may not sink), design rules, axe, overview questions, speed, zoom |
| study against the game | job Format, update log and OKF v0.3, `scripts/requirements.ts`, `scripts/study-trace.ts` | every requirement has a file in `okf/requirements/` and an issue; among the requirements of the base the open ones may only shrink; the board from the issues is a report ([Tests first](/architecture/testing.md)) |
| OKF v0.3 | job Format, update log and OKF v0.3, `scripts/okf-check.ts` | `okf/` follows the [Open Knowledge Format v0.3](https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md): root metadata, YAML 1.2 front matter with a `type`, own keys start with `x-`, timestamps, actors, sources and footnotes, links that resolve, every concept in an `index.md` except the update log (owner, 2026-12-15, #150) |

* **[V]** As in nova-imperium, a ratchet file is tight (a file has exactly
  the findings its line says), no line may be higher than on the base, and
  only the owner raises one: the label `owner-review` on the pull request.
  `node scripts/ratchet.ts write` lowers the files.
* **[V]** Not taken over yet: the hint on wide feature changes, the budgets
  of speed and size, Stryker for the frontend (there is no frontend logic
  yet) and the per-file mutation standard. They come when there is code they
  can measure.
