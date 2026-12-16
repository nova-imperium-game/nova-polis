---
type: log-entry
x-polis-date: 2026-12-09T23:55:00Z
x-polis-kind: Fix
x-polis-issues: [37]
---

Issue #37. The owner (2026-12-09): since the morning update for the phone (graphics levels, entry 2026-12-09-v3-graphics-quality), rotating the planet in the build view stutters, even on strong hardware, at the levels "Niedrig" and "Hoch".

* Cause found in code: since that update the surface canvas (`sf3d`, `studie-v3/quellen/jsM.txt`) used a smaller size while moving (`mv` 1.2 / 0.9 / 0.7) and the full size 160 ms after the last move. Each pause in a drag re-allocated the canvas twice (for example 750 and 1000 px at level low) and the picture jumped between coarse and sharp. Measured with a script: 10 re-allocations in 4 drag pauses at level low, 0 after the fix.
* Fix: the canvas keeps the size of its level while moving; moving only drops details (coarse city mesh, no window lights). The `mv` values are removed from the level table (`jsB.txt`).
* Regression test `studie-v3/tests/dr.js` (in `reg.sh`): four drags with pauses on a fixed page clock, at all three levels; the canvas width must never change. Fails on the old code at every level (1 to 3 re-allocations), passes after the fix.
* Not proven: whether this is the whole stutter on the owner's hardware. The test container has no GPU; its software compositor limits every view to about 5 frames per second, the same for all levels and for the builds before and after this change. There one redraw of the planet canvas takes about 12 ms of JavaScript; per frame JavaScript is about 40 % planet canvas, the rest effects, jets and the star map behind the semi-transparent disc.
