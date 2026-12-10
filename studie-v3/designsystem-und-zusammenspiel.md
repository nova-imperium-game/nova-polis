# V3-Studie: Designsystem, Abdeckung der Anforderungen, Zusammenspiel der Systeme

Stand 9. Dezember 2026. Die englische Fassung liegt im OKF (`okf/features/v3-design-system.md`, `okf/features/v3-interplay-matrix.md`, Abschnitt 84 in `okf/features/v3-study-ideas.md`). Grenzwerte mit [V] sind Vorschläge von mir, keine Festlegungen.

## 1. Designsystem: jede Regel hat einen Test

Die Tests liegen bei der Studie unter `v3-studie/metrik/` (`designregeln.js`, `designtest.js`, `zoomtest.js`, dazu `messen.js` am Ort jeder Entscheidung). Sie laufen mit festem Bildschirm (1400 × 900 und 390 × 800) und festem Stand der Studie, also liefert derselbe Bau dieselbe Liste von Orten.

### Quellen

- WCAG 2.2, Kriterium 2.5.8: ein Ziel ist mindestens 24 × 24 CSS-Pixel groß, kleiner nur mit genug Abstand, Links im Satz sind ausgenommen. https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum
- WCAG 2.2, Kriterium 2.5.5: 44 × 44 CSS-Pixel, hier für das Handy genutzt.
- axe-core, Regel `target-size`. https://dequeuniversity.com/rules/axe/4.8/target-size
- Carbon Design System: ein Hauptknopf je Seite, Gruppen aus zwei oder drei Knöpfen, darüber ein Menü, gleiche Breite in der Gruppe. https://carbondesignsystem.com/components/button/usage
- Nielsen Norman Group: eine Konvention durchhalten, die Beschriftung nennt die Handlung, eine gefährliche Handlung ist nie die Vorgabe. https://www.nngroup.com/articles/ok-cancel-or-cancel-ok/

### Regeln

| Nr. | Regel | Grenze | Test |
|---|---|---|---|
| D1 | Größe des Ziels | Knopf mindestens 24 × 24, auf dem Handy mindestens 44 hoch | Maße jedes sichtbaren Knopfs |
| D2 | Abstand | Nachbarn berühren sich (0) oder stehen mindestens 8 Pixel auseinander, nie 1 bis 7 | Lücke zwischen Nachbarn in Reihe und Stapel |
| D3 | Raster | Lücken in einer Reihe sind Vielfache von 4 [V] | Lücke modulo 4 |
| D4 | Ein Hauptknopf | höchstens ein hervorgehobener Knopf je Ansicht | Zählung |
| D5 | Anzahl in der Gruppe | höchstens 3 Knöpfe in einer Reihe, darüber Reiter, Umschalter oder Menü | Knöpfe mit gleichem Elternteil auf einer Zeile |
| D6 | Anzahl der Handlungen | Handlungsliste höchstens 7 Zeilen, Ansicht höchstens 24 Knöpfe [V] | Zählung |
| D7 | Platz des Hauptknopfs | in der Reihe am Ende, nie in der Mitte, in der Liste die erste Zeile | Position in der Reihe |
| D8 | Beschriftung | nennt die Handlung, kein bloßes „OK“, „Ja“, „Weiter“, höchstens 4 Wörter | Text des Knopfs |
| D9 | Keine doppelte Information | keine Folge von 4 oder mehr Wörtern steht zweimal in einer Ansicht | Wortfolgen über den sichtbaren Text |
| D10 | Gefährliche Handlung | nie Hauptknopf, mindestens 16 Pixel vom nächsten Knopf | Wortliste und Abstand |
| D11 | Gleiche Breite im Stapel | gestapelte Knöpfe teilen linke Kante und Breite | Maße des Stapels |
| D12 | Schrift | kein Text unter 12 Pixel, höchstens 6 Schriftgrößen je Ansicht [V] | berechnete Schriftgröße |
| D13 | Deckkraft über Zoom | keine Kartenebene ändert ihre Deckkraft um mehr als 0,2 je Zoomschritt (Faktor 1,1) | `zoomtest.js` über sechs Ebenen |
| D14 | Barrierefreiheit | kein ernster oder kritischer Befund nach WCAG 2.2 AA | axe-core in der Szenarienmessung |

Skala [V]: Abstände 4, 8, 12, 16, 24, 32. Knopfhöhen 44 (Hauptknopf, Handy), 34 (klein, Desktop). Schrift 12, 13, 14, 16, 18, 22.

Anordnung [V]: Eine Ansicht hat eine Haupthandlung. In einer Reihe steht sie rechts, der Ausweg („Zurück“, „Später“) links. Eine Liste gleichartiger Einträge hat keinen Hauptknopf je Zeile, nur die dringendste Zeile ist hervorgehoben. Mehr als drei Werte einer Einstellung sind ein Umschalter. Eine zerstörende Handlung steht abgesetzt am äußeren Ende.

### Ergebnis an der Studie

43 Ansichten, jeweils Desktop und Handy.

| Regel | Desktop: Ansichten, Orte | Handy: Ansichten, Orte | Schlimmste Orte |
|---|---|---|---|
| D1 Größe | 21, 53 | 39, 543 | Hilfezeichen „?“ mit 18 × 18, auf dem Handy kleine Knöpfe mit 34 und 28 Höhe in fast jedem Fenster |
| D2 Abstand | 26, 171 | 26, 171 | Reiter mit Lücke 2, Karten mit 6, Wertezeilen mit 5, Fensterkopf mit 2 |
| D3 Raster | 13, 49 | 10, 46 | Lücken von 10, 30 und 34 in Flottenbaukasten, Flotten, Forschung |
| D4 Ein Hauptknopf | 6, 6 | 5, 5 | „Was dich braucht“ mit sieben hervorgehobenen „Öffnen“, Missionen mit fünf |
| D5 Anzahl in der Gruppe | 10, 11 | 10, 10 | Fensterkopf (5), Steuer- und Lagerwerte (4 bis 5), Rumpfwahl (5) |
| D6 Anzahl der Handlungen | 0 | 1 | „Profil und Logo“ auf dem Handy mit 25 Knöpfen |
| D7 Platz des Hauptknopfs | 0 | 0 | |
| D8 Beschriftung | 1, 6 | 1, 6 | sechs Studienknöpfe „Zeitraffer: 4 Wochen nur …“ |
| D9 Doppelte Information | 10, 18 | 10, 18 | Reichsverwaltung (4), Handel und Routen (3), Chronik (3) |
| D10 Gefährliche Handlung | 4, 5 | 3, 3 | „Löschen“ neben „Duplizieren“, „Gilde auflösen“ neben „Leitung übergeben“ |
| D11 Gleiche Breite | 1, 1 | 8, 15 | Börse, Reichsverwaltung, Mutterschiffe auf dem Handy |
| D12 Schrift | 29, 39 | 19, 24 | 11 Pixel beim Hilfezeichen und bei kleinen Überschriften, 7 bis 8 Größen in Reichsverwaltung und Kommandozentrale |
| D13 Deckkraft über Zoom | 0 von 6 Ebenen | | drei Sprünge beim ersten Lauf gefunden und behoben |
| D14 Barrierefreiheit | 1 kritische Regel | | `aria-required-children` in 17 Ansichten |

Die Studie ist noch nicht nach den Regeln umgebaut. Die Listen sind die Arbeitsliste. Mein Vorschlag für die Reihenfolge: zuerst die Bauteile, die in jedem Fenster vorkommen (Fensterkopf, Reiter, Hilfezeichen, kleiner Knopf auf dem Handy), dann die Fenster mit den meisten Orten.

Grenze von D9: Der Test findet gleiche Wortfolgen. Dieselbe Tatsache in anderen Worten findet er nicht.

## 2. Abdeckung der Anforderungen

Als Anforderungen gelten die Abschnitte S1 bis S88 in `okf/features/v3-study-ideas.md`. Der Test `abdeckung.js` prüft zwei Dinge: Jedes Szenario und jede Überblicksfrage nennt mindestens eine Anforderung, und jede Anforderung hat mindestens ein Szenario oder eine begründete Ausnahme.

- 84 Szenarien und Fragen, keines ohne Anforderung (Stand 10. Dezember 2026).
- 70 von 88 Anforderungen sind abgedeckt, 18 sind mit Begründung ausgenommen, keine ist offen. `node abdeckung.js --streng` läuft durch.
- Klicks je Szenario und die ideale Zahl stehen nach jedem vollen Lauf in `metrik/stand-szenarien.json`.

## 3. Zusammenspiel der Systeme

Der Test `zusammenspiel.js` lädt die Studie in einem festen Stand, führt eine Handlung aus und prüft die Wirkung in einem anderen System. Ein Test der Art „soll“ muss halten. Ein Test der Art „Lücke“ benennt eine Kopplung, die die Anforderungen erwarten lassen und die der Studie fehlt.

### Matrix

W = wirkt und ist getestet. A = nur als Zahl oder Text gezeigt. L = fehlt, ein Lückentest besteht. Die Zeile wirkt, die Spalte wird getroffen.

| wirkt \ getroffen | Handel | Piraten | Einfluss | Beziehungen | Stimmung, Politik | Versorgung | Energie, Ertrag | Flotten | Missionen, Gespräche | Band | Karte, 3D |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **Handel und Routen** | | W Z01 | W Z02 | W Z03 (bewusst keine) | | | | | | W Z04 | W |
| **Piraten** | W Z06 | | W Z07 | W Z05 | | W L03 | | | | | W |
| **Einfluss** | A | A | | | W L08 | | | W Z09 | W L09 | W L08 | W |
| **Beziehungen** | | W L04 | W Z11 | | | | | W L04 | W L05 | W L04 | W |
| **Stimmung und Politik** | | | | | | | W L02 | | W L07 | W Z16 | W Z12, Z14 |
| **Versorgung, Nahrung** | | | | | W L01 | | W L02 | | W L06 | W | W Z15 |
| **Energie** | | | | | | | W L10 | | | W | W |
| **Flotten** | W | W | | | W Z13 | | | | | | W |
| **Missionen und Gespräche** | | | | W | W | | | | | W | |
| **Chronik** | | W Z08 | | | W | | | | | | |

### Tests

| Nr. | Von nach | Aussage | Gemessen |
|---|---|---|---|
| Z01 | Handel, Piraten | Geleit senkt den Verlust im Piratengebiet | 23 auf 6 % |
| Z02 | Handel, Einfluss | Geleit hebt den Einfluss entlang der Route und beendet den Streit um 1:39 | 55 auf 62 % |
| Z03 | Handel, Beziehungen | Geleit verschlechtert keine Beziehung | unverändert |
| Z04 | Handel, Band | Geleit nimmt das Anliegen der geplünderten Route aus dem Band | 1 auf 0 |
| Z05 | Piraten, Beziehungen | Nest ausheben kostet Ansehen beim Schutzherrn Kaltmark und bringt Ansehen bei der Raumfahrergilde | 22 auf 12, 61 auf 64 |
| Z06 | Piraten, Handel | Nest ausheben öffnet die Route wieder | geplündert auf laufend |
| Z07 | Piraten, Einfluss | Einfluss fließt wieder | 10 auf 44 % in 1:22 |
| Z08 | Piraten, Chronik | die Chronik nennt den Grund | Eintrag nennt Kaltmark |
| Z09 | Einfluss, Flotten | mehr Einfluss am Ziel verkürzt den Flug | Faktor 0,98 auf 0,93 |
| Z10 | Einfluss, Rohstoffe | ein Leuchtfeuer kostet Rohstoffe und hebt den Einfluss dahinter | 60.000 weniger, 10 auf 46 % |
| Z11 | Beziehungen, Einfluss | ein gebrochenes Bündnis reißt den Korridor | 59 auf 0 % in 1:28 |
| Z12 | Politik, 3D | eine Garnison ist auf der Oberfläche zu sehen und beendet die Unruhe | Unruhe aus |
| Z13 | Politik, Stimmung | eine Garnison hinterlässt Groll | Erinnerung von −12 |
| Z14 | Politik, 3D | ein Fest ist auf der Oberfläche zu sehen | Banner |
| Z15 | Versorgung, 3D | fehlende Nahrung lässt Viertel dunkel und den Verkehr dünn | 100 auf 25 % |
| Z16 | Stimmung, Band | eine Welt unter Stimmung 40 meldet sich im Band | drei Anliegen |
| L01 | Versorgung, Stimmung | Hunger senkt die Stimmung | geschlossen 2026-12-10: Hunger vertieft sich je Woche um 3 (unter 50 % um 6), bis −20 |
| L02 | Stimmung, Ertrag | schlechte Stimmung senkt den Ertrag (das Band droht 40 % weniger an) | geschlossen: unter Stimmung 40 −2 % je Punkt, höchstens −40 % |
| L03 | Piraten, Güter | Nest ausheben beendet auch „Piraten plündern deine Konvois“ der Güterwege | geschlossen: ein ausgehobenes Nest senkt die Lage der Güterwege um eine Stufe |
| L04 | Beziehungen, Krieg | Kaltmark reagiert, wenn das Ansehen fällt | geschlossen: unter Ansehen 10 stellt Kaltmark eine Forderung (zahlen, Gesandter, abweisen) |
| L05 | Beziehungen, Missionen | eine Missionswahl hängt vom Ansehen bei einem Haus ab | geschlossen: „Die Raumfahrergilde vorher fragen“ ab Ansehen 60 |
| L06 | Versorgung, Missionen | Missionen greifen Mangel an Nahrung oder Gütern auf | geschlossen: Lotse bringt Nahrung, Glutgeborene nur ohne Mangel |
| L07 | Stimmung, Missionen | Missionen lesen oder ändern die Stimmung einer Welt | vorhanden, 6 von 44 Wahlen |
| L08 | Einfluss, Stimmung | ein umstrittenes System erzeugt Unruhe oder ein Ereignis | geschlossen: Anliegen im Schieber, kaufmännische Welten −2 Stimmung je Woche |
| L09 | Einfluss, Berichte | mehr Einfluss lässt Berichte langsamer altern | geschlossen: Bericht altert mit Faktor 1 + Einfluss |
| L10 | Energie, Ertrag | zu wenig Energie senkt den Ertrag | geschlossen: Förderung folgt der Energie |

Alle Zahlen sind Beispielwerte der Studie [V].

### Antworten auf deine Fragen

**Wie beeinflusst Nahrung eine sich verschlechternde Beziehung?** Bisher gar nicht. Nahrung bestimmt, wie viele Einwohner eine Welt trägt und was die 3D-Ansicht zeigt. Sie schreibt nichts in das Gedächtnis der Welt, also bewegt sich die Stimmung nicht (L01), und kein Haus und keine Macht liest sie.

**Gehen Missionen darauf ein?** Missionen lesen und ändern die Stimmung einer Welt in 4 von 41 Wahlen. Keine Wahl fragt nach dem Ansehen bei einem Haus oder einer Macht (L05), keine reagiert auf Hunger oder fehlende Güter (L06).

**Greifen die Systeme die Beziehung auf?** Beziehungen werden geschrieben durch Gespräche mit Häusern, durch Entscheidungen am Hof und jetzt durch das Ausheben eines Nests. Gelesen werden sie vom Einfluss (Bündniskorridore) und vom Risiko eines Erbstreits. Handel, Flotten, Missionen und das Band lesen sie nicht. Ein Ansehen, das auf 0 fällt, hat keine Folge (L04).

**Gibt es neue Entscheidungen in Gesprächen, Entscheidungen und Missionen?** Nein. Die Optionen sind je Gespräch und je Missionsschritt fest. Nichts fügt wegen einer Beziehung, eines Mangels oder eines Einflussstands eine Option hinzu oder nimmt eine weg.

### Schlussfolgerungen [V]

1. Ein gemeinsames Verzeichnis von Tatsachen, wie es `okf/features/v3-systemic-interplay.md` vorschlägt: Nest ausgehoben, Hunger auf einer Welt, umstrittenes System und gefallenes Ansehen sind Tatsachen mit Urheber, Ziel und Gewicht. Heute führt jedes System eigene Zahlen. Deshalb kennen sich die Piraten der Karte und die Piraten der Güterwege nicht (L03).
2. Jede Entscheidung nennt ihre Nebenfolgen in anderen Systemen am Ort der Entscheidung, so wie jetzt das Nest („Ansehen bei Kaltmark sinkt von 22 auf 12“), und das Echo auf der Karte zeigt sie. Die Szenarienmessung kann das als Tatsache zählen, die dort stehen muss.
3. Reihenfolge der Lücken nach Häufigkeit im Spiel: L01 und L02 schließen die Schleife aus Versorgung, Stimmung und Ertrag, die das Band schon verspricht. L04 und L08 geben Beziehungen und umstrittenen Systemen eine Folge. L05 und L06 lassen Missionen und Gespräche eine Wahl nach Ansehen oder Mangel anbieten oder sperren. L03 führt die beiden Piratensysteme zusammen. L09 und L10 machen aus gezeigten Zahlen Wirkungen.
4. Jede geschlossene Lücke wechselt in der Testdatei von „Lücke“ zu „soll“. So bleiben Matrix und Tests eine Liste.

### Offen

- Welche Lücken gewollt sind, in welcher Reihenfolge und mit welchen Werten.
- Das Ansehen bei anderen Spielern (Kaltmark, Nyx-Bund) ist in der Studie neu und ein Beispielwert. Offen ist, ob das Spiel eine solche Zahl für Spieler führt oder nur für Häuser, die das Spiel lenkt.
- Die Matrix deckt die Systeme ab, die die Studie simuliert. Schlachten, Forschung, Gilde und Rundenende fehlen noch.
- Für das Spiel selbst werden dieselben Aussagen Integrationstests des Spielcodes im CI-Gate, sobald die Systeme dort bestehen.
