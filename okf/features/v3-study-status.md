---
type: Specification
title: State of the v3 interface study - hand-over of 2026-12-09
description: Where the v3 interface study stands at the hand-over of 2026-12-09 - the live version, where sources and tests are kept, the last measured values, the open findings and the next steps in order.
tags: [v3, study, status]
status: draft
---

# State of the v3 interface study (hand-over of 2026-12-09)

**[E]** (owner, 2026-12-09) The work is brought to an end and the state
is written into the OKF or a GitHub issue, because the owner changes
the account.

Everything below this line is a report of the study thread **[V]**.

## 1. Where things are

* Live version of the study:
  <https://claude.ai/artifact/L2eeFyY4bNcBcwfYVjmHwE> (artifact
  `9a189385-4483-4e91-a86d-3a33700b6449`, first published 2026-12-09
  with the component catalogue; version `1796858275-20ab` of 2026-12-09
  adds the empire overview of section 86; version
  `1796862672-902b` of 2026-12-10 the full phone menu; version
  `1796863153-78c6` of 2026-12-10 the flood of laws of section 87;
  version `1796863620-50cc` of 2026-12-10 closes the interplay gaps L01
  to L10; current version `1796864947-709c` of 2026-12-10 merges the
  rules into the laws, section 88). It replaces
  <https://claude.ai/artifact/3q3KWeJVNDjhxizqa9SbVT> (artifact
  `16e76852-…`, last version `1796833187-c6ab`), which belongs to the
  former account and can no longer be updated. The older clickable study
  (artifact `30427833-…`) is no longer republished.
* Sources, measures and tests: folder `studie-v3/` of this repository
  (`quellen/` with the parts and the build script, `metrik/` with
  scenarios, measures, design rules and interplay tests, `tests/` with
  the regression tests, a README on building and publishing), and
  `dev/` with the publishing script. Imported on 2026-12-09 from
  `nova-imperium-game/nova-imperium-design`, branch
  `claude/project-thread-tvd4dw` (commit `e0b233a`).
  The scripts run from any place and build into `studie-v3/build/`,
  which is not checked in; the media of the herald are in
  `studie-v3/medien/`. A full package of the study handed over on
  2026-12-09 matched these sources byte for byte.
* Decisions and proposals:
  [Ideas of the interface study V3](/features/v3-study-ideas.md)
  (sections 1 to 87),
  [Design system of v3](/features/v3-design-system.md),
  [Interplay matrix of v3](/features/v3-interplay-matrix.md),
  [open points](/open-points.md) O41 to O46.
* The study is one HTML page that simulates the game; all numbers in it
  are example values. It is not part of the game code and has no test
  in the CI gate.

## 2. Last measured values

| Measure | Value | Run |
|---|---|---|
| Scenario measure | 83.5 of 100 over 73 scenarios, 1 under 60 (konvoi 0); before the new scenarios the old 55 gave 82.7 | 2026-12-10, after main of 2026-12-10 with #41, #43 and #46 |
| Success, efficiency, lostness | 99 %, 0.87, 0.41; 0 dead ends; clicks and ideal clicks per scenario in `studie-v3/metrik/stand-szenarien.json` | same run |
| Time by keystroke model | 6.2 s per scenario | same run |
| Loading and reaction | LCP p95 3940 ms, INP p95 208 ms, CLS 0.013 | same run |
| Overview questions | 88.7 over 11 questions, 1.5 places on average | 2026-12-10 |
| Requirement coverage | 70 of 88 sections covered, 18 exempt with a reason, 0 open; 84 scenarios and questions, none without a requirement; `abdeckung.js --streng` passes | 2026-12-10 |
| Design rules | 43 views, places per rule in the design system page | current |
| Opacity over zoom | 6 of 6 layers pass | current |
| Interplay | 42 of 42 couplings hold; 1 gap left (L11, council loyalty on output); L01 to L10 closed or found (#39) | 2026-12-10 |
| Regression tests | 19 of 19 pass without script errors; the coverage test of clickable kinds reports none missing (112 kinds) | 2026-12-09, after the last change |

## 3. Open findings

1. The study is not rebuilt to the design rules. The lists of places in
   the design system page are the work list; the window header gap of
   2 pixels is still there although the style sheet sets 0, so another
   rule overrides it.
2. Nine couplings between systems are missing (L01 to L06, L08 to L10
   of the interplay matrix): hunger to mood, mood to output, two pirate
   systems side by side, relation to war, relation to missions, supply
   to missions, contested systems, reports, energy to output.
3. The advantages of influence other than faster fleets are numbers
   only (toll, fewer raids, slower ageing of reports).
4. Every section has a scenario or a reason since 2026-12-10. The
   seven new reasons (sections 5, 11, 31, 32, 42, 66, 71) are in
   `studie-v3/metrik/anforderungen.json`: looks, camera or a behaviour
   of the map, not a decision. Section 66 belongs into a regression
   test.
5. Weak scenarios, after the review of 2026-12-10 **[V]**:
   * Errors in the scenario, fixed: astronomie (a pattern with a double
     backslash never matched), erbstreit (the choices are „Die
     Thronfolge regeln“ and two others, not „Erben bestimmen“),
     schiff-entwerfen (a standard design has nothing to develop; the
     scenario now opens the changed design), gilde-mission (the call
     has to be opened), spur-eintragen (the trace has to be selected).
   * Gaps of the study, left visible in the measure: konvoi (the row of
     an own flight in the time line says only „Ein Vorgang in deinem
     Reich“, „Öffnen“ leads to the command centre, whose flight rows
     cannot be clicked; the card with „Zurückrufen“ opens only from the
     route on the map), gegenstand (the item names the ship it needs
     but not which fleet has one), gilde-mission (a call shows no
     deadline), spur-eintragen (no reward for sharing), astronomie and
     dyson-freigabe (the swarm lies deep in the astronomy window, 458
     words).
   * Gaps shown by the new scenarios: the card at the border of the
     known does not say what comes next, what it costs or how long it
     takes; the card of the power from outside names neither strength
     nor arrival; the card of a battle shows no state; the card of a
     gate names neither charging time nor the time with and without
     the gate (both stand in the window); the move of the ruler's seat
     does not say whether the stock is enough.
   * Buttons in the lower part of a window lie under the band at the
     lower edge and can be clicked only after scrolling („Stachelschwein“
     in the fleet construction kit, the gate rows in „Sprungtore“).
     `messen.js` reports this as „VERDECKT“.
   * The ring world at 1:40 cannot be selected in stage 12, because the
     system is still in the fog; section 22 is measured through the
     defence ring instead.
6. The centre of the pirate area lies on the route, so a click there
   picks the route first.
7. Accessibility: one critical rule of axe-core,
   `aria-required-children`, in 18 of the 73 scenario views; one view
   breaks `target-size`.
8. LCP p95 of about 3900 ms on the throttled profile.
9. Two questions to the owner are unanswered: whether „Profil und
   Logo“ moves into „Einstellungen und Konto“, and issue 28 of the
   design repository.

## 4. Next steps, in order

1. Rebuild the components that repeat in every window to the design
   rules (window header, tabs, help mark of 18 by 18, small buttons on
   the phone, one main button in lists), then the windows with the most
   places; rerun `designtest.js` after each step.
2. Done 2026-12-10 (#39): the gaps L01 to L06 and L08 to L10 are
   closed and tested as „soll“ in `zusammenspiel.js`. Still open: talks
   with houses and the court offer no choice by standing or shortage
   yet.
3. Close the gaps of finding 5 in the study (the flight row first),
   then rerun `messen.js`. Done on 2026-12-10: scenarios for all
   sections or a reason.
4. Fix `aria-required-children` and lower the LCP.
5. Rerun the full scenario measure and the overview questions after
   these steps and record the values here.
6. When the systems exist in the game code, the design rules and the
   interplay statements become deterministic tests in the CI gate
   (design system page and interplay matrix, each last open point).
