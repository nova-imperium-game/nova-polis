---
type: log-entry
x-polis-date: 2026-12-10T12:35:00Z
x-polis-kind: Decision
---

Own limit for the app frame, and new screenshots of all views.

* The owner chose an own limit for the frame instead of an exception (owner, 2026-12-10). New rule D27 „Frame“ in the [design system](/features/v3-design-system.md): the fixed frame counts its buttons per device and does not count for D5 and D6. Its value stays open until the side docks are built **[U]**; until then it is a ratchet on today's count: desktop 30, tablet 23, phone 20.
* An open menu in the header and the open situation sheet are content, not frame: they count for D6. Before, the D6 mark on the header and the band also hid them.
* New screenshots of every view on all three devices after the menu rework (desktop 169, tablet 163, phone 168). The note „Tipps sind aus“ no longer covers every picture.
* Fixed on the way: 8 pixel gaps in the new overview „Ziele“ (D3), 24 pixel high links in table cells (D1 on the phone).
* Result: no open case on any device. 27 regression tests and the click limit green.
