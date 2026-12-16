---
type: log-entry
x-polis-date: 2026-12-10T06:20:00Z
x-polis-kind: Update
x-polis-issues: [57]
---

Review of the scenario click paths (issue #57), as the owner asked; report in [click paths](/design/click-paths.md).

* **[V]** `messen.js` clicks „MENÜ“ and the entry for a window instead of opening it directly, and fails if the menu has no entry. Four scenarios used windows that are not in the menu (astronomy, influence); their paths now take the real way.
* **[V]** The nine scenarios from the „Braucht dich“ list start at the counter „N weitere“ of the closed band (1 click) instead of opening the band and the tab (2 clicks).
* **[V]** The row of an own flight in the time line opens with from, to, arrival, cargo, ships, „Zurückrufen“ and „Auf der Karte zeigen“; konvoi goes from failed to 87 in 2 clicks. An opened row scrolls into view. The fleet card shows cargo as a number again.
* **[V]** Measure 85.2 (before 83.5), success 100 %. 22 scenarios stay 1 click above ideal; four questions to the owner are open in the report.
