---
type: log-entry
x-polis-date: 2026-12-10T06:30:00Z
x-polis-kind: Decision
x-polis-issues: [60]
---

The owner set the click limit on 2026-12-10 (issue #60): no action takes more than 4 clicks, menu, overview, detail view, action; shorter paths only for the most important and frequent actions **[E]**. See [click paths](/design/click-paths.md).

* **[V]** `studie-v3/metrik/klickgrenze.js` with `klickgrenze.json` checks the last scenario run in CI and after every full `messen.js` run. Six scenarios above the limit are listed as open until they are shortened.
* **[V]** A fast list of 23 scenarios (place in 2 clicks) is proposed to the owner.
