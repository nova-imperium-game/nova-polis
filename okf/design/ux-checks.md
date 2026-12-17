---
type: Policy
title: UX checks of the game
description: The seven measures of the V3 study that the game checks as e2e tests - click limit, decision readiness, design rules, accessibility, overview questions, speed and zoom opacity - with their limits and ratchets (issue #143).
tags: [ux, usability, e2e, ratchet, accessibility, performance]
status: draft
generated: { by: "agent:claude", at: "2026-12-14T23:30:00Z" }
---

# Decision of the owner

* **[E]** (owner, 2026-12-14, #143) All seven UX measures of the study
  become requirements of the matrix (#141) and e2e tests of the game, as a
  ratchet; the decisions of `okf/design/` join the matrix too.

# The checks **[V]**

The limits stand in `tests/ux-limits.json` and
`studie-v3/metrik/klickgrenze.json` (the click limit of the owner,
[Click paths](/design/click-paths.md)), not in the tests. Every test is on
the red list until its window, scenario or handle exists in the game.

| Id | Check | Test | Limit |
|---|---|---|---|
| UX1 | Click limit | `e2e/scenarios.spec.ts`, „Entscheidungsreife …“ per scenario | at most `ort` clicks to the place of the decision plus the action; on the fast list at most `schnell.ort` |
| UX2 | Decision readiness | same test | score 0–100 as `studie-v3/metrik/messen.js`: facts at the place 40, the action without scrolling 20 (10 after scrolling), clicks 20, calm (words, height) 20; no scenario under `entscheidungsreife_min`; the mean over all scenarios in `ratchets/ux-mean.txt` may not sink |
| UX3 | Design rules | `e2e/ux-fenster.spec.ts`, „Designregeln …“ per window of the menu and device | no finding of `pruefe` (designregeln.js) and `proben` (proben.js) in the window |
| UX4 | Accessibility | `e2e/ux-fenster.spec.ts`, „Barrierefreiheit …“ per window, desktop and phone | no violation of axe-core with the tags WCAG 2.0, 2.1 and 2.2 A/AA; `target-size` inside `[data-karte]` is D26's |
| UX5 | Overview questions | `e2e/ux-ueberblick.spec.ts`, per question of `fragen.js` | score 0–100 as `ueberblick.js`: bundling 50, coverage 30, places 20; not under `ueberblicksreife_min` |
| UX6 | Speed | `e2e/ux-tempo.spec.ts`, „Tempo …“ | LCP and CLS of the game page, INP as the p95 of the interactions of opening every window; limits `lcp_ms`, `inp_ms`, `cls` |
| UX7 | Zoom opacity | `e2e/ux-tempo.spec.ts`, „Zoom …“ | over the zoom range, one step of the mouse wheel changes the opacity (`data-alpha` of a `[data-ziel]`) of no target by more than `zoom_sprung` |

* A window is checked in the state of a running round with one realm
  (seed `laufende-runde`), not in the full state of stage 12 the study
  used; a window that is not built yet fails.
* The devices: desktop 1400 × 900, tablet 820 × 1180, phone 390 × 800, as
  the screenshots of the study.
* Rules of `designregeln.js` that read the frame of the study (D27 frame,
  D31 covered windows) find nothing in the game until it carries the same
  handles; they stay open in the matrix.
* `node scripts/ux-score.ts check <report.json>` reads the decision
  readiness of every scenario from the Playwright report and holds the mean
  against `ratchets/ux-mean.txt` (write lowers nothing, it only raises).
