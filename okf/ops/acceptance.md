---
type: Rules
title: Acceptance of a requirement
description: When a requirement counts as done - an Opus reviewer accepts it as a whole against the study, in its GitHub issue, every night; tests alone do not close it.
tags: [ops, rules, requirements, acceptance]
status: draft
generated: { by: "agent:claude", at: "2026-12-17T04:30:00Z" }
sources:
  - { id: nova-polis-179, resource: "https://github.com/nova-imperium-game/nova-polis/issues/179" }
  - { id: nova-polis-182, resource: "https://github.com/nova-imperium-game/nova-polis/issues/182" }
---

# Decisions of the owner

* **[E]** A requirement is done only when an Opus reviewer has accepted it
  as a whole against the study; the number of green tests alone does not
  close it (owner, 2026-12-16, #182).
* **[E]** The status of a requirement lives in its GitHub issue, not in its
  file under `okf/requirements/`: labels `status: in arbeit`,
  `status: abgenommen`, `status: abgelehnt` (owner, 2026-12-16, #179).

# The nightly review **[V]**

* A scheduled task „Nova Polis Abnahme“ runs every night. It reads
  `node scripts/requirements.ts report --json` and takes the rows with
  `candidate: true` (at least one test, all green, no gaps, no hand state,
  neither `status: abgenommen` nor `status: in arbeit`), at most ten a
  night, study requirements first (the order of `scripts/next-work.ts`).
* For each one an Opus reviewer that did not build it reads the
  requirement file, the study it links, the tests and the code, and
  checks the requirement as a whole: does the game do what the study
  says, not only what the tests check.
  * Accepted: label `status: abgenommen`, a comment with `by`
    (`agent:opus`), `at` (UTC), `commit` (the main commit checked) and the
    finding, the issue closed as completed.
  * Rejected: label `status: abgelehnt` and a comment naming what is
    missing; the issue stays open and the work loop picks it up again.
* „Green“ in the report means „not on `tests/red-list.txt`“ at that
  commit, not a fresh run; the reviewer runs the tests of the requirement
  before accepting.
* A requirement that changes after its acceptance (a new decision of the owner, a reopened
  issue) loses the label and goes back into the review.
