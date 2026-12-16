---
type: log-entry
x-polis-date: 2026-12-10T01:30:00Z
x-polis-kind: Fix
---

First fixes of phase 5 (the owner, 2026-12-09: tests first, then fixes; order from [the evaluation](/design/evaluation.md) §4), measured with `studie-v3/metrik/regeltest.js` over all views.

* Tab bar ([component](/design/components/tab-bar.md)): every tab bar follows the ARIA pattern „Tabs“ (`jsP5reiter.txt`): roles, `aria-selected`, one tab in the tab order, arrow keys, Home and End. D23 `aria-required-children`: 13 cases fewer on each device.
* Button ([component](/design/components/button.md)): on touch devices every control is at least 44 pixels high (D1). D1 cases: tablet 1,965 to 93, phone 1,914 to 67. Checked on screenshots of the phone; a first version that also made buttons `inline-flex` broke the text of list cards and was dropped.
* New cases taken into the lists on purpose: on the tablet the band now reads as one row of four buttons (D5, 6 views) and two stacked buttons stand 5 pixels apart (D2); both are left for the phone layout and the single places.
* The ratchet also caught changes of other merges on the same day: the law windows (two `.btn.small` of 34 pixels, fixed by making the 44-pixel floor `!important`) and the phone menu „Mehr“ (stacked rows 6 pixels apart, D2, open).
* Open cases now: desktop 1,708, tablet 1,567, phone 1,820 (before: 1,822, 3,554, 3,780).
