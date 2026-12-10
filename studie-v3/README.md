# V3-Studie: Quellen, Messung und Tests

Stand 9. Dezember 2026. Live-Fassung der Studie: https://claude.ai/artifact/L2eeFyY4bNcBcwfYVjmHwE
(Artifact `9a189385-4483-4e91-a86d-3a33700b6449`, Version `1796863620-50cc`, Gesetzesflut und geschlossene Kopplungen L01 bis L10). Sie ersetzt
das Artifact `16e76852-…` des früheren Kontos, das sich nicht mehr aktualisieren lässt.
Die alte klickbare Studie (Artifact `30427833-…`) wird nicht mehr neu veröffentlicht.

Die Entscheidungen und offenen Punkte stehen im OKF dieses Repos:
`okf/features/v3-study-ideas.md` (Abschnitte 1 bis 87), `okf/features/v3-design-system.md`,
`okf/features/v3-interplay-matrix.md`, `okf/features/v3-study-status.md`, `okf/open-points.md`.

## Inhalt

- `quellen/`: die Teile der Studie. `build.sh` fügt sie in fester Reihenfolge zu `full.html`
  zusammen, ersetzt danach einige Stellen (Einflussmodell) und kopiert die Medien dazu. `mk.sh`
  baut, prüft die Syntax und erzeugt `full_t.html` mit dem Testzugang `window.__d`. Beide laufen
  von jedem Ort aus: `bash studie-v3/quellen/mk.sh`. Die Ausgabe landet in `studie-v3/build/`
  (nicht eingecheckt, `OUT=<ordner>` setzt einen anderen Ort).
- `medien/`: Video und Standbild des Herolds, die die Studie lädt.
- `metrik/`: Szenarien (`szenarien.js`, 72 Stück, jedes mit Anforderung `req`; Ergebnis mit Klicks je Szenario in `stand-szenarien.json`), Überblicksfragen
  (`fragen.js`), Messung (`messen.js`, `ueberblick.js`), Abdeckung der Anforderungen
  (`abdeckung.js`, `anforderungen.json`), Designregeln (`designregeln.js`,
  `designtest.js`), Bauteil-Inventar (`inventar.js`, Desktop, Tablet `t`, Handy `m`), Deckkraft über Zoom (`zoomtest.js`), Zusammenspiel der Systeme
  (`zusammenspiel.js`) und die letzten Ergebnisse als JSON.
- `tests/`: die Regressionstests der Studie (Playwright, gegen `full_t.html`), `reg.sh` startet
  die Liste, `x3.js` muss „still missing []“ ausgeben, `drv.js` ist der Treiber für einzelne
  Klickfolgen. Sie laden `build/full_t.html`; Logs und Bilder landen in `build/out/`
  (`OUT=<ordner>` setzt einen anderen Ort).
- Voraussetzungen: Node mit Playwright und Chromium, Python 3, bash; für die Szenarienmessung
  `axe-core` (auflösbar über `require` oder per `AXE=<pfad zu axe.min.js>`).
- `metrik/bewertung.js` mit `proben.js` und `ansicht.js`: bewertet jede Ansicht der Bildschirmfotos
  nach den Regeln D1 bis D24 (axe-core, eigene Proben), Ergebnis in `stand-bewertung-{d,t,m}.json`.
  Feste Uhr und fester Zufall wie bei den Bildschirmfotos; mit `TEIL=k/n` in parallelen Teilen.
- `metrik/regeltest.js`: Tests je Regel über alle Ansichten. Jede Fundstelle ist ein Fall; offene Fälle
  stehen in `regeln-offen-{d,t,m}.json` und dürfen nur weniger werden. Beispiel Desktop in vier Teilen:
  `for k in 0 1 2 3; do TEIL=$k/4 node metrik/bewertung.js d build/bw/d$k.json & done; wait`, dann
  `node metrik/regeltest.js d build/bw/d?.json` (rot bei neuen oder behobenen, nicht gestrichenen Fällen),
  `--streng [D1,D4]` (rot bei jeder Fundstelle), `--stand` (Liste neu schreiben).
- `screenshots/`: Bildschirmfotos aller Ansichten für Desktop, Tablet und Handy (WebP) mit
  Klickpfaden; erzeugt von `metrik/screenshots.js` und `metrik/screenshots_webp.py`, siehe
  `screenshots/README.md`.
- `designsystem-und-zusammenspiel.md`: deutsche Fassung von Designsystem, Abdeckung und Matrix.

## Veröffentlichen

`node dev/build-study.mjs studie-v3/build/full.html <ziel/index.html>` bettet die Studie für das Artifact ein;
danach wird `index.html` mit den Dateien aus `medien/` als neue Version des Artifacts
veröffentlicht.

Alle Zahlen in der Studie sind Beispielwerte.
