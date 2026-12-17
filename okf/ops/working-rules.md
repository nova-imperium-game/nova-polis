---
type: Rules
title: Working rules of nova-polis
description: How the study and the OKF are changed - language, markers, checks before a commit, publishing, tests per rule and coupling.
tags: [ops, rules]
status: draft
generated: { by: "agent:claude", at: "2026-12-17T15:40:00Z" }
sources:
  - { id: nova-polis-173, resource: "https://github.com/nova-imperium-game/nova-polis/issues/173" }
  - { id: nova-polis-150, resource: "https://github.com/nova-imperium-game/nova-polis/issues/150" }
---

# Working rules

Taken over from the hand-over of the V3 interface study (owner, 2026-12-09).

* **[E]** Talk to the owner in German. The OKF is English (owner, 2026-12-09).
* **[E]** Take own recommendations as the start, ask little, name gaps
  clearly (owner, 2026-12-09).
* **[E]** Show, don't tell. Everything on the map is clickable. No overlays
  on the map. Decisions get their own detail windows. Views are not
  overloaded (owner, 2026-12-09).
* **[E]** Tables for comparing are an intended exception for advanced
  players: the player opens them on purpose, and density is the purpose
  of such a window (owner, 2026-12-09; ideas section 86).
* **[E]** Every decision names its consequences in other systems at the
  place of the decision (owner, 2026-12-09).
* **[E]** After every change of the study it is published again
  (owner, 2026-12-09).
* **[E]** Design decisions go into the OKF: [E] only for what the owner
  said himself, in the form `**[E]** (owner, YYYY-MM-DD)`, [V] for
  proposals, [U] for open points; every change of the OKF gets an entry
  in `okf/log/` (owner, 2026-12-09). Since 2026-12-16 a pull request changes
  either `okf/` or code, never both, so documentation never conflicts with
  the work on the code; a code pull request writes no log entry, its squash
  commit on main is its entry (`node scripts/okf-log.ts page`) (owner,
  2026-12-16, #173).
* **[E]** `okf/` follows the Open Knowledge Format v0.3
  (<https://github.com/open-knowledge-format/open-knowledge-format>); the CI
  checks it with `scripts/okf-check.ts`. A new page is listed in an
  `index.md`; an own front matter key starts with `x-`; the update log stays
  one file per entry with the keys `x-polis-date`, `x-polis-kind` and
  `x-polis-issues` (owner, 2026-12-15, #150).
* **[V]** Every page except the update log carries
  `generated: { by, at }`: `by` is `agent:claude` for pages written with the
  assistant (every commit so far), `human:<login>` for a page a person wrote
  alone; `at` is the UTC time of the last meaningful change, kept when only
  the format changes. `sources` lists the nova-polis issues a page cites
  (a `#N` from before 2026-12-10 is an issue of nova-imperium and is not
  listed). `verified` is set only when someone really checked the page
  (#150; decided by the assistant on the owner's word, 2026-12-15).
* **[E]** Every scenario names a requirement (a section of the ideas page).
  Every design rule has a test. Every coupling between systems has an
  integration test (owner, 2026-12-09).

# Before a commit

```sh
npx prettier --write .
node scripts/okf-log.ts check
node scripts/okf-check.ts
node scripts/source-check.ts okf origin/main
cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # the server tests need Postgres (DATABASE_URL)
node scripts/ratchet.ts check origin/main
node --test scripts/*.test.ts
(cd server && npm run types:check && npm run check)
```

After a system turns tests green: run the e2e tests (`npm run e2e`) and the
simulation (`cargo run --release -p polis-sim`), then
`node scripts/red-list.ts write reports/e2e.json reports/sim.json`.

# Pull requests

* **[V]** The CI Gate is the one required check of `main`. A pull request
  links an issue with a „Geklärt“ comment, or carries the label `kein-issue`
  for CI and docs only. The assistant merges its own pull requests after a
  green CI Gate, as in nova-imperium (O4 there).

# Release and image

* **[E]** No release, no tags and no Docker image as long as V3 is only the
  study; nova-polis gets the rulesets of nova-imperium only. A later image
  would be `ghcr.io/nova-imperium-game/nova-polis` (owner, 2026-12-09).
