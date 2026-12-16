---
type: log-entry
x-polis-date: 2026-12-09T13:05:00Z
x-polis-kind: Decision
x-polis-issues: [351]
---

The owner (2026-12-09) asked for a design system document in which every rule comes with a deterministic test that is applied to the v3 study, for scenarios that each name a requirement and a test of the coverage, for map lines by kind with pirate areas and a smooth opacity over the zoom, and for a matrix of the interplay of the systems with integration tests and conclusions (tracking issue #351).

* **[V]** Design system: 14 rules (target size, spacing, grid, one main button, number, place, label, no duplicated information, dangerous action, width, type, opacity over zoom, accessibility) with sources (WCAG 2.2, Carbon, Nielsen Norman Group) and the places found on 43 views of the study.
* **[V]** Interplay matrix: 16 couplings tested and holding, 9 missing ones named as gap tests, with the conclusion that food, relations and influence states do not yet change talks, decisions or missions.
* **[V]** Section 84 of the ideas of the interface study V3: lines by kind, pirate areas, band scenarios, every scenario names a requirement (47 of 84 sections covered).
* Open point O43. The study is not part of the game code and has no deterministic test in the CI gate; the tests named here run on the study files.
