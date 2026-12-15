---
type: Specification
title: The power from outside
description: Late in the round a power comes from beyond the border of the known, rolls on the galaxies from the east and grows with every fallen world; a target on the map with strength and arrival (study §43; build plan B5).
tags: [game, map, endgame, outside]
status: draft
generated: { by: "agent:claude", at: "2026-12-13T06:05:23Z" }
---

# Decisions of the owner

* **[E]** Build the whole study; Claude decides the details as [V] (owner,
  2026-12-12).

# Rules **[V]**

* `polis_core::outside`, `World.storm: Option<Storm { appeared, fallen }>`.
  Until it appears nothing of it exists. What makes it appear (the admin's
  „Endzeit einläuten“ in the study) is not built; the scenario
  `sturm-von-aussen` sets it.
* Its front starts `outside.distance` map units east of the border of the
  known (the east edge of the easternmost galaxy) and moves
  `outside.step_units` every `outside.step_ms` towards the west.
* Strength in % of a great realm: `outside.base_percent` plus
  `outside.fallen_percent` for every world it took (study: 100 % + 45 % per
  world). `Storm.fallen` is counted by the fleets once they fight it (B2).
* It reaches a realm when its front passes the capital system.

# On the map **[V]**

* A mark of the register `chart::MARKS`: `[data-ziel="thing:macht"]`, at the
  universe level, `outside.radius` large, at the height of the middle of the
  galaxies.
* Its part of the window `auswahl` (`windows::outside::selection`): where it
  comes from, that every fallen world makes it stronger, the strength, when
  it reaches the own capital („in 12 T“), and the button „Missionen öffnen“
  (`data-n="open" data-a="missionen"`, the window of B6).

# Open **[U]**

* What makes it appear in a real round and whether worlds really fall to it
  (fleets, B2; missions and the eye of the universe, B6).
* Whether it moves only from the east or from the nearest edge.
