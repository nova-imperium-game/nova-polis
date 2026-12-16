---
type: log-entry
x-polis-date: 2026-12-10T02:30:00Z
x-polis-kind: Fix
---

Phase 5, last part of fix 1 (common components, [the evaluation](/design/evaluation.md) §4): the 76 option buttons in `.pof` (40 places in politics, laws, offices, trade and inventory) belonged to no component ([inventory](/design/inventory.md)).

* `studie-v3/quellen/jsP5wahl.txt` sorts each group at run time: with a chosen button (`.on`) it is a [segmented control](/design/components/segmented-control.md) (`role=group`, `aria-pressed`, so the choice no longer shows by colour alone, WCAG 1.4.1 and 4.1.2); otherwise its buttons are small buttons (`.btn.small`). The gap of the group is 8 instead of 5 pixels (D2).
* D2 cases: desktop 73, tablet 74, phone 76 fewer. As normal buttons the labels are now checked by D8: 14 labels with more than four words became visible per device („Als Vorlage für neue Schiffe“, „Beginnen · Chance 46 %“); they are in the lists for the single places.
* A first version wrote the class even when it was already set; the mutation observer then woke itself in a loop and the page hung. Only real changes are written now (same in the tab and main button scripts).
* Open cases now: desktop 1,621, tablet 1,480, phone 1,737.
