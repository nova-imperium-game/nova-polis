---
type: Rules
title: How the work on Nova Polis is organised
description: Main task and new requirements, work loop, which model does what, mutation run, conflict hotspots, weekly audits, dependency updates, admin port, cost of permanent mechanics - the owner's rules of 2026-12-16.
tags: [ops, rules, ci, process]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T23:05:00Z" }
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
  of the V3 study (`ratchets/study-open.txt`, see
  [Code checks](/ops/code-checks.md)). At most 4 threads build at the same
  time (owner, 2026-12-16).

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
  happen on every pull request, not only in the weekly audits, so that the
  game can iterate faster (owner, 2026-12-16, #172).
* **[E]** In addition one more Opus call looks at everything merged since the
  last such check together. It looks only at the interplay of the changes,
  not at single lines of code (owner, 2026-12-16, #172). **[V]** It runs
  daily after the nightly run, as a security review and a code quality
  review; the weekly Fable runs over the whole repository stay (#172).
* **[E]** About 1,500 changed lines is a soft mark: above it the check only
  warns, so that a review stays manageable (owner, 2026-12-16, #173).
* **[E]** Changes of the documentation come in their own pull requests that
  touch only `okf/`, apart from the commits that implement, so that they make
  no merge conflicts with the work itself (owner, 2026-12-16, #173).
* **[V]** The update log is generated, so that such pull requests do not
  collide with each other (#172).

## Weekly audits

* **[E]** Two separate Fable runs a week (03:00 the owner's time, UTC+1):
  a security audit on Thursday and a code quality and architecture review on
  Monday, with the focus high cohesion and loose coupling. Their fixes are
  merged automatically when the CI is green (owner, 2026-12-16).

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
