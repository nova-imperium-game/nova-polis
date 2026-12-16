---
type: log-entry
x-polis-date: 2026-12-09T22:20:00Z
x-polis-kind: Code
---

Screenshots of every view of the v3 interface study, as the owner asked (2026-12-09), as the basis for evaluating the study against the [design system](/features/v3-design-system.md).

* **[E]** (owner, 2026-12-09) Desktop, tablet and phone; compressed and in Git, without Git LFS.
* **[V]** 470 WebP images (quality 80, 24 MB) in `studie-v3/screenshots/`, each with its click path in `manifest.json`: map, every button of the top and tab bar, every window of the menu with every tab, 35 detail windows, every range slider at minimum and maximum, the band, a selection card. Stage 12, tips off, reduced motion, fixed clock.
* **[V]** An image is replaced only when a hash over the DOM (without canvas) and the CSS of its view changes, so a rerun does not grow the history with the moving star map.
* **[U]** Not covered: hover and focus states, detail windows reachable only from detail windows or the map, stages below 12, the battle timeline.
