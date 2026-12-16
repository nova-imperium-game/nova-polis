---
type: log-entry
x-polis-date: 2026-12-10T03:30:00Z
x-polis-kind: Fix
---

Phase 5, fix 2 (phone layout, [the evaluation](/design/evaluation.md) §4 and findings S1, S2):

* Window titles (S2): on the phone a title wraps to at most two lines instead of breaking off after about twelve characters (`newcss.txt`). With four buttons of 44 pixels the title still had only about 140 pixels, so pin and minimise moved into a menu „Weitere Fensteraktionen“ (⋯) next to help and close (`jsP5kopf.txt`, [window header](/design/components/window-header.md)). **[V]** Asked the owner on 2026-12-10 which way he wants; the menu is the recommended option and in place until he decides **[U]**.
* Tab bars (S1): a fade at the edge shows that a tab bar goes on, and the selected tab is scrolled into view ([tab bar](/design/components/tab-bar.md)).
* D24 cut-off text on the phone: 164 to 85 cases. The first version of the ⋯ had its own font size and so added a size to 39 views (D12); it now uses the size of the other header buttons.
* `regeltest.js`: a finding with a list of values („8 Schriftgrößen: 10, 11, …“) is the same case whatever the number of values, so one more size in a view no longer reads as a new case.
* Open cases now: desktop 1,621, tablet 1,481, phone 1,660.
