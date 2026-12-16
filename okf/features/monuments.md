---
type: Specification
title: Monuments on the map
description: A Dyson swarm is a target on the map at its star, seen by its owner and by whoever knows the system, and says who built it, that no second one can stand there, where its energy goes and to whom it is released (study §12; build plan B5).
tags: [game, map, monument, dyson]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T01:15:03Z" }
---

# Decisions of the owner

* **[E]** A Dyson sphere and other monumental buildings are visible on the
  map; where one stands there cannot be a second one (owner, 2026-12-05,
  [V3 study ideas](/features/v3-study-ideas.md) §12).
* **[E]** For such a building the map shows where its yield goes: the
  planets of the owner in the system and those the owner releases it to
  (owner, 2026-12-05).
* **[E]** Monuments of others become visible only by espionage (owner,
  2026-12-05).
* **[E]** Build the whole study; Claude decides the details as [V] (owner,
  2026-12-12).

# Rules **[V]**

* Building the swarm, one swarm per star, energy and shadow and the switches
  for guild and friends are in
  [Research, Astronomie and the Dyson swarm](/features/research-astronomy.md)
  (`polis_core::research::sky`).
* `polis_core::monuments::marks` adds a target `monument` beside the star
  of every swarm with at least one level done (register `chart::MARKS`):
  `dyson.mark_offset` to the west, so that a click can pick it and not the
  star (a battle lies to the east); its path is the system `<g>:<s>`, its
  size `dyson.map_radius`.
* The owner always sees it; another realm sees it once it knows the system
  (`Universe::knows`): by a probe that explores the system or a star chart
  ([Scouting, espionage, star charts and traces](/features/intel.md)).
* The window `auswahl` (`server/src/game/windows/monuments.rs`, register
  `SELECTION_PARTS`) names the builder and the level, says that no second
  monument can stand at the star, lists every owned world of the system
  with its gain or its shadow in per cent, and to whom the energy is
  released. The owner gets „Freigabe ändern“, which opens the window
  `astro`.

# Release and sale **[V]**

Decided by Claude after the owner's order to decide open points on the
basis of existing decisions (2026-12-16); the study only says that
neighbours lose energy „unless you give them shares“ and that this is
„matter for negotiations“.

* Guild: every member of the owner's guild with a world in the system is
  fed while the release to the guild is on. Joining or leaving relights at
  once.
* Friends: every realm the owner and it named each other
  ([Friends](/features/friends.md)).
* Sale: the owner offers shares („Anteile anbieten“). A realm with a world
  in the system buys one on the card of the swarm in `auswahl` („Anteil
  kaufen“, data-n `anteil`, data-a the system): it pays
  `dyson.share_adamant` per level from its capital to the owner's capital
  and is fed for `dyson.share_ms` (default 40,000 Adamant per level for 7
  days). Buying again while it runs adds the term at its end („Anteil
  verlängern“). A bought share runs to its end even when the owner stops
  the sale. The price is fixed by the numbers, not negotiated; the end of a
  share is a due moment of research (`Research::next_due`), so the light
  changes exactly then (`Research.sold`, `research::Order::Buy`).

# Open **[U]**

* Other monuments (one work per black hole, nebula or asteroid belt) wait
  until the universe has black holes, nebulae and belts; today a system
  has only a star and worlds (`polis_core::universe`). Decided [V]: not
  invented here; they come with the universe that brings those bodies.
* A negotiated price, a share as part of a contract (the fief of the study
  offers „Anteil an seinem Monument“) and what a share is worth to the
  simulation.
