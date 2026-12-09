# V3 – Anforderungskatalog

Stand: 2026-12-06 · Status: Entwurf zur Durchsicht durch Peter · Sprache: Deutsch

Dieses Dokument sammelt **was V3 können und wie es wirken soll**. Es entscheidet
**nichts** zu Architektur und Technik; diese Punkte stehen gesammelt in
Abschnitt 9 und werden danach mit Peter besprochen.

## 0. Wie man das liest

* **[E]** Peter hat es gesagt oder entschieden (Quelle in Klammern).
* **[V]** Empfehlung des Assistenten. Gilt als Ausgangspunkt, bis Peter widerspricht (Peter, 2026-12-06: „nimm zuerst deine Empfehlungen als Ausgangspunkt, frag mich nicht zu viel“).
* **[L]** Lücke: Konzept fehlt oder Logik widerspricht sich. Jede Lücke hat eine Empfehlung [V].
* IDs: `Q-…` übergreifende Qualität, `S-…` Systeme, `K-…` Kopplungen, `L-…` Lücken.
* Priorität: **M** muss (ohne das trägt V3 nicht), **S** soll, **K** kann später.
* Quellen: OKF des Hauptrepos (`okf/features/v3-study-ideas.md`, `v3-first-hours.md`, `v3-long-game.md`, `v3-politics.md`, `okf/ops/v3.md`, O36–O38), Peters Nachricht vom 2026-12-06, Issue #1 dieses Repos. Das entstehende Gesamtkonzept (Thread „V3-Gesamtkonzept aus Vorbildern“) und die Designstudie ergänzen diese Liste; Änderungen dort werden hier nachgezogen.

## 1. Ziel und Leitbild

V3 ist ein rundenbasiert-getaktetes 4X-Aufbauspiel mit Ideen aus Homeworld (Flotte, Mutterschiff, Schlacht), Stellaris (Karte, Missionsketten, NPC-Mächte), Heroes of Might and Magic (Kommandanten, Kartenobjekte, Wochenrhythmus), Crusader Kings 3 (Hof, Charaktere, Handel/Hansa), Wirtschaftssimulation (Hansa-DLC: Märkte, Routen, Zölle) und Dwarf Fortress (Systeme, die aus Eigenschaften und Erinnerung folgen statt aus Skripten) mit Beratern wie in Civilization. [E] (Peter, 2026-12-05/06)

Leitidee [V]: **Das Spiel zoomt hinaus.** Der Spieler tut immer dasselbe: ansehen, eine Richtung setzen, bei Bedarf von Hand eingreifen. Nur das Ding wächst (Feld → Welt → System → Sektor → Galaxie). Die Sternenkarte ist der eine Ort des Spiels.

## 2. Übergreifende Qualitätsanforderungen

| ID | Anforderung | Quelle | Prio |
|---|---|---|---|
| Q-01 | **Klassisch und Modern wechselbar von Runde zu Runde.** Jede Runde läuft mit einem Regelsatz (Klassisch oder Modern); der Wechsel zur nächsten Runde ist jederzeit möglich. Der Kern trägt beide, alles Neue hängt an Feature-Schaltern. | Peter 2026-12-06, O36 | M |
| Q-02 | **Allmähliche Freischaltung passend zu den Schwerpunkten des Spielers.** Funktionen erscheinen nicht alle auf einmal, sondern entlang dessen, was der Spieler tut und gewichtet (Herrscher, Kriegsherr, Erforscher, Händler, Nomade) und was er erforscht. | Peter 2026-12-06, v3-first-hours | M |
| Q-03 | **Überforderung vermeiden, Macht behalten.** Jede Funktion hat Basis-, Fortgeschrittenen- und Expertenstufe; Standardautomatik für Basis, Details auf Wunsch; Entscheidungen zeigen, was zur Entscheidung nötig ist. | Peter 2026-12-06, 2026-12-05 | M |
| Q-04 | **Wenige Klicks, intuitiver Ablauf, eine Designsprache.** Gleiches sieht gleich aus und verhält sich gleich (Karte, Karten „Was kann ich hier tun?“, Fenster, Icons, Animationen, Farben). Frage „Muss ich nachfragen?“ ist der Test. | Peter 2026-12-05/06 | M |
| Q-05 | **Prominenz folgt der Zoomstufe.** Beim Herauszoomen dürfen die ersten (nächsten) Galaxien nicht zu dominant sein; jede Zoomstufe hat eine klare Hierarchie (was ist Hauptsache, was Kontext), Größe/Helligkeit/Beschriftung skalieren mit Bedeutung für den Spieler, nicht mit Nähe zur Kamera. Akzeptanz: Vom Heimatsystem bis zur Galaxienhaufen-Ansicht bleibt je Stufe ein erkennbares „Hauptobjekt“, Nachbarn treten zurück. | Peter 2026-12-06 | M |
| Q-06 | **Visuelle Raffinesse bleibt** (martialer Look, Verschmutzung, 3D-Schlacht, Kamera, Ton), gesteuert durch Stufen (Qualität/Reduced Motion). | Peter 2026-12-05/06 | S |
| Q-07 | **Zusammenspiel der Systeme.** Aktionen, Missionen, Hof und Politik beeinflussen sich über gemeinsame Begriffe (Mittel, Eigenschaften, Erinnerung, Modifikatoren), nicht über einzeln programmierte Ketten (Dwarf-Fortress-Prinzip). | Peter 2026-12-05/06 | M |
| Q-08 | **Lexicanum passt sich an.** Artikel pro System, pro Stufe, pro Regelsatz (Klassisch/Modern); nur Erreichtes sichtbar (oder „alles zeigen“ ausgegraut mit Begründung); Kopplungen werden erklärt, nicht nur Werte. | Peter 2026-12-06 | M |
| Q-09 | **Schnelle, konfliktarme Umsetzung.** Jedes System ist in sich abgeschlossen (eigener Ordner, eigener Schalter, eigene Tests), teilt nur definierte Schnittstellen; wenige Merge-Konflikte bei zwei parallelen Threads. | Peter 2026-12-06 | M |
| Q-10 | **Missbrauchsprüfung für jedes Feature**, allein und in Kombination (versteckte Flotten, Mehrfachkonten, Intrigen gegen Offline-Spieler). | Standing Rule 2026-12-05 | M |
| Q-11 | **Deterministische Regeln.** Server entscheidet; generierte Inhalte (KI) sind Daten, die vor dem Einsatz freigegeben werden. | OKF determinism, long-game §7 | M |
| Q-12 | **Zeitmaßstab:** ca. 5 Jahre bei Tempo 1x bis zum Sturm von außen, ca. 1 Jahr bei 5x. | Peter 2026-12-05 | S |
| Q-13 | **Barrierefreiheit und Geräte:** Reduced Motion, Farbenblindheit (Alterung von Wissen darf nicht nur über Farbe laufen), Telefon-Bedienbarkeit, Leistungsstufen. | V (L-12) | S |
| Q-14 | **Lernbarkeit:** Tutorial-Hinweise abschaltbar; nächster guter Schritt immer sichtbar. | Peter 2026-12-05 | S |

## 3. Systeme (je Systematik; Einzelheiten stehen im OKF, hier nur die Anforderung)

| ID | System | Kernanforderung | Status | Prio |
|---|---|---|---|---|
| S-01 | **Onboarding und Stufen** | Astronomie öffnet Koordinaten; Kommunikation öffnet Flug, Satelliten, Nachrichten, Gilde; erster Planet leicht bebaubar; Option „alles zeigen“ (ausgegraut mit Tooltip); Admin-Sprung zwischen Stufen zum Testen. | [E] | M |
| S-02 | **Karte und Horizont** | Eine Karte, Zoom = Befehlsrang; Nebel in drei Stufen; Astronomie in Stufen; Karte „Was kann ich hier tun?“; Wissen mit drei Alterungsklassen (dauerhaft, langsam, flüchtig). | [E]/[V] | M |
| S-03 | **Energie und Planet (Makropole/Grube)** | Zusammenhängende Felder wachsen zu einer Makropole bzw. einer Grube; Verschmutzung sichtbar; Ausbeutung treibt Expansion. | [E] | S |
| S-04 | **Handel und Wirtschaft** | Feste Handelsrouten, Märkte mit Wohlstand und Zoll, Monopole, Gilde der Navigatoren; Verhältnis zur Börse. | [E] Idee, [U] Design | S |
| S-05 | **Hof und Politik** | Regierungsform je Welt, Gesetze, Erbfolge, Heirat, Intrigen gegen Spieler, Einheimische/Vasallen; als System aus Eigenschaften, Erinnerung, Meinung. | [E]/[V] | M |
| S-06 | **Berater** | Kommandozentrale, Berater per Forschung; anstellen/entlassen; Verrat mit Wissen und Verfallsdatum. | [E] | S |
| S-07 | **Missionen** | Ketten aus Schritt-Bausteinen mit Folgen; von Spielern oder NPCs; Gegenstände im Inventar; Raids mit Stufen; Zusammenspiel vor PvP. | [E] | M |
| S-08 | **Funde, Inventar, Ausrüstung** | Gegenstände, Rezepte, Spezialaufträge, seltene Waffen (Schneidlanze). | [E] | S |
| S-09 | **Erfahrung** | Flotten, Verteidigung, Gebäude (Overdrive), Statthalter. | [E] | S |
| S-10 | **Schlacht** | Prozess auf der Karte, Runden über Zeit, Befehlsblatt, Staffeln mit Eigenschaften, Großkampfschiffe mit Kurs, Schildrichtung, stufenloser Zoom Karte→3D, Herold-Ausschnitt. | [E] | M |
| S-11 | **Mutterschiffe und Bergung** | Mutterschiff bleibt am Ort, Bergungsschiffe fördern, Frachter fliegen heim; Nomaden. | [E] | S |
| S-12 | **Sektoren und Verwaltung** | Sektor mit Fokus, Budget, Statthalter; Management nach Ausnahme; Hunderte Welten/Galaxien. | [E]/[V] | M |
| S-13 | **Monumente** | Eins pro Ort, sichtbar, Ertrag verteilbar. | [E] | K |
| S-14 | **Universum und Ende** | Drift der Galaxien, Astrophagen, Macht von außen, Ende der Runde als Geschichte (Auge, alte Texte). | [E] | K |
| S-15 | **Klang und Musik** | Gedämpft, Schalter, Lautstärke je Kanal. | [E] | K |
| S-16 | **Lexicanum** | siehe Q-08; zusätzlich Kopplungsartikel und „Warum geht das nicht?“. | [E] | M |

## 4. Zusammenspiel (Kopplungen)

Jede Zeile sagt, **was ein System dem anderen liefert**. Ein System gehört ins Spiel, wenn es an mindestens zwei Fäden hängt (long-game §2).

| ID | Von → Nach | Wirkung | Status |
|---|---|---|---|
| K-01 | Energie (S-03) → Politik (S-05) | Verschmutzung senkt Stimmung der Welt je nach Eigenschaft („freiheitsliebend“) | [V] |
| K-02 | Politik → Missionen | Regierungsform/Gesetz sperrt Mittel (kein Zwang unter Volksherrschaft); gesperrte Wahl bleibt sichtbar mit Grund | [E] |
| K-03 | Missionen → Politik | Gewähltes Mittel wird Erinnerung; zweimal getan = Erwartung (Präzedenz) | [E]/[V] |
| K-04 | Berater (S-06) → Karte/Wissen (S-02) | Berater liefern Wissen außerhalb von Auspex/Herold | [E] |
| K-05 | Berater ↔ Politik | Verrat folgt aus Erinnerung und Eigenschaften | [E] |
| K-06 | Handel (S-04) → Politik | Zoll/Monopol schafft Neid und Abhängigkeit; Handelsliga wie Hansa | [E] Idee |
| K-07 | Navigatoren (S-04) → Karte | Sichere Routen altern durch Galaxiendrift; Karte zeigt Routen | [E]/[V] |
| K-08 | Schlacht (S-10) → Erfahrung (S-09) → Politik | Veteranen, Verluste und Ruhm ändern Stimmung und Ansehen | [V] |
| K-09 | Mutterschiff (S-11) → Schlacht | Unterstützung von Belagerung, Reparatur | [E] |
| K-10 | Funde (S-08) → Missionen/Handel | Gegenstand eines Spielers ist Bedarf eines anderen (Matching) | [E] |
| K-11 | Sektor (S-12) → alles | Statthalter führt Fokus aus, meldet nur Ausnahmen | [E]/[V] |
| K-12 | Alle → Lexicanum | Jedes System liefert Artikel und Kopplungstexte aus denselben Regeln | [V] |
| K-13 | Alle → Herold | Ereignisse (Schlacht, Intrige, Entdeckung) können öffentlich werden | [E] |

Regel [V]: Jedes System legt einen **Wirkungsvertrag** vor, bevor es gebaut wird: welche Größen es liest, welche es verändert, welche Ereignisse es sendet, was es sperrt. Daraus entsteht die vollständige Kopplungsmatrix (Arbeitsauftrag für das Gesamtkonzept).

## 5. Freischaltung und Komplexität (Anforderungen im Detail)

* **Zwei Achsen [V]:** *Fähigkeit* (was ist erforscht/erreicht: Stufe, Epoche) schaltet frei; *Schwerpunkt* (was der Spieler gewichtet) bestimmt, was **prominent** erscheint. Der Schwerpunkt sperrt nie etwas, er ordnet nur. Das verträgt sich mit „Forschung öffnet Funktionen“ [E] und Peters „passend zu den Schwerpunkten“ [E].
* Schwerpunkt entsteht aus Handeln (Erfahrung je Laufbahn), kann zusätzlich bewusst gewählt werden; er ändert Menüreihenfolge, Hinweise, Lexicanum-Vorschläge, Berater-Angebote.
* Jede Funktion trägt Metadaten: Stufe, Laufbahn, Komplexitätsstufe, Voraussetzung (Forschung), Schalter. UI, Lexicanum und Tutorial lesen dieselben Metadaten (Q-04, Q-08).
* **Delegation statt Verzicht [V]:** Jede neue Mechanik kommt mit Standardautomatik (Statthalter, Dauerauftrag, Vorlage); Handarbeit bleibt immer möglich.
* **Komplexitätsbudget [V]:** Pro Stufe höchstens 1 neues Hauptsystem und 2 kleine; sichtbar im Stufenplan.

## 6. Klassisch und Modern (Q-01 ausgearbeitet)

* [E] Regelsatz je Runde fix (O36). [V] „Neue Runde“ wählt Klassisch/Modern; Rundenarchiv nennt den Regelsatz.
* [V] **Interface-Modus ist vom Regelsatz getrennt:** Klassisch-Oberfläche (OGame-nah) und Modern-Oberfläche (V3) sind je Spieler wählbar, soweit der Regelsatz die Funktionen trägt. In „Klassisch“ zeigt die Moderne nur Kernfunktionen mit neuem Look.
* [V] **Fortschritt über Runden:** Konto, Erfolge, Ruf und Lexicanum-Kenntnisse bleiben; Spielzustand (Flotten, Planeten, Hof) nicht. Moderne Laufbahnen bringen in Klassisch keine Vorteile.
* [V] Vergleichbarkeit: Highscore je Regelsatz getrennt.

## 7. Lücken, fehlende Konzepte und sinnvolle Ergänzungen

Jede Zeile: Befund → Empfehlung [V], mit der Peter weitergearbeitet wird, bis er etwas anderes sagt.

| ID | Befund | Empfehlung |
|---|---|---|
| L-01 | **Zwei Freischalt-Logiken** (Forschung/Stufe [E] und Schwerpunkt [E]) widersprechen sich scheinbar. | Zwei Achsen wie in Abschnitt 5: Forschung schaltet, Schwerpunkt sortiert. |
| L-02 | **„Rundenbasiert“ gegen laufende Uhr** (O38 offen). | Echtzeituhr bleibt. Politik als tägliche **Ratssitzung** (1–3 Entscheidungen/Tag, wichtige alle 2–3 Tage); Schlachten in Runden über Zeit; Wirtschaft läuft kontinuierlich. Tempo 5x skaliert Sitzungen mit. |
| L-03 | **Offline-Spieler** bei Intrigen, Erbfolge, tagelangen Schlachten, Astrophagen. | Offline-Puffer: Dauerbefehle, Vorlagen, Herold-Warnung; Verlustgrenze je Zeiteinheit; Nachtschutz (#519) und Urlaubsmodus greifen auch für Politik. Peters Ziel „er denkt, er hätte da sein sollen“ bleibt, aber nie „steht mit nichts da“. |
| L-04 | **Vasall zwischen Spielern**: Peter sagt „klappt so nicht“, will aber Vorteile fürs Unterwerfen. | Lehen als Vertrag mit Gegenleistungen (Schutz, Handelsrecht, Anteil an Monument) gegen Tribut, jederzeit kündbar mit Frist; kein Zwang über das Spiel hinaus. |
| L-05 | **Kein gemeinsamer Ereignis-/Wirkungsrahmen** zwischen Missionen, Hof, Handel, Schlacht. | Wirkungsvertrag je System, gemeinsame Begriffe („Mittel“, Eigenschaften, Erinnerung, Modifikatoren), ein Ereignisprotokoll (Abschnitt 4). |
| L-06 | **Heroes-of-Might-and-Magic-Anteil fehlt**: keine Kommandanten, keine Kartenobjekte, kein Wochenrhythmus. | Kommandanten als persönliche Flottenführer (verbindet Erfahrung, Eigenschaften, Hof); interaktive Kartenobjekte (Ruinen, Lager, Wachen) als Missionsauslöser; wöchentliches Ereignis („Woche des …“) als Takt. Zur Prüfung im Gesamtkonzept. |
| L-07 | **Wirtschaftstiefe offen**: heute wenige Rohstoffe und Börse; Hansa-Vorbild hat 44 Waren. | Moderne bekommt 8–12 Waren in 3 Bedürfnisklassen plus Umwandlungsgebäude; Klassisch bleibt bei den klassischen Rohstoffen; Börse bleibt Ad-hoc-Handel, Routen sind Dauerhandel. |
| L-08 | **Spielende uneinheitlich**: Endzeit, Auge, Macht von außen, Highscore. | Eine Rundenstruktur: Epochen, Endphase, Abschluss mit Chronik und „letzter Frage“; Klassisch endet wie heute. |
| L-09 | **Schutz kleiner Spieler/Aufholen** fehlt (Raids, Belagerungen, Monumente, NPC-Skalierung). | Aufholmechanik (bekannte Karten billiger, Raids mit Mindestgröße), Belagerungsschutz, NPC-Macht skaliert nach Gruppe; je Feature in der Missbrauchsprüfung. |
| L-10 | **Mehrfachkonten und Absprachen** nutzen Vasallen, Heirat, Berater-Wechsel aus. | Kopplung an bestehende Kontenprüfung (#540), Wechselsperren, Wissensverfall; je Feature prüfen. |
| L-11 | **Balancing und Prüfbarkeit**: Hunderte Werte sind Beispielwerte. | Simulationslauf als deterministischer Test (Wirtschaft, Politik, Schlacht), Balancing-Bericht je Epoche; Telemetrie ohne Personenbezug. |
| L-12 | **Barrierefreiheit** nicht erfasst (Farbe als Träger der Alterung, Reduced Motion). | Q-13: zweiter Kanal (Linienart, Muster, Beschriftung); alle Animationen/Kamera mit Schalter. |
| L-13 | **Inhalte aus KI** brauchen Freigabe, Qualität, Sprache. | Freigabe im Admin, deutsche Texte, Stilregeln, Auswahl nur aus Vorlage+Zustand; Lexicanum-Pflicht. |
| L-14 | **Lexicanum als eigener Strang** fehlt im Entwurf der Systeme. | S-16/Q-08: jedes System liefert Artikelrahmen, Kopplungstexte, Stufen und Regelsatz; „Warum geht das nicht?“ aus denselben Regeln wie die UI. |
| L-15 | **Prominenz/LOD der Karte** nirgends als Regel. | Q-05; Regel: Bedeutung für den Spieler × Zoomstufe bestimmt Größe/Kontrast; Nachbargalaxien bleiben Kontext bis zum Horizont-Schritt. |
| L-16 | **Lasten bei Hunderten Welten** (Tick, Netzwerk, Anzeige). | Im Abschnitt 9; Anforderung: Sektorberechnung zeigt nur Ausnahmen, Anzeige gebündelt. |
| L-17 | **Sicht auf andere Spieler bei Offline-Politik**: Wer sieht welche Meinung? | Wissen nach Auspex/Berater/Herold; falsche Meinungen bei „tückischen“ Figuren; Regel in S-05 aufnehmen. |
| L-18 | **Tod des Kommandanten** vs. Dauerhaftigkeit des Fortschritts. | Erbe übernimmt Besitz, Eigenschaften teilweise; Truchsess sperrt Gesetze; Laufbahn-Erfahrung bleibt am Konto. |
| L-19 | **Tutorial vs. Klassik**: Neue brauchen Führung, Klassik-Spieler nicht. | Tutorial-Hinweise aus S-01 gelten je Interface-Modus; im Klassik-Modus aus. |
| L-20 | **Mobile**: Telefon-Navigation V2 ist da, V3 (Karte, 3D) offen. | Je Stufe zwei Bedienvarianten (Telefon/Desktop), 3D mit Leistungsstufen. |
| L-21 | **Zwei Knopfformen ohne Regel** (Schnittecke für Aktionen, eckig für Auswahl), Befund Designstudie. | Geschriebene Regel in der Designsprache: Schnittecke = löst Aktion aus, eckig = wählt aus; gilt für alle Fenster. |
| L-22 | **Wissensalterung nur über Farbe** (Befund Designstudie; siehe L-12). | Zweiter Kanal (Linienart, Muster, Beschriftung) wie in Q-13. |
| L-23 | **Rundenwechsel Klassisch/Modern ungeklärt**: welche Systeme zu Klassisch gehören, was mit laufenden modernen Inhalten (Missionen, Intrigen, Schlachten) beim Rundenwechsel passiert. | Moderne Inhalte enden mit der Runde und werden im Rundenarchiv abgeschlossen; Klassisch = Kern plus klassische Features (O36); Liste je Feature im Wirkungsvertrag. |
| L-24 | **Keine Regel, ab welcher Zoomstufe welche Ebene Details zeigen darf** (bisher je Zeichner einzeln gelöst). | Eine Detailstufen-Tabelle (Zoom → Ebenen, Klickbarkeit), von allen Zeichnern gelesen; ergänzt Q-05. Studie: weit draußen sind die ersten drei Galaxien wie alle ein Zeichen, Details blenden aus und sind nicht klickbar. |
| L-25 | **Kartenfarben (Canvas) fest verdrahtet**, nicht an Design-Tokens gebunden. | Canvas liest dieselben Tokens wie das CSS; eine Quelle für Farben (Q-04). |

## 8. Akzeptanz auf hoher Ebene

* A1: Ein neuer Spieler sieht beim ersten Start höchstens 5 Bedienelemente und genau einen „nächsten Schritt“.
* A2: Ein erfahrener Klassik-Spieler spielt eine Runde mit Klassik-Regelsatz, ohne dass Moderne-Funktionen sichtbar oder wirksam sind.
* A3: Jeder gesperrte Menüpunkt (Option „alles zeigen“) nennt den Grund.
* A4: Jedes System hat Lexicanum-Artikel und einen Wirkungsvertrag.
* A5: Jede Zoomstufe der Karte hat ein erkennbares Hauptobjekt.
* A6: Eine Entscheidung mit Wirkung auf andere Systeme zeigt vor dem Bestätigen die erwartete Wirkung (Vorschau).
* A7: Bei zwei parallelen Threads entstehen höchstens gelegentliche Konflikte in gemeinsamen Dateien (nur Schnittstellen).

## 9. Vorbereitung für das Gespräch zu Architektur und Technik (nichts davon entschieden)

Für Peter, danach zu besprechen; jeweils mit Ausgangsempfehlung:

1. **Feature-Metadaten und Schalter** (Stufe, Laufbahn, Komplexität, Forschung, Regelsatz) als eine Quelle für UI, Lexicanum, Tutorial. Anschluss an #373–#379.
2. **Wirkungsvertrag und Ereignisprotokoll** als technische Form der Kopplung (Modifikatorschicht #376, Ereignisse, Mittel, Erinnerungen).
3. **Inhalte als Daten** (Missionen, Orte, Ereignisse), Freigabe, KI-Anbindung.
4. **Ein Ort pro System** (Feature-Ordner) und feste Schnittstellen, damit zwei Threads ohne Konflikte arbeiten.
5. **Renderer und Karten-LOD**: ein Renderer mit durchgehendem Zoom, Leistungsstufen, Telefon.
6. **Simulation und Tick** für Hunderte Welten: Sektorberechnung, Ausnahmenliste, Last.
7. **Sync der Daten** (Teile, ETags, Ereignisse; O26/O30) für die neue Datenmenge.
8. **Test- und Balancing-Strategie**: Simulationstests, Telemetrie, CI-Anbindung.
9. **Migration und Kompatibilität** Klassisch/Modern: Datenmodell je Regelsatz, Rundenarchiv, Konto-Fortschritt.
10. **Lexicanum-Pipeline**: Artikel aus Regeln und Metadaten, Stufen, Regelsätze.
11. **Unterstützende Systeme** zur Intuitivität: Vorlagen, Dauerbefehle, Empfehlungen („nächster Schritt“), Vorschau von Wirkungen, Undo/Bestätigung.

## 10. Offene Arbeit (nächste Schritte)

* Gesamtkonzept aus Vorbildern (paralleler Thread) liefert: Muster der Freischaltung je Vorbild, Beratersysteme, Kopplungsmatrix; hier einarbeiten.
* Designstudie: Design-Sprache-Prüfung inkl. Q-05 (Galaxien zu prominent).
* Je System eine Anforderungsseite im OKF (nach Peters Freigabe dieses Katalogs).
* Je Lücke L-xx ein Issue (`anforderung`) in diesem Repo.
