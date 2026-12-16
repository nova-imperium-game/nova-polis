---
type: log-entry
x-polis-date: 2026-12-10T07:30:00Z
x-polis-kind: Fix
---

Phase 5, all rules to zero (owner, 2026-12-10: the design guidelines are applied before the real implementation is discussed **[E]**). First block, spacing D2 and D3, in `newcss.txt`:

* Buttons touch (0) or stand 8, 12 or 16 pixels apart. Before, many containers used 2, 4, 5, 6 or 10 pixels: tab bars and the world switcher now have no gap (their buttons touch, as in a segmented control), action rows and social rows 12, lists of choices, chips, option rows and the many inline groups 8. The counter `− 5 +` uses 8 pixels and a 24 pixel number, so the buttons stand 40 apart.
* Inline buttons in table cells and plain blocks get 5 pixels on top of the space between words.
* D3 now applies to gaps up to 48 pixels **[V]**: a larger gap comes from alignment (a button at the other end of a row), not from spacing.
* The research tree and the trail map are maps under D26 (`data-karte="baum"`, `"spur"`); the touch zoom of `jsP5karte.txt` stays on the hex map.
* Result: D2 and D3 have no case left on any device (before 934 on desktop, 911 on tablet, 949 on phone). No new case in other rules, 27 regression tests green.
* Open cases now: desktop 654, tablet 544, phone 677.
