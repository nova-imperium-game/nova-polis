---
type: Architecture
title: Building the whole V3 study
description: The inventory of 2026-12-12 - which system builds which scenarios, KPIs and ideas sections, in which phase and thread, and what depends on what.
tags: [architecture, plan, systems, scenarios, threads]
status: draft
generated: { by: "agent:claude", at: "2026-12-12T14:24:06Z" }
---

# Decision of the owner

* **[E]** Build everything of V3 and of the OKF now, in parallel threads
  (owner, 2026-12-12). From section 90 the mechanics taken are built; the
  dropped (smuggling, hostages) and deferred ones (migration, epidemics,
  news delay) are not.

# Phases **[V]**

Phase A lays what every system needs; phase B builds the systems side by
side; phase C sets the balance with the KPIs of the simulation.

| Phase | Part | Scenarios and tests | Depends on |
|---|---|---|---|
| A0 | [Shell](/architecture/shell.md): menu, windows, band, registers | menue-finden, ton-leiser, runde-und-zeit, the band of every scenario | slice |
| A1 | Universe and worlds: galaxies, systems, worlds with owner, goods and stores, buildings and work places, energy, fog | mine-ausbauen, energie, ware-fehlt, werkstatt-bauen, lager-voll | slice |
| A2 | Map: WebGL, seamless zoom, hand camera, hit test, handles | every map step; eigene-welt-karte, erkunden, einfluss-system, piratengebiet, kartenfilter | A0, A1 |
| A3 | Round end and Runden-Rewind | `e2e/round.spec.ts` | slice |
| A4 | Load run over the API, snapshots, world leader with failover | KPIs load-tick, load-actions | slice |
| B1 | Trade, convoys, pirates, supply; §90 letters of credit, convoy insurance, Richtquarz futures, right of salvage | boerse, route-neu, route-gepluendert, piraten, konvoi, nachschub, nachschub-automatisch, zeitleiste | A0, A1 |
| B2 | Fleets, battles, ship design, mother ships, defence; §90 letters of marque, free captains | schiffe-bauen, schiff-entwerfen, flotte-haltung, gegenstand, verband, angreifen, belagern, angriff-abwehren, ring-ausbauen, schlacht-karte, schlacht-befehl, mutterschiff, tagesbeginn | A0, A1, A2 |
| B3 | Scouting, espionage, star charts, traces; §90 counter-espionage, star charts | ausspaehen, bericht-lesen, spur-eintragen, grenze-des-bekannten, schieber-berichte | A0, A1, A2 |
| B4 | Politics: mood, demands, uprisings, laws, flood of laws, council, sectors, seat of rule, empire overview | aufstand, forderung, gesetzesflut, gesetz-verwaltung, rat, sektor-statthalter, herrschersitz, reich-vergleich, meldungen, schieber-spaeter | A0, A1 |
| B5 | Houses, succession, influence, relations; §90 succession | erbstreit, haus-bittet, thronfolge, einfluss-umstritten, einfluss-system, leuchtfeuer, sturm-von-aussen | A0, A1, B4 |
| B6 | Missions and guilds; §90 guild strike | mission, gilde-mission, gilde-regeln, gildenabgabe | A0, A1 |
| B7 | Jump gates, Ordal, Richtquarz; §90 drift conjunctions | tor-auftrag, tor-sprung, tor-verschleiss, tor-wartung, weg-zwischen-galaxien, ordal, ordal-preis; KPI richtquarz-concentration | A0, A1, B1 |
| B8 | Research, astronomy, first hours | forschung, astronomie, astrophagen, dyson-freigabe, erster-schritt, schieber-universum | A0, A1 |
| C | Balance | KPIs systems-built, no-runaway, catch-up, uprisings, no-dead-strategy | B |

* Each system keeps its rules in its own module of `polis-core`, its
  numbers in its own section of `params.toml`, its seeds, windows and
  notices in its own files, which the registers of the shell find by a
  scan of their folders (#173). Each adds its bots to `polis-sim`.
* The schieber scenarios (schieber-*, tagesbeginn-handy) turn green with
  the notices of the systems named in them; the shell carries them.
