---
type: Rules
title: How the work on Nova Polis is organised
description: Main task and new requirements, work loop, which model does what, mutation run, conflict hotspots, nightly review, weekly pattern analysis, dependency updates, admin port, cost of permanent mechanics - the owner's rules of 2026-12-16.
tags: [ops, rules, ci, process]
status: draft
generated: { by: "agent:claude", at: "2026-12-17T04:15:00Z" }
sources:
  - { id: nova-polis-172, resource: "https://github.com/nova-imperium-game/nova-polis/issues/172" }
  - { id: nova-polis-173, resource: "https://github.com/nova-imperium-game/nova-polis/issues/173" }
---

# How the work is organised

The owner's decisions of 2026-12-16 evening on how the game is built (#172).
This page records the rules only. The details live with the work that builds
them; where such a page exists it is linked, otherwise the rule waits for it.
The general rules (language, markers, checks before a commit) stay in
[Working rules](/ops/working-rules.md), the checks themselves in
[Code checks](/ops/code-checks.md).

## Main task and new requirements

* **[E]** Implementing the V3 study is the main task. New requirements from
  talks with the owner are not built straight away: they are only written
  down as a requirement in the OKF bundle, with a GitHub issue that links to
  that requirement, and are then built along with the study (owner,
  2026-12-16, #172).
* **[V]** Each new requirement gets its own file, so that parallel
  documentation pull requests do not collide (#172).

## Work loop

* **[E]** A work loop runs every 2 hours and works off the open requirements
  of the V3 study (the requirement files in `okf/requirements/`, see
  [Code checks](/ops/code-checks.md)). At most 4 threads build at the same
  time (owner, 2026-12-16).
* **[E]** The order of the work comes from `node scripts/next-work.ts --json`.
  It sorts in tiers: requirements of the study before requirements from
  talks, then what blocks others, then a system already in work, then the
  smallest, then the id. The loop hands its bundles to the building threads
  (owner, 2026-12-16, #172).

## Models

* **[E]** Sonnet implements. Before that an Opus subagent writes the red
  tests, and before the pull request it reviews the change. Sonnet changes a
  test only with the approval of the Opus subagent. Haiku at most helps with
  mechanical subtasks (owner, 2026-12-16).

## Pipeline

* **[E]** The full mutation run runs once a day and can be started by hand. A
  release is only allowed on a commit whose full mutation run passed green, as
  in nova-imperium (owner, 2026-12-16).
* **[E]** The other heavy checks also run only once a day, as part of that
  daily run (owner, 2026-12-16, #172). **[V]** Heavy means the load run and
  CodeQL besides the mutants; a release needs the daily run green (#172).
* **[E]** No local pre-check before the merge queue (rejected by the owner,
  2026-12-16).
* **[E]** Conflict hotspots (files every system touches) are split into one
  file per system. A ratchet limits the run time of the CI (owner,
  2026-12-16).

## Review before the merge queue

* **[E]** Before a pull request goes into the merge queue, Opus reviews it
  with the review skills (code review and security review) against the code
  quality standards of the game. This makes security and code quality checks
  happen on every pull request, not only in the nightly and weekly reviews, so that the
  game can iterate faster (owner, 2026-12-16, #172).
* **[E]** In addition one more Opus call looks at everything merged since the
  last such check together. It looks only at the interplay of the changes,
  not at single lines of code (owner, 2026-12-16, #172).
* **[E]** About 1,500 changed lines is a soft mark: above it the check only
  warns, so that a review stays manageable (owner, 2026-12-16, #173).
* **[E]** Changes of the documentation come in their own pull requests that
  touch only `okf/`, apart from the commits that implement, so that they make
  no merge conflicts with the work itself (owner, 2026-12-16, #173).
* **[V]** The update log is generated, so that such pull requests do not
  collide with each other (#172).

## Nightly review

* **[E]** Every night at 03:30 Berlin time Opus reviews what was merged, split
  into a security review and a code quality review. Each merged pull request
  is reviewed on its own, plus one pass only on the interplay, based on
  summaries and changed interfaces (owner, 2026-12-16, #172).
* **[E]** Small fixes go into their own pull request; larger findings become
  public issues with the label `nacht-review`. The report goes to
  `okf/reports/nacht-review/` (owner, 2026-12-16, #172).

## Weekly pattern analysis

* **[E]** Fable analyses the results of the nightly reviews for patterns once
  a week: security on Thursday 05:00, code quality on Monday 05:00 Berlin
  time. It only opens issues: no fixes and no full code review (owner,
  2026-12-16, #172). This replaces the earlier weekly Fable audits with
  automatically merged fixes.
* **[E]** The one-off review of the existing code is done; its findings are
  public issues with the label `altbestand-review`, #347 to #516 (owner,
  2026-12-16, #172).

## Dependency updates

* **[E]** Renovate and Dependabot: patch and minor updates are merged
  automatically, grouped, through the merge queue; major updates by hand
  (owner, 2026-12-16).

## Admin and GM

* **[E]** The admin panel and the GM tools run on their own port of the same
  server process; their subdomain points to that port through the reverse
  proxy (owner, 2026-12-16).

## Cost of permanent mechanics

* **[E]** A mechanic that costs for the whole game (letters of marque, free
  captains, trading posts and the like) costs base price × inflation index
  (money supply) × realm factor (income). The base price is the floor, the
  realm factor has a cap; all three are numbers of the admin panel
  ([Every number in the admin panel](/architecture/config.md)) (owner,
  2026-12-16).
