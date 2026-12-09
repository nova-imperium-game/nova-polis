# Bildschirmfotos der Studie

Stand: 9. Dezember 2026, Stufe 12 (alles freigeschaltet), Tipps aus, reduzierte Bewegung.

| Ordner | Gerät | Größe | Bilder |
|---|---|---|---|
| `d/` | Desktop | 1400 × 900 | 159 |
| `t/` | Tablet | 820 × 1180 | 153 |
| `m/` | Handy | 390 × 800 | 158 |

Je Gerät: die Karte, jeder Knopf der Kopf- und Tableiste (Menüs, Aufklapplisten, Ansichten), jedes
Fenster des Menüs mit jedem Reiter, 35 Detailfenster (alle, die ein Fenster des Menüs über
„dtopen“ öffnet), jeder Schieberegler auf Minimum und Maximum, der Schieber (zu, offen, jeder
Reiter) und die Auswahlkarte „Einfluss“.

`manifest.json` nennt je Bild Titel, Datei, einen Hash über DOM und CSS und den Klickpfad
(`steps`), mit dem Tests dieselbe Ansicht erreichen.

Neu erzeugen:

```sh
bash studie-v3/quellen/mk.sh
for d in d t m; do node studie-v3/metrik/screenshots.js $d; done
python3 -I studie-v3/metrik/screenshots_webp.py
```

Ein Bild wird nur ersetzt, wenn sich der Hash ändert; die Sternkarte bewegt sich zwischen zwei
Läufen leicht, ihre Pixel werden deshalb nicht verglichen. Bei 19 von 159 Desktop-Ansichten
ändert sich der Hash auch ohne Änderung der Studie (lebende Inhalte), sie werden bei jedem Lauf
neu geschrieben.

Nicht erfasst: Hover- und Fokuszustände (dafür der Bauteilkatalog), Detailfenster, die nur aus
Detailfenstern oder von der Karte aus erreichbar sind, Stufen unter 12, der Zeitregler der
Schlacht.
