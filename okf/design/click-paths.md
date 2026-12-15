---
type: Report
title: Click paths of the v3 study (2026-12-10)
description: Whether the scenario click paths are optimal - how clicks and ideal clicks are counted, what was wrong in the measure, what was fixed, the gaps left and the questions to the owner.
tags: [v3, design, ux, scenarios]
status: draft
generated: { by: "agent:claude", at: "2026-12-10T11:29:54Z" }
---

# Click paths of the v3 study

Part of the [design system of v3](/features/v3-design-system.md). Basis:
the 73 scenarios in `studie-v3/metrik/szenarien.js`, counted by
`messen.js`, results in `stand-szenarien.json`.

* **[E]** (owner, 2026-12-09) Whether the click paths are optimal is
  checked as a step of its own after the design fixes, starting from the
  scenario paths, not from the screenshot paths.

## 0. The click limit

* **[E]** (owner, 2026-12-10) No action takes more than 4 clicks: the
  first goes into the menu, the second into the overview, the third into
  the detail view, the fourth is the action. This holds for every
  action, without exception.
* **[E]** (owner, 2026-12-10) Shorter paths are for the most important
  and most frequent actions of the game, for example through the band
  („Schieber“) or the time line in 2 clicks. A list of these scenarios
  is fixed.
* **[V]** Test: `studie-v3/metrik/klickgrenze.js` reads the last result
  of `messen.js` and `klickgrenze.json`. Clicks are counted up to the
  place of the decision, so the limit is 3 there (the action is the
  4th); the fast list has 2 (the action is the 3rd). Red for a scenario
  above the limit that is not listed under `offen`, for a listed one
  that now holds the limit, for a failed scenario and for a fast
  scenario above 2. It runs in the CI job „Format, update log and OKF v0.3“ and
  at the end of every full `messen.js` run.
* **[V]** Proposed fast list (23 scenarios, all at 2 or less today): the
  day start (desktop, phone, new player), the attack on Nox, the band
  list, „später“ and the phone band, the six top rows of „Braucht
  dich“, the time line, the own flight, building a mine and a workshop,
  energy, a full store, building ships, research, the own world on the
  map, a battle on the map. **[U]** to be confirmed by the owner.
* Above the limit on 2026-12-10: angreifen, belagern, bericht-lesen,
  gilde-mission, gesetzesflut, leuchtfeuer (5 clicks each). All six
  hold the limit since the changes of section 6; `offen` is empty.

## 1. How clicks are counted

* A click is a click from the start view (stage 12, map, band closed) to
  the place where the decision is taken. The click on the choice itself
  does not count.
* `ideal` is set by hand per scenario **[V]**. There is no rule behind
  it yet; see question 1.
* **[V]** Before 2026-12-10 two step kinds were models, not clicks:
  `win` opened a window directly and counted 2, `sys` flies the map to a
  system and counts 2. `win` now clicks „MENÜ“ and the entry and fails
  if the menu has no entry. `sys` is still a model (question 3).

## 2. Findings and fixes of 2026-12-10

| Finding | Scenarios | Change | Clicks |
|---|---|---|---|
| The measure took a longer path than the study offers: band open, tab „Braucht dich“, row. The counter „N weitere“ of the closed band opens the list directly. | aufstand, forderung, meldungen, erbstreit, piraten, haus-bittet, nachschub, route-gepluendert, gildenabgabe | **[V]** scenario path fixed | 3 → 2 (3 for the last three, see 3) |
| Window not in the menu, counted as 2 clicks. „Astronomie und Horizont“ is a button in the map bar. | astronomie, dyson-freigabe | **[V]** scenario path fixed | 2 → 1 |
| Window not in the menu at all; the player reaches „Einfluss und Korridore“ only from a system card. | einfluss-umstritten, leuchtfeuer | **[V]** scenario path made honest | 2 → 3, 3 → 4 |
| Own flight in the time line said only „Ein Vorgang in deinem Reich“; „Öffnen“ led to the command centre, whose flight rows cannot be clicked. | konvoi | **[V]** the row opens like the others with from, to, arrival, cargo, ships, „Zurückrufen“ and „Auf der Karte zeigen“ (`quellen/jsPfadflug.txt`); an opened row scrolls fully into view | failed → 2, score 0 → 87 |
| The fleet card showed cargo as a time („3:20:00 Promethium“). | (konvoi via map) | **[V]** number format | - |

Full run after the fixes: 85.2 of 100 (before 83.5), success 100 %
(before 99 %), 0 scenarios under 60.

## 3. Gaps left

All remaining scenarios are at most 1 click above `ideal` (22 of 73).
They fall into five groups. None is changed yet, because each one is a
design choice.

1. **Content in a tab or row of a menu window** (window 2 + tab or row
   1): thronfolge, gesetz-verwaltung, rat, mission, reich-vergleich,
   gilde-mission, gesetzesflut. **[V]** Recommendation: accept and set
   `ideal` by rule (question 1), not with deep links in the menu.
2. **Map navigation to a foreign system**: ausspaehen, angreifen,
   belagern, erkunden, ring-ausbauen, eigene-welt-karte,
   einfluss-umstritten, leuchtfeuer. The 2 clicks for flying there are a
   model; the study has no search or coordinate field. **[U]** question
   3.
3. **Behind „N weitere führt der Rat“**: nachschub, route-gepluendert,
   gildenabgabe sit in the folded group of the „Braucht dich“ list
   (at most seven lines). One more click is the price of that limit.
   **[V]** Recommendation: accept.
4. **Band tab other than the default**: astrophagen (tab „Universum“),
   bericht-lesen (tab „Berichte“ and „Bericht öffnen“). The band always
   opens on „Zeitleiste“. **[U]** question 2.
5. **Single paths**: ware-fehlt (world, „Bauen“, „Werkzeug fehlt“).
   **[V]** accept.

Scenarios below their `ideal` (tagesbeginn, tagesbeginn-handy,
erster-schritt, menue-finden, gegenstand, flotte-haltung, astronomie,
dyson-freigabe) show that `ideal` is set too high there **[V]**.

## 4. Questions to the owner

1. Answered on 2026-12-10 by the click limit (section 0) and section 6.
2. Answered: reports open in a window of their own (section 6).
3. Answered: an overview „Ziele“ in the menu (section 6). Flying to a
   system on the map is still counted as a model where a scenario starts
   on the map.
4. Answered: yes, under „Reich“.

## 6. Changes for the limit (2026-12-10)

* **[E]** (owner, 2026-12-10) Tabs: the overview of a window shows the
  detail rows directly; the tabs stay for browsing. Built for „Hof und
  Politik“ (laws on „Lage“) and „Gilde“ (calls on „Übersicht“).
* **[E]** (owner, 2026-12-10) „Mein Menü“: the menu shows the tabs of
  the windows only while it is being adapted („Menü anpassen“). Each tab
  then has two markers: one pins it into „Mein Menü“, the other shows it
  always under its window. A tick „Alle Reiter immer zeigen“ under
  „Menü anpassen“ shows all tabs always. The same on computer and
  phone. This replaces the earlier menu with all tabs always shown and
  the phone menu without tabs (both 2026-12-10).
* **[V]** Markers are a pin and an eye next to each tab chip; the
  choices are kept in the browser (`localStorage`). The design rule
  measure covers the default menu, not the adapting mode.
* **[E]** (owner, 2026-12-10) A player reaches a foreign system through
  an overview „Ziele“ in the menu: known foreign worlds (enemies first,
  then worlds with a report), owner, report age, flight time and
  „Angreifen“, „Belagern“, „Ausspähen“ per row.
* **[E]** (owner, 2026-12-10) Detail reports open in a window of their
  own, so the list is not overloaded. **[V]** A row under „Berichte“
  in the band opens the report window at once instead of folding out a
  summary first.
* **[E]** (owner, 2026-12-10) „Einfluss und Korridore“ is a menu entry
  under „Reich“.
* Code: `studie-v3/quellen/jsPfadmenu.txt`. Full run: 85.7, no scenario
  above 4 clicks.

## 5. Not measured

* Discoverability: the counter „N weitere“ is the shortest path but is
  small text in the band; whether players find it is not measured.
* Paths on the tablet; the phone only in three scenarios.
