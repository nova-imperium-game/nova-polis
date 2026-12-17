---
type: Policy
title: Code checks, ratchets and architecture tests of the game
description: The checks of the Rust workspace and the frontend that nova-polis takes over from nova-imperium - clippy, mutation tests, coverage floor, cargo-deny, cargo-machete, the ratchets of magic numbers and short names, the architecture tests (issue #94).
tags: [ci, lint, ratchet, mutation, coverage, architecture]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T02:51:01Z" }
sources:
  - { id: nova-polis-94, resource: "https://github.com/nova-imperium-game/nova-polis/issues/94" }
  - { id: nova-polis-150, resource: "https://github.com/nova-imperium-game/nova-polis/issues/150" }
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
| mutation tests | jobs Mutation tests (shard 0..7) joined by Mutation tests, `.cargo/mutants.toml` | cargo-mutants over `polis-config`, `polis-core`, `polis-sim` in eight shards, 60 s test time per mutant [V]; the pull request mutates every line, the merge queue only the lines that differ from the base of the merge group (`--in-diff`), because the full run took 53 min per shard with trade and runners waited up to 50 min, past the hour of the queue; there a file may show fewer missed mutants than listed, a rise still fails (`MUTANTS_IN_DIFF`) [V] (2026-12-13); a test of `polis-sim` stays well under a second; incremental builds without debug info (8.6 s to 2.4 s build per mutant, same outcome) [V]; on a pull request a shard takes over the outcome of an earlier run whose mutated crates, build settings and workflow are the same (cache keyed by their hash), and a full shard that did not test every mutant fails; missed mutants per file in `ratchets/mutants-missed.txt` may only shrink (2 at the start: the count of accepted commands, as no system is built) |
| frontend | job Frontend | `tsc`, `vp check` (lint and format of vite-plus), build, `npm audit` |
| red list | jobs Simulation and E2E | [Tests first](/architecture/testing.md) |
| UX checks | job E2E, `scripts/ux-score.ts`, `ratchets/ux-mean.txt` | [UX checks](/design/ux-checks.md): click limit, decision readiness (mean may not sink), design rules, axe, overview questions, speed, zoom |
| study against the game | job Format, update log and OKF v0.3, `scripts/study-trace.ts`, `ratchets/study-open.txt` | every requirement of the V3 study has an entry; the open ones may only shrink ([Tests first](/architecture/testing.md)) |
| OKF v0.3 | job Format, update log and OKF v0.3, `scripts/okf-check.ts` | `okf/` follows the [Open Knowledge Format v0.3](https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md): root metadata, YAML 1.2 front matter with a `type`, own keys start with `x-`, timestamps, actors, sources and footnotes, links that resolve, every concept in an `index.md` except the update log (owner, 2026-12-15, #150) |

* **[V]** As in nova-imperium, a ratchet file is tight (a file has exactly
  the findings its line says), no line may be higher than on the base, and
  only the owner raises one: the label `owner-review` on the pull request.
  `node scripts/ratchet.ts write` lowers the files.
* **[V]** Not taken over yet: the hint on wide feature changes, the budgets
  of speed and size, Stryker for the frontend (there is no frontend logic
  yet) and the per-file mutation standard. They come when there is code they
  can measure.
