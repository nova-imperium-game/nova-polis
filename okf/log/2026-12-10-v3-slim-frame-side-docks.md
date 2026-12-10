---
type: log-entry
date: 2026-12-10T13:30
kind: Decision
---

Slim frame with side docks (owner, 2026-12-10 **[E]**: frame only top and bottom, world strip and lexicon tab go, docks left and right with stacked windows like Obsidian, minimised windows in the docks; the owner took every recommendation of the review). Built in `studie-v3/quellen/jsP6dock.txt`, see [side dock](/design/components/side-dock.md).

* World strip `#strip`, lexicon tab `#lex` and the row of minimised windows `#minrow` are gone. The lexicon is a normal window from the menu and from every help mark, it can be docked, undocked and closed.
* Header without the brand button (it duplicated the home button of the map), animation and info (both in the menu or the settings) **[E]**.
* The pin of a window means „Andocken“ (left or right), docked windows stay after login; the old favourite „minimised after login“ is gone **[E]**.
* Map tools `#tl` are content of the map with their own limit; D27 is a ratchet on the largest count the frame can reach: desktop 18, tablet 12, phone 13; map tools 7, 6, 7 **[V]** (was 30, 23, 20).
* Phone: the bottom bar is filled from the docks, the fixed Welten tab is gone; minimised windows under „Mehr“ **[E]**.
* First start: world list docked left, folded, on computer and tablet; on the phone no dock **[E]** (owner, 2026-12-10). The world list is also a menu window („Weltenliste“) **[V]**.
* Click paths ignore shortcuts (docks, world list) and go through the menu; a path that is then too long is bad and the menu path must get shorter (owner, 2026-12-10 **[E]**). Measured: six world scenarios are too long through the menu (mine, workshop, ships, missing tool, energy, full store); open, see [open points](/open-points.md).
* `metrik/bewertung.js` measures the last visible window in `#wins` (docked windows hidden on the phone stay there). Map clicks at fixed points in `messen.js` follow the centre of the free area.
