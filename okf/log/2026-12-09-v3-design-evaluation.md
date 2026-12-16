---
type: log-entry
x-polis-date: 2026-12-09T23:00:00Z
x-polis-kind: Decision and code
---

The study was evaluated against the design system on all 452 views of the screenshots (desktop, tablet, phone), as the owner asked (2026-12-09).

* **[E]** (owner, 2026-12-09) Evaluate the images against the design system, research tooling, take conclusions into the OKF, then write generic tests before fixing.
* **[V]** New page [evaluation](/design/evaluation.md): tooling with what is automatable and what stays manual, findings per rule and device, nine findings from looking at the images, order of the fixes.
* **[V]** New scripts `studie-v3/metrik/bewertung.js`, `proben.js` (D16 to D19, D24) and `ansicht.js` (opens a view by its click path); `axe-core` 4.14.1 is a devDependency, so the accessibility checks no longer depend on a copy in `/tmp`.
