---
type: Specification
title: Fleets, battle and ship building
description: What is built of the fleets (build plan B2) - designs and their development, the shipyard of a world, fleets with stance, priority and commander, supply, the defence ring, flights, battles in rounds, plunder, reports and the forecast; windows, notices, seeds and bots (issue #114).
tags: [game, fleets, battle, shipyard, designs, defence]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T05:08:43Z" }
---

# Decision of the owner

* **[E]** Build the whole V3 study and everything worked out in the OKF;
  Claude decides the details and marks them [V] (owner, 2026-12-12, #114).
  The ideas are sections 8, 9, 14, 17, 18, 29, 33, 44, 50, 65, 77 and 90 of
  [Ideas of the interface study V3](/features/v3-study-ideas.md) and
  [Fleets and commanders](/features/v3-fleets-commanders.md).

# Designs and the shipyard **[V]**

* Five hulls after the study (Abfangjäger, Fregatte, Jagdkreuzer,
  Kathedralschiff, Mutterschiff), each with a size, a structure, a price,
  slots, a speed and a build time; eight parts (Blaster, Lichtlanze,
  Raketenwerfer, Flak, Schildgenerator, Panzerplatte, Triebwerk, Flügel).
  A part's damage, shield, armour and price grow with the size of the hull.
  Engines and wings add speed in ‰, every part beyond the slots costs
  speed, never below a floor. All numbers: section `fleets` of
  `params.toml` (`polis_core::fleets::design`).
* The standard design of every hull is free and always buildable
  (section 50). A changed design starts as a draft from the standard,
  changes part by part, and is developed for a price and a time that grow
  with every changed part; until then the yards build the old one. A
  design without an engine is refused. Experience lines of section 50 and
  the free placement of parts of section 44 are not modelled **[U]**.
* The yard of a world is an order of template and number (section 65), not
  the kit: the tab „Schiffsbau“ of a world (`world:<handle>:werft`). Orders
  of a world run one after the other; finished ships join the idle home
  fleet of that world („Heimatflotte <Welt>“), made when there is none.

# Fleets **[V]**

* A fleet has a stance (Halten, Geleit, Raubzug, Belagern; the first two
  defend the world they stand at), a target priority (Jäger, Große, Türme
  zuerst), an optional commander and a task (idle, flight, battle).
* The commander (section 77, [Fleets and commanders](/features/v3-fleets-commanders.md))
  has a doctrine (vorsichtig: retreat at 30 % losses; ausgewogen: 50 %;
  kühn: only on order), a character, a level, renown (+ per battle fought
  to its end) and a ledger of facts; loyalty is the base plus the weighted
  facts, 0 to 100. Without a commander the Marschall leads by the balanced
  doctrine. Skills at a level-up, death and plots are open **[U]**.
* Supply: a fleet is supplied within `fleets.supply_range` of an own world
  (the one it stands at first). B1 builds the register of supply in
  `polis_core::trade`; the fleets then register there **[U]**. What the lack
  of supply costs is shown, not yet charged **[U]**.

# Flights and battles **[V]**

* A whole fleet flies; the time is the distance of the systems over the
  speed of its slowest ship (never below `fleets.flight_min_ms`), the fuel
  is Promethium per size and distance, paid at the start from the world it
  stands at, else its home. An attack can be recalled: it flies back as long
  as it flew.
* Ships, rings and arrivals follow from the time like production: when the
  world is advanced, the yards deliver and rings grow up to each moment, then
  the next arrival or battle round happens, in order of time. Advancing at
  once or in steps gives the same world (a test).
* A battle begins when an attack arrives; the owner's holding and escorting
  fleets and the ring defend. Both sides fire at once each round
  (`fleets.battle_round_ms`): shields take the first hits, the structure
  the rest, damage below a whole ship stays as wear. The priority sends the
  fire to its class first with a bonus (`fleets.focus_bonus`). After a round
  an attacking fleet whose losses reach its doctrine retreats. The battle
  ends when the attackers are gone (held), the defence is broken (won: the
  attacker takes `fleets.plunder` of the raw stock home) or after
  `fleets.battle_rounds` rounds (undecided). A second fleet of the same
  attacker joins a running battle.
* Lost lances stay lost until the next level of the ring is built.
* Both sides get a report (kept up to `fleets.reports_kept`), the attacker a
  sighting of what defended. The attack window plays the battle against the
  last sighting as a forecast.
* Orders per round, the cutting beam, squadron traits, sides of approach and
  the „auf Gedeih und Verderb“ choice come with the battle window **[U]**.

# Windows, notices, seeds, bots **[V]**

* Windows (`server/src/game/windows/fleets.rs`): `werft` and `werft:<id>`
  (the kit: changes against the standard, consequences, parts, development),
  `flotten`, `ziele` (known foreign worlds with „Angreifen“ `z45att` and
  „Belagern“ `zlbel`), `angriff:<g:s:p>` (own fleets with ships, flight
  time, fuel and forecast; what the last report says), `abwehr:<handle>`
  (the attack, the defence today, ring and ships with build time against the
  arrival: „rechtzeitig“ or „zu spät“).
* Band: „Feindflotte greift <Welt> an“ as an urgent decision until the
  arrival; reports of battles and developed designs under „Berichte“.
* Seeds (`server/seeds/fleets.json`): the realm of the study with
  Heimatflotte Aurelia (Ysolde Karn) and Wachgeschwader Kestrel (Varek
  Sunde), the draft Stachelschwein, Haus Kaltmark on 1:29:7 with ring and
  guard and a report three hours old; for angriff-abwehren and tagesbeginn
  a fleet of Kaltmark five hours before Nox.
* Bots (`crates/polis-sim/src/fleets.rs`): raise the ring of a world under
  attack, send an idle fleet against a neighbour it outguns, else order one
  ship of a random hull.

# Open **[U]**

* Still to build in B2: battle orders per round and the battle window,
  the joint attack (Verband), the siege, items for fleets (with B6), mother
  ships, the map marks of rings and battles (registers of A2), letters of
  marque and free captains (section 90).
* All numbers are first guesses; the simulation sets them.
