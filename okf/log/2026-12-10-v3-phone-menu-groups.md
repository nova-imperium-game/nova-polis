---
type: log-entry
x-polis-date: 2026-12-10T00:30:00Z
x-polis-kind: Fix
x-polis-issues: [34]
---

The owner (2026-12-10) did not find the empire overview in the menu of the phone (issue #34).

* **[V]** The view „Mehr“ on the phone had an older list of its own; besides the empire overview it lacked „Hof und Lagen“, „Reichsverwaltung“, „Waren und Bedarf“, „Bodenkrieg“ and the guided round. It is now built from the same groups as the menu of desktop and tablet.
* **[V]** `studie-v3/tests/rt.js` opens the empire overview through the visible menu on desktop, tablet and phone; on the tablet the column heads wrap so the table needs no sideways scrolling. Filtering redraws rows and sum from the current state.
