---
type: Specification
title: Politics - mood, forms of rule, laws, council, sectors
description: How the game models the mood of each world, its form of rule, traits and memories, the seat of the ruler, and (in later steps) laws and their flood, the council of advisors, demands, uprisings and sectors (issue #115, build plan B4).
tags: [game, politics, mood, laws, council, sectors]
status: draft
---

# Decisions of the owner

* **[E]** Build the whole V3 study and everything worked out in the OKF;
  Claude decides the details and marks them [V] (owner, 2026-12-12, #115).
* **[E]** Everything that is enacted counts for the flood of laws, the
  administrative laws included (owner, 2026-12-12).
* The owner's ideas are in [Politics, peoples and vassals](/features/v3-politics.md),
  [Advisors and court](/features/v3-advisors-court.md) and sections 15, 26,
  47, 48, 54, 55, 85 to 88 of [Ideas of the study](/features/v3-study-ideas.md).

# Mood **[V]**

* `polis_core::politics` owns the mood. `World.politics` holds per world a
  `Polity` (form of rule, traits, memories) and per realm the seat of the
  ruler. A world not listed lives under a governor, without traits.
* The mood is a sum of visible reasons (`politics::reasons`), clamped to
  0..`politics.mood_max`: the base `politics.base_mood`; on the seat world
  `politics.seat_bonus` (§85), on every other world the fit of its form to
  the form of the seat world (`politics.fit_<world>_<seat>`, the table of
  §87 taken as absolute values); and every memory.
* A memory has a cause, a weight and a time. It weighs its weight times the
  traits of its holder (`politics.trait_<trait>` in ‰, multiplied, the
  factors of §87) and shrinks evenly to nothing over
  `politics.memory_fade_weeks` weeks. A week of politics is
  `politics.week_ms` of game time, one game day by default, so that the
  study's weeks become days of a round of 30 days.
* Other systems read with `politics::mood` and move a mood only with
  `politics::remember` (a new memory, never a set value), inside their own
  commands, so that it stays in the command log. Houses and influence (B5)
  use the causes `Heeded` and `Contested`.

# Open **[U]**

* All numbers are first guesses; the simulation sets them.
