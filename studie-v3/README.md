# V3-Studie: Quellen, Messung und Tests

Stand 9. Dezember 2026. Live-Fassung der Studie: https://claude.ai/artifact/3q3KWeJVNDjhxizqa9SbVT
(Artifact `16e76852-a52c-4e4f-b82c-a2c5a01836c2`, zuletzt veröffentlichte Version `1796833187-c6ab`).
Die alte klickbare Studie (Artifact `30427833-…`) wird nicht mehr neu veröffentlicht.

Die Entscheidungen und offenen Punkte stehen im OKF dieses Repos:
`okf/features/v3-study-ideas.md` (Abschnitte 1 bis 85), `okf/features/v3-design-system.md`,
`okf/features/v3-interplay-matrix.md`, `okf/features/v3-study-status.md`, `okf/open-points.md`.

## Inhalt

- `quellen/`: die Teile der Studie. `build.sh` fügt sie in fester Reihenfolge zu `full.html`
  zusammen und ersetzt danach einige Stellen (Einflussmodell). `mk.sh` baut, prüft die Syntax und
  erzeugt `full_t.html` mit dem Testzugang `window.__d`. Die Skripte erwarten die Dateien unter
  `/home/user/work`; an einem anderen Ort den Pfad in `build.sh` und `mk.sh` anpassen.
- `metrik/`: Szenarien (`szenarien.js`, 54 Stück, jedes mit Anforderung `req`), Überblicksfragen
  (`fragen.js`), Messung (`messen.js`, `ueberblick.js`), Abdeckung der Anforderungen
  (`abdeckung.js`, `anforderungen.json`), Designregeln D1 bis D12 (`designregeln.js`,
  `designtest.js`), Deckkraft über Zoom (`zoomtest.js`), Zusammenspiel der Systeme
  (`zusammenspiel.js`) und die letzten Ergebnisse als JSON.
- `tests/`: die Regressionstests der Studie (Playwright, gegen `full_t.html`), `reg.sh` startet
  die Liste, `x3.js` muss „still missing []“ ausgeben, `drv.js` ist der Treiber für einzelne
  Klickfolgen. Sie erwarten die Skripte unter `/tmp` und die Studie unter `/home/user/work`.
- `designsystem-und-zusammenspiel.md`: deutsche Fassung von Designsystem, Abdeckung und Matrix.

## Veröffentlichen

`node dev/build-study.mjs <full.html> <ziel/index.html>` bettet die Studie für das Artifact ein;
danach wird `index.html` als neue Version des Artifacts veröffentlicht.

Alle Zahlen in der Studie sind Beispielwerte.
