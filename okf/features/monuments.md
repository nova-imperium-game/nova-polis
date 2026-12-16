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
* `polis_core::monuments::marks` adds a target `monument` at the star of
  every swarm with at least one level done (register `chart::MARKS`); its
  path is the system `<g>:<s>`, its size `dyson.map_radius`.
* The owner always sees it; another realm sees it once it knows the system
  (`Universe::knows`): by a probe that explores the system or a star chart
  ([Scouting, espionage, star charts and traces](/features/intel.md)).
* The window `auswahl` (`server/src/game/windows/monuments.rs`, register
  `SELECTION_PARTS`) names the builder and the level, says that no second
  monument can stand at the star, lists every owned world of the system
  with its gain or its shadow in per cent, and to whom the energy is
  released. The owner gets „Freigabe ändern“, which opens the window
  `astro`.

# Open **[U]**

* Other monuments (one work per black hole, nebula or asteroid belt) do not
  exist yet.
* Selling a share of the release, and guilds and friends that the release
  feeds (`sky::bonded`), wait for trade (B1) and guilds (B6).
