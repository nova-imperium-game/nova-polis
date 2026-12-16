---
type: log-entry
x-polis-date: 2026-12-10T05:55:00Z
x-polis-kind: Decision and code
---

The owner decided on 2026-12-10 that the button rules D2, D5 and D6 do not apply to the fields of the Bodenkrieg hex map, and asked for a rule of its own with a minimum size of the fields **[E]**. New rule D26 „Map field“ in the [design system](/features/v3-design-system.md):

* A field of a map (marked `data-karte`) is at least 24 CSS pixels on its shorter side, 44 on touch devices, the same values as D1 **[V]**.
* D1 to D7 and D11 skip map fields; D3, D4, D7 and D11 are added to the owner's three because they measure the same button layout **[V]**.
* `designregeln.js` measures D26, `regeltest.js` lists it; the hex map of the Bodenkrieg carries `data-karte="hex"`.
* Result: the 17 cases of D2, D3, D5 and D6 on the map are gone on every device; on the phone the 7 D1 cases of the map fields are now D26 cases. New: tablet 1 case (fields 34 × 34), phone 7 cases (34 × 39); on desktop the fields are large enough. **[U]** How the map reaches 44 pixels on touch (zoom, fewer columns, scrolling) is open.
* The new run also shows variance of the measure that is not from this change: on desktop two D9 cases are gone, on tablet two D1 cases (13 × 13 in the slider bars „Funk“ and „Berichte“) and one D12 case are new.
* Open cases now: desktop 1,589, tablet 1,460, phone 1,634.
