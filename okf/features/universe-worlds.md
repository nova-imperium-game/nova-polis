---
type: Specification
title: Universe and worlds
description: The galaxies, star systems and worlds of a round, who holds them, the fog of the unknown, and per world the goods in stock, the store, the facilities, the workshop slots and the energy; how a tick runs and how it is fast-forwarded (issue #106, build plan A1).
tags: [game, universe, worlds, economy, energy, fog]
status: draft
generated: { by: "agent:claude", at: "2026-12-12T16:03:29Z" }
sources:
  - { id: nova-polis-106, resource: "https://github.com/nova-imperium-game/nova-polis/issues/106" }
---

# Decision of the owner

* **[E]** Build the whole V3 study and everything worked out in the OKF;
  Claude decides the details and marks them [V] (owner, 2026-12-12, #106).

# The universe **[V]**

* `polis_core::universe::Universe` holds the galaxies, the star systems,
  the worlds (`Planet`) and the knowledge of each realm. It is drawn once
  from `universe.seed` when the first realm is founded; the same numbers
  give the same universe on every machine. Ids follow the study: a system
  is `g:s`, a world `g:s:p` (`SystemRef`, `Place`).
* The systems of a galaxy lie in a square grid (`universe.system_spacing`)
  with a drawn shift (`universe.system_jitter`), the galaxies side by side
  (`universe.galaxy_spacing`). Whole map units, no floating point in the
  rules, so determinism does not hang on a maths library. The map (A2)
  reads these coordinates; a world stands on an orbit (`position`) at a
  drawn turn (`turn_permille`).
* A system has worlds with the chance `universe.planet_chance`, at most
  `universe.planets_per_system`, each of a drawn kind (temperate, ocean,
  jungle, desert, gas giant) with `worlds.slots_min` to `worlds.slots_max`
  workshop slots. The defaults (3 galaxies of 400 systems) give about 2,400
  worlds, more than the 2,000 players of a round.
* **Owner.** A world has at most one owner. `Universe::grant` hands a world
  over (conquest, colonies and the uprising of Ordal use it later); a realm
  may hold any number of worlds.
* **A new realm** gets a drawn free world as its capital with
  `worlds.capital_slots` slots, the starting stock of the three raw
  resources, extractors at level `worlds.start_extractor_level` and a
  Sonnenkathedrale at `worlds.start_cathedral_level`. No free world: the
  seat is refused („Keine Welt mehr frei“).
* **Fog of the unknown** as data: each realm knows a set of systems. A new
  realm knows every system of its galaxy within `fog.start_radius` map
  units of its capital, and every system where it gets a world.
  `Universe::reveal` lifts the fog of a system for good; scouting, Auspex
  and star charts (B3) call it. What a realm sees of a known system (and how
  old that knowledge is) is B3's to decide.

# A world **[V]**

* **Goods.** The three raw resources (Adamant, Psikristall, Promethium) and
  nine goods made in chains, as in the study (jsZ39): Nahrung; Stahlplatten
  from Adamant; Linsen from Psikristall; Treibstoffzellen from Promethium;
  Werkzeug from Stahlplatten and Treibstoffzellen; Kogitatoren from Linsen
  and Stahlplatten; Arznei from Nahrung and Linsen; Sternenwein from
  Nahrung; Reliquien from Werkzeug and Kogitatoren. Some goods grow only on
  some kinds of world (study `WG`). Each made good names the estate that
  wants it (Siedler, Bürger, Zunftleute, Hochadel); the estates themselves
  and their rise are politics (B4).
* **Store.** Each raw resource fits `worlds.store_base` plus
  `worlds.vault_store` per level of the Gewölbe; each made good
  `worlds.goods_store`. What does not fit is lost; a store counts as nearly
  full from `worlds.full_warning`.
* **Facilities** with levels: Adamant-Tiefbohrung, Psikristall-Steinbruch,
  Promethium-Raffinerie (the extractors), Sonnenkathedrale, Gewölbe. The
  next level costs `worlds.facility_cost_adamant` and
  `worlds.facility_cost_psikristall`, each grown by
  `worlds.facility_cost_growth` per level already built. Shipyards belong to
  the fleets (B2).
* **Energy.** The Sonnenkathedrale makes `worlds.cathedral_energy` per
  level, each extractor needs `worlds.extractor_energy` per level. Short of
  energy, every extractor runs with the share made/needed (as in the study,
  jsZ45).
* **Workshops.** A workshop takes one slot, costs
  `worlds.workshop_cost_adamant`, makes `worlds.workshop_output` of its
  good per tick and uses `worlds.workshop_input` of each input per good.
  It can be cleared; the slot is free again, nothing is paid back.
* **Wants.** A world keeps what its people want per tick; the people take
  it after the workshops. Who sets the wants is politics (B4, the estates);
  the seeds of the scenarios set them directly.

# One tick and the fast-forward **[V]**

* A tick, in this order: the extractors mine (throttled, never beyond the
  store), the workshops make their goods in a fixed order (raw first, then
  by tier) from what is in stock, then the people take their wants.
* Ticks are not stored events: like the ore of the first slice they follow
  from the time. `Planet::pass` lets many ticks pass in stretches in which
  every flow stays the same (no store fills, no input runs short); between
  stretches it takes one plain tick. A year of game time costs a handful of
  steps; a test holds the result equal to ticking one by one over 300 drawn
  worlds.
* Only worlds with an owner tick.

# Windows, notices and seeds **[V]**

* Windows of the shell ([The shell of the game](/architecture/shell.md)):
  `world:<handle>:bauen` (facilities with the price of the next level, what
  it brings per hour and whether it is paid, the energy, the workshops and
  the slots, what is missing, a workshop for every good the world can make),
  `world:<handle>:ueber` (energy with the cure, the store of every good with
  its flow per hour, when a raw store runs full and the cure: Gewölbe or
  shipping), `world:<handle>:ware:<good>` (how much is missing per hour, what
  it is made of and where, world for world, who wants it, the workshop to
  build) and `welten` (all worlds). The handle is the first three letters of
  the name (`aur`), the place when two own worlds share them. The texts are
  made on the server (`server/src/game/windows/universe.rs`), the frontend
  only draws them (`server/resources/js/windows/Welt.tsx`).
* The menu shows the column „Welten“ of the study: the capital and the worlds
  with an alert, at most `worlds.menu_rows`, each with „Bauen“, „Schiffsbau“
  and its alert („Energie fehlt“, „Lager voll“, „<Ware> fehlt“).
* Notices in the band „Braucht dich“: energy short, a raw store full within
  `worlds.full_notice_ms`, a good the people want and do not get (short when
  its stock lasts less than `worlds.short_ticks` ticks of the want).
* The log names every new event in German (founding, raising, workshops);
  the subject of a player's event is read from any event's `player`.
* The scenarios mine-ausbauen, energie, ware-fehlt, werkstatt-bauen and
  lager-voll seed the realm of the study (Aurelia, Kestrel, Nox) from
  `server/seeds/universe.json`, test data and no game numbers.

# The first slice

* The ore and the mine of the first slice stay as they are until the game
  page shows the worlds; then ore becomes Adamant and the mine the
  Adamant-Tiefbohrung **[U]**.

# Open **[U]**

* Fields on the surface of a world (the study's grid of 24 × 8 with
  buildings of size 1 or 2) are not modelled; a facility has only a level.
* How the wants of the estates are set and what a short supply does
  (unrest, decline) is B4.
* The numbers are first guesses; the simulation sets them.
* The universe is stored with every command (about 220 KB with the
  defaults). The unchanged worlds could be drawn again from the seed instead
  of stored; that belongs to the load run and the snapshots (A4).
