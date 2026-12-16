---
type: log-entry
x-polis-date: 2026-12-10T08:20:00Z
x-polis-kind: Fix
---

Phase 5, all rules to zero, second block: duplicated information D9 and type D12.

* D9: the closed lexicon lay only outside the screen and was read in every view (and reachable by keyboard and screen reader); its content is now hidden until it opens. That was 107 of 171 cases on desktop.
* D9: about 20 texts reworded where one view said the same twice, for example the description of a house (portrait card and paragraph), the decision line of a proposal (now „annehmen, aufschieben oder ablehnen“ instead of the title), the caption of the jump gate scene, the reputation rows of unknown owners, the herald ticker (now prices only; the headlines stand in the news list, the second copy of the running text is hidden from screen readers).
* D9 test: a list row is any repeated row component (lock list, rights per rank, choice list, social rows, care rows), not only rows with the same class names **[V]**.
* D12: type scale 12, 14, 17, 20, 26, 34 pixels **[V]** in the [tokens](/design/tokens.md); the build maps every fixed font size of the sources onto it, `<small>` without its own size is 12 or 14 pixels.
* The menu chips of the click path work got 8 pixel gaps, an equal width grid, a border with 3:1 contrast and a visible focus.
* Result: D12 has no case left; D9 3 per device: the market name in the market list and in the reputation list (Handel, Märkte), and the forced labour on Golgatha in the „Warum?“ box and in the chronicle **[U]**. New: D24 two cut-off guild calls (from the click path work). 27 regression tests green.
* Open cases now: desktop 313, tablet 293, phone 355.
