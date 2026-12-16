---
type: log-entry
x-polis-date: 2026-12-09T07:39:00Z
x-polis-kind: Decision
x-polis-issues: [904]
---

Issue #904. The owner (2026-12-09): the planet build view of the V3 study is terrible on a phone, with graphics glitches and stutter; reduce quality and effects on weak devices.

Measured with an emulated Pixel 7 (CPU only, no GPU): 156 ms per frame at device pixel ratio 2.6, 63 ms at ratio 1. The JavaScript profile is flat (96 % native raster and composite), so the cost is the pixel count. Glitch cause [V]: the surface canvas took its size from the live zoom factor, so every zoom step re-allocated a canvas of up to 1,830 px and cleared it.

* **[V]** Three graphics levels: 0 high, 1 medium, 2 low (device pixel ratio cap 2 / 1.5 / 1, surface canvas scale 2.2 / 1.5 / 1.0 and 1.2 / 0.9 / 0.7 while moving, effects canvas 1 / 0.7 / 0.4, clouds 100 / 70 / 40 %, level 2 also draws at most 30 frames per second, no window lights and the coarse city mesh).
* **[V]** Auto (default): a start level from the device (4 or fewer cores, 3 GB or less memory: low; touch screen: medium; else high), then one level down when the frame time stays above 38 ms for 2.5 s. It never goes back up in a session (no flapping). The option "Grafikqualität" (Auto, Hoch, Mittel, Niedrig) in the options window pins a level; it is kept per device (localStorage nova-v3m-q, or ?q=h|m|l).
* **[V]** The surface canvas size moves in steps of 0.25 scale, so a pinch zoom no longer re-allocates it each frame.
* Measured after (same emulation): level low 65 ms per frame at ratio 2.6, auto reaches level 2 on its own. No GPU in the test, so the absolute numbers only compare with each other.
* The study is not part of the game code and has no deterministic test in the CI gate; the study files live in the project files (v3-studie/).
