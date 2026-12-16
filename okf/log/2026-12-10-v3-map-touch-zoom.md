---
type: log-entry
x-polis-date: 2026-12-10T06:30:00Z
x-polis-kind: Decision and code
---

The owner decided on 2026-12-10 that on touch devices a map starts larger and can be zoomed and moved with the finger, so that its fields reach 44 pixels (rule D26 of the [design system](/features/v3-design-system.md)) **[E]**.

* `jsP5karte.txt`: on touch devices (`pointer:coarse`) a map (`data-karte`) sits in a frame that scrolls with the finger; it starts as wide as before (the frame, at most 600 pixels) but never narrower than 470 pixels, so a hex field is at least 44 pixels **[V]**. Two buttons above the map („Karte verkleinern“, „Karte vergrößern“) and a two-finger pinch zoom in three steps (1, 1.4, 1.8) **[V]**. Zoom and position stay when the window is redrawn.
* The army tokens on the Bodenkrieg map have an invisible hit circle of 44 pixels.
* Result: D26 has no case left; phone fields 44 pixels, tablet 57. 27 regression tests green.
* Variance of the measure again: on desktop the two D9 cases in the jump gate window are back, on tablet the two D1 and one D12 cases of the last run are gone.
* Open cases now: desktop 1,591, tablet 1,456, phone 1,627.
