---
type: log-entry
x-polis-date: 2026-12-09T23:40:00Z
x-polis-kind: Decision
---

The owner (2026-12-09) asked for more of a spreadsheet in the game, as EVE Online and other 4X games have it, and confirmed the tables as an exception for advanced players.

* **[E]** (owner, 2026-12-09) Section 86 of the ideas of the interface study V3 records the request, the rule to follow the design system and the exception to „views are not overloaded“; the working rules name the exception.
* **[V]** The study gets the window „Reichsübersicht“ with five tabs (worlds, resources, fleets, houses, research), sorting, a filter, a column choice, a sum row and a way from every row to its object. The table is a new component, [data table](/design/components/data-table.md).
* **[V]** Tests: `studie-v3/tests/rt.js` (25 checks on desktop and phone), interplay tests Z24 to Z26, scenario `reich-vergleich` (95 of 100). Comparison over time, saved views and an export stay open.
* The study is not part of the game code and has no deterministic test in the CI gate.
