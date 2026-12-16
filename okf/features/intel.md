---
type: Specification
title: Scouting, espionage, star charts and traces
description: Probes that explore systems, spy on worlds and steal star charts; reports whose parts age in three categories; the Abwehr that catches or deceives probes; giving star charts; the trace map of the late signal (issue #117, build plan B3).
tags: [game, intel, scouting, espionage, fog, knowledge, traces]
status: draft
generated: { by: "agent:claude", at: "2026-12-13T18:23:26Z" }
sources:
  - { id: nova-polis-117, resource: "https://github.com/nova-imperium-game/nova-polis/issues/117" }
---

# Decision of the owner

* **[E]** Build the whole V3 study and everything worked out in the OKF;
  Claude decides the details and marks them [V] (owner, 2026-12-12, #117).
* **[E]** Unknown systems and planets are explored with the Auspex; the
  fog lifts step by step (owner, 2026-12-05, ideas section 6).
* **[E]** Knowledge has categories and ages differently (owner,
  2026-12-05, ideas section 13).
* **[E]** Counter-espionage and star charts are taken as extensions of
  what exists (owner, 2026-12-12, ideas section 90).

# Probes **[V]**

* `polis_core::intel` (system `Intel`). A probe („Spähschädel“) starts at
  the capital and costs `intel.probe_cost_adamant` of its stock. Its flight
  takes `intel.flight_base_ms` plus `intel.flight_ms_per_unit` per map unit
  between the systems (whole numbers, as everywhere in the rules). At most
  `intel.probes_max` fly at once; one target gets one probe at a time.
* Three missions: **Erkunden** a system (any system, also in the fog),
  **Ausspähen** a foreign world, **Sternkarte stehlen** at a foreign world
  with an owner. Spying needs a system that is not hidden (known or
  sighted): the fog lifts in three steps, astronomy shows the stars (B8),
  exploring shows who settles, spying shows the strength.
* The landing is no command. `World::advance` lands every probe due by
  then, after the worlds have yielded up to its moment (`intel::settle`),
  so the world is the same step by step and at once (core test). The
  report is filed for the owner; a realm keeps `intel.reports_kept`.

# What a probe brings back **[V]**

* Erkunden: the system becomes known for good, and who settles there is
  visible for `intel.sighting_ms` (the study's 24 h). The report lists the
  settled worlds and the traces found there.
* Ausspähen: a snapshot of stock, buildings and workshops at the moment
  of arrival. Fleet and defence are added by B2 once fleets exist
  (`Finding::Spied`, with an integration test there).
* Knowledge ages in three categories (`intel::Category`): lasting (stars,
  worlds, owners), slow (buildings: fresh for
  `knowledge.slow_fresh_ms`, stale from `knowledge.slow_stale_ms`),
  fleeting (stock and fleet: `knowledge.fleeting_*`). The selection and
  the report show „◆ Bestand · ■ Ausbau frisch · ▲ Flotte und Lager altert“.
* The owner of a world is shown when the system is sighted or own, else
  from the newest report, else „Besitzer unbekannt“.

# Abwehr **[V]**

* A realm sets its Abwehr: off, watch or deceive
  (`intel.guard_cost_adamant` once per change; off is free). A probe that lands
  at a world of a guarded realm is caught with `intel.guard_catch_permille`,
  drawn from the universe seed and the probe's number (deterministic).
* Caught under watch: the spy gets „Spähschädel … verloren“, the defender
  a battle report „Abwehr: X-Späher an Y … abgefangen“ (sheet „Berichte“,
  category „Kampf“). Caught under deceive: the defender gets the same
  report, the spy a false report showing `intel.guard_false_permille` of the
  truth, which looks genuine to him; a stolen chart is then empty.
* Gap L17 holds: nothing here reports an offline player's private acts.
* [U] The Abwehr becomes a seat at the court once B4 builds the court.

# Star charts **[V]**

* A realm gives its star chart to a realm it has met (window
  „Aufklärung“): the receiver learns every system the giver knows. A
  probe can steal the chart of a world's owner the same way.
* [U] A chart as a good on the Börse (B1) and stale gate coordinates
  after a drift (B7, ideas sections 16 and 90).

# The trace map **[V]**

* After `spuren.signal_after_ms` the first signal appears for every realm;
  seven traces lie at drawn systems and are found by exploring there; five
  conclusions follow from them (the thirteen fields of the study).
* Sharing a found trace („In die Karte eintragen“) shows it to all, with
  the name of who shared it, and gives `spuren.share_renown` renown
  („Ansehen“). A trace found and not shared shows to others as
  „X hält es zurück“. A conclusion is open when all its fields are open,
  and only the player's when they are only known to him.
* [U] The trade of knowledge with a realm that holds a trace back (the
  study's „Wissen tauschen“) needs an offer and an answer of the other
  player; the late game of the signal itself belongs to B8.

# Where it lives

| Part | Code | Test |
|---|---|---|
| Rules | `crates/polis-core/src/intel/` | core tests in the same files |
| Windows `report:<id>`, `aufklaerung`, `spuren`, part of `auswahl`, notices | `server/src/game/windows/intel.rs` | unit tests there |
| Log sentences | `server/src/game/intel.rs` | `server/tests/intel.rs` |
| Scenarios ausspaehen, bericht-lesen, erkunden, schieber-berichte, spur-eintragen | `server/src/game/seeds/intel.rs`, `server/seeds/intel.json` | `e2e/scenarios.spec.ts` |
| Drawing | `server/resources/js/windows/Aufklaerung.tsx` | e2e |
| Bot, KPI `intel-intercepts` | `crates/polis-sim/src/bots/intel.rs`, `kpi.rs` | sim |

* The selection part (`intel::selection`) hangs in the register
  `SELECTION_PARTS` of the map (A2): a system offers „Erkunden“, a foreign
  world „Ausspähen“ and „Sternkarte stehlen“ with owner, age of the report
  and flight time.
* [V] The border of the known (ideas sections 34 and 66) is the map mark
  `astro:grenze` in `chart::MARKS` (`intel::border`): halfway between the
  capital and the nearest system the realm does not know, in that system's
  galaxy; none once the realm knows every system. Its selection names that
  system, what the next level of Astronomie shows (B8's
  `research::astronomy_stage`), its price, its duration (whole days from two
  days on, else hours and minutes), the level after it, and the button
  „Astronomie öffnen“ (`open astro`).
* All numbers are guesses until the simulation; the KPI
  `intel-intercepts` (20 % to 50 % of the probes at guarded worlds caught)
  measures the Abwehr.
