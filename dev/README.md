# Dev-Steuerung für die V3-Studie

**Nur für Entwicklung.** Nichts davon gehört in einen Production-Build des Spiels; das Hauptrepo
prüft das mit einem CI-Test (siehe `okf/log/2026-12-08-dev-control-bridge.md` dort).

- `nova-dev-bridge.js` – `window.NovaDev`: `entities()` (alle Dinge auf der Karte mit stabiler Id, Beschreibung und
  Zoomstufen close/mid/max), `ui()` (alle klickbaren Elemente mit Id), `state()`, `exec(op, args)`.
  Zoom und Verschieben laufen über echte Mausrad- bzw. Pointer-Ereignisse, also denselben Weg wie beim Spieler.
- `run.mjs` – öffnet die Studie in Playwright (Chromium) mit eingebauter Bridge. `STUDY=<pfad>` wählt die Datei,
  Standard `/mnt/project-files/v3-studie/index.html`. Video: `openStudy({video: 'ordner'})`.
- `build-study.mjs <studie.html> <aus.html>` – schreibt die Studie mit eingebauter Bridge (für die Live-Kopie im Artifact).
- `test-zoom-ship-near-planet.mjs` – Test zu Issue #28, rot, bis der Bug behoben ist.

Die Studie hält ihren Zustand in einer Funktion; die Bridge wird deshalb vor das schließende `boot();` eingefügt.

## Live folgen im Artifact

Die Live-Kopie deklariert `db`. Befehle: Dokument in `devq/<id>` mit `{ts: <ms>, op, args}`; die offene Seite führt sie
sichtbar aus und schreibt `devr/<id>` mit `{json}`. Ops: `entities, ui, state, zoomTo, click, fill, clickEntity, pickAt, cursor`.

## Since 2026-12-08 (one thread owns study and bridge)

- More commands: `clickAt{x,y}`, `holdFleet{id,progress}` (test help), `closeUp{id}`, `leaveCloseUp`, `key{key}`, `say{text}` (caption for a watcher), `wait{ms}`, `run{steps:[{op,args,optional,pause}]}`, `demo{name,fast}`.
- `click` also finds by pattern: `{idLike, label, description}` (regular expressions) or `{any:[...]}`; of several matches the uncovered one nearest the middle wins.
- New ids: `field:N` (fields of the surface in the build view), `selact:<action>` (rows of the selection), `mothership:<id>`. Fleets carry `planned` (dashed, not started, takes no click) and `progress`.
- The button "KI-Vorführung" (bottom right, only in the dev copy) plays the tour: world, building, upgrade, Aschenkrone, mothership. `node dev/test-tour.mjs` checks it.
- Design issue #28 is fixed in the study: a click on a ship in front of a world selects the ship, the wheel on a world is not taken by a convoy's close-up. `test-zoom-ship-near-planet.mjs` is green.
