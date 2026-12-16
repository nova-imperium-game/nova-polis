---
type: log-entry
x-polis-date: 2026-12-10T00:45:00Z
x-polis-kind: Code
---

Phase 5 of the design work (the owner, 2026-12-09: generic tests first, then fixes): every automatable rule of the [design system](/features/v3-design-system.md) is now a test over all views of the screenshot manifest.

* `studie-v3/metrik/regeltest.js` reads the results of `bewertung.js` and checks 18 rules (D1 to D6, D8 to D12, D14 to D19, D23, D24). Each finding is a case: rule, view and wording without numbers. Open cases: desktop 1,822, tablet 3,554, phone 3,780, in `regeln-offen-{d,t,m}.json`.
* **[V]** The list works as a ratchet: a new case (regression) turns the test red, and so does a fixed case that is still on the list. `--streng` turns a rule red for every finding, for working on one rule.
* `bewertung.js` was not reliable: a browser crash made all later views fail (12 to 19 per device in the evaluation of 2026-12-09), and a failed rule check silently dropped all findings D1 to D12 of a view. It now restarts the browser, repeats once and reports a view that still fails. It runs in parts (`TEIL=k/n`), with the fixed clock and seeded random of the screenshots; two desktop runs gave the same cases.
* The counts in [the evaluation](/design/evaluation.md) are from the earlier, incomplete run; they are replaced when the fixes start.
