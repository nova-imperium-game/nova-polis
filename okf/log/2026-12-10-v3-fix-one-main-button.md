---
type: log-entry
x-polis-date: 2026-12-10T02:00:00Z
x-polis-kind: Fix
---

Phase 5, fix 1c (finding S7, rule D4 of the [design system](/features/v3-design-system.md)): lists where every row had a red main button „Öffnen“ („Was dich braucht“, „Missionen“, „Häuser“, „Der Rat“, guild lists) no longer hide the most urgent one.

* `studie-v3/quellen/jsP5haupt.txt` checks every window and the band after each render: the main form stays on the first button in an urgent row (`.red`), else on the first one of the view; the other buttons keep their function and look like normal buttons. One rule for all places instead of changes in each list.
* Also covered: detail windows with two main actions (build and develop a workshop) keep the first; „Admin“ shows the chosen card by its frame, not by a second main button.
* D4: desktop 20, tablet 18, phone 16 cases to 0. Checked on screenshots of „Was dich braucht“ and „Hof und Politik – Häuser“.
* Open cases now: desktop 1,686, tablet 1,546, phone 1,801. New cases from other merges of the day are in the lists (law buttons in „Hof und Politik – Welten“ 5 pixels apart, D2).
