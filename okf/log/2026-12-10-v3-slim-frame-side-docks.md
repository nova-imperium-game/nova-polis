---
type: log-entry
x-polis-date: 2026-12-10T13:30:00Z
x-polis-kind: Decision
x-polis-issues: [80]
---

Slim frame with side docks (owner, 2026-12-10 **[E]** (#80): frame only top and bottom, world strip and lexicon tab go, docks left and right with stacked windows like Obsidian, minimised windows in the docks; the owner took every recommendation of the review). Built in `studie-v3/quellen/jsP6dock.txt`, see [side dock](/design/components/side-dock.md).

* World strip `#strip`, lexicon tab `#lex` and the row of minimised windows `#minrow` are gone. The lexicon is a normal window from the menu and from every help mark, it can be docked, undocked and closed.
* Header without the brand button (it duplicated the home button of the map), animation and info (both in the menu or the settings) **[E]** (#80).
* The pin of a window means „Andocken“ (left or right), docked windows stay after login; the old favourite „minimised after login“ is gone **[E]** (#80).
* Map tools `#tl` are content of the map with their own limit; D27 is a ratchet on the largest count the frame can reach: desktop 18, tablet 12, phone 13; map tools 7, 6, 7 **[V]** (was 30, 23, 20).
* Phone: the bottom bar is filled from the docks, the fixed Welten tab is gone; minimised windows under „Mehr“ **[E]** (#80).
* First start: world list docked left, folded, on computer and tablet; on the phone no dock **[E]** (owner, 2026-12-10). The world list is also a menu window („Weltenliste“) **[V]**.
* Click paths ignore shortcuts (docks, world list) and go through the menu; a path that is then too long is bad and the menu path must get shorter (owner, 2026-12-10 **[E]** (#80)). Through the menu six world scenarios were too long (mine, workshop, ships 5 clicks with the action, missing tool 6, energy and full store 3 to the place).
* The owner chose (2026-12-10 **[E]** (#80)): situation band and map are normal paths; own worlds in the menu with „Bauen“ and „Schiffsbau“; alerts for energy and full store as a quick way. Built `jsP6welt.txt` **[V]**: column „Welten“ at the top of the menu, computer and phone alike, with the active world and worlds with an alert (at most four, the rest under „Alle Welten“); an alert („Energie fehlt“, „Lager voll“, „Angriff“) is a third button in the row. Not in the situation band: it shows at most seven rows and all seven are targets of quick-list scenarios, so a new row would push one out. Now all 73 scenarios stay within 4 clicks and the quick list holds (mine, workshop, ships, energy, full store 2 clicks to the place; missing tool 3).
* `metrik/bewertung.js` measures the last visible window in `#wins` (docked windows hidden on the phone stay there). Map clicks at fixed points in `messen.js` follow the centre of the free area.
