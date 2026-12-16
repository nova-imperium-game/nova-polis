---
type: log-entry
x-polis-date: 2026-12-10T09:40:00Z
x-polis-kind: Fix
---

Phase 5, all rules to zero, third block: target size D1 and name, role, value D23.

* D1: the help mark is 24 × 24 pixels; band counter, select boxes and the world strip header buttons are at least 24 high. Checkboxes and radio buttons are 18 pixels and count together with their label, which is at least 24 high (44 on touch) **[V]**; a checkbox alone in a table cell is 24 (44 on touch), sliders are 44 high on touch.
* D1 test: a checkbox or radio button inside a label is measured by the label box (WCAG 2.5.8 counts the label as part of the target); name links inside guild chips count as inline links.
* D23 (WCAG 2.5.3): a button with visible text and an aria-label now has a name that starts with the visible text („Nox 62k 49k 9.800 – Nox öffnen“), so voice control hits what is shown. Inline parts in flex and grid buttons get a space between them, so the name does not run words together.
* D23: the situation line in the lower band has no aria-label any more; its name is its content and aria-expanded says whether the sheet is open. Research tree nodes are named „<name> <kind> als Ziel“.
* Result: D1 and D23 have no case left on any device. 27 regression tests green.
* Open cases now: desktop 162, tablet 158, phone 249.
