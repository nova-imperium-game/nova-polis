---
type: Specification
title: Ground war
description: Troops from a construction kit, regiments and armies, the landing on a foreign world, the field of hexes with terrain, turns, stances and tactics, the battle in rounds, the fortress and the taking of a world (issue #128, build plan B9, study sections 11, 24, 81, 82).
tags: [game, war, ground, battle, conquest]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T05:15:00Z" }
sources:
  - { id: nova-polis-128, resource: "https://github.com/nova-imperium-game/nova-polis/issues/128" }
---

# Decision of the owner

* **[E]** Build the whole V3 study and everything worked out in the OKF;
  Claude decides the details and marks them [V] (owner, 2026-12-12, #128).
* The study has no scenario for the ground war; the e2e tests
  (`e2e/landkrieg.spec.ts`) and the simulation cases
  (`sim:ground-conquests`, `sim:ground-tactics`) were written first and
  red, then the system was built until they turned green.

# Troops **[V]**

* `polis_core::ground` holds designs, armies, fronts and the field reports
  of each world. All numbers are in `params.toml`, section „Ground war“
  (`ground.*`), live in the admin panel.
* **Five classes** (study section 11, the ground yard): infantry (Inf),
  marksmen (Sch), walkers (Läufer), riders (Schweber) and batteries (Art).
  Each has soldiers per regiment, toughness, attack, defence, morale and a
  price in Adamant and Psikristall. Marksmen and batteries fire from range,
  the others fight in melee.
* **Construction kit:** a design is a class plus one weapon (standard,
  heavy, precise), one armour (light, standard, heavy) and one gear (banner,
  smoke, medics). Each part moves attack, defence, morale, the first strike
  or the healing by a permille and the price with it. A name has at most
  `ground.name_max_chars` characters.
* **Regiments and armies:** raising a regiment pays the design's price from
  the stock of the world where it is raised; a regiment joins an army on
  that world (a new one if none is named). An army has at most
  `ground.army_regiments_max` regiments.

# Landing **[V]**

* An army lands on a known foreign world that is not a capital (capitals
  are refused: „Eine Hauptwelt lässt sich nicht erobern“). The landing costs
  `ground.landing_promethium` Promethium per regiment from the stock of the
  world the army stands on. Transport by fleets (B2) is not built yet.
* The first landing opens a **front** on the world: a field of
  `ground.field_width` × `ground.field_height` hexes. A world without an
  owner is held by a militia of `ground.militia_regiments` infantry
  regiments; the owner's armies on the world defend it.

# The field **[V]**

* The terrain is drawn from the place of the world (same world, same
  field): plain, ruins (`ground.ruins_permille`, cover), heights (fire from
  above), craters (impassable, never closing the way), suburbs around the
  fortress and the fortress in the middle row, `ground.fortress_from_edge`
  hexes from the eastern edge. The landing zone is the western column.
* **Turns** of `ground.turn_ms` game time (default one hour). Each turn
  renews the steps of every army by its stance, gives every realm
  `ground.points_per_turn` command points, and refills entrenched armies
  (`ground.entrench_refill_permille`) and armies on the landing zone
  (`ground.landing_refill_permille`).
* **Stances:** march (`ground.march_steps`), forced march
  (`ground.forced_steps`, worse attack and morale), entrenched (no steps,
  better defence, refill). Ruins and heights cost `ground.rough_steps`.

# Battle **[V]**

* An army attacks an enemy army on a neighbouring hex with a **tactic**.
  The tactics form a ring: assault beats range, flank beats range, hold
  beats assault, range beats hold; the winner of the pairing gets
  `ground.tactic_edge_permille` and the loser loses morale. The defender
  answers with its own standing tactic.
* **Support** costs command points of the turn: orbital strike
  (`ground.orbital_points`, takes `ground.orbital_permille` of the
  strongest enemy unit before the first round) or smoke
  (`ground.smoke_points`, `ground.smoke_permille` more cover for the
  attacker).
* The battle runs at most `ground.battle_rounds` rounds and is
  deterministic: ranged fire from the first round, melee from
  `ground.melee_round` (with assault at once, riders on a flank at once), counters, defence and cover capped by
  `ground.mitigation_max_permille`, morale loss by the share of losses, a
  flank attack hurts morale if the defender has no riders, routing units
  come back by `ground.rout_return_permille`, medics heal, neighbouring
  armies of both sides join from `ground.reinforce_round`.
* The loser retreats at least `ground.retreat_distance` hexes from the
  winner, or is destroyed when less than `ground.break_permille` of it is
  left or no free hex is in reach. Each battle writes a field report
  („Feldbericht“), the last `ground.reports_kept` per world are kept.
* The window before the battle shows the balance of forces, the terrain,
  what Auspex knows of the enemy and a forecast per tactic and support,
  computed on a copy of the world.

# The fortress and the taking of a world **[V]**

* The fortress gives its defender `ground.fortress_defence_permille`. An
  army that marches onto the fortress takes the world
  (`Universe::grant`, event `WorldTaken`). The front closes when no army
  but the lord's is left on the field.

# Shell

* Windows `landkrieg` (designs, armies, fronts, reports, builder),
  `landkrieg:<place>` (the field) and `feldschlacht:<army>:<enemy>` (before
  the battle), `server/src/game/windows/ground.rs` and
  `resources/js/windows/Bodenkrieg.tsx`. Notices: an urgent decision for an
  enemy landing on one's world, a report for each battle. Seeds
  `szenario-bodenkrieg-*` in `server/src/game/seeds/ground.rs`.
* **On the map** every front the viewer fights in or is attacked in is a
  mark `front` (`polis_core::ground::marks`, register `chart::MARKS`), on
  the orbit of its world, `ground.front_mark_turn_permille` of a turn
  ahead of it so both stay targets of their own; on the map it is
  `[data-ziel="front:<g:s:p>:front"]`. Picked, the window `auswahl` shows
  the turn, the command points, the own and foreign armies and the button
  „Schlachtfeld öffnen“ (register `SELECTION_PARTS`).
* Every order is a command (`Command::Ground`) and lands in the log with a
  German line („Bodenkrieg“).
* The shell now reloads the open windows after every action, not only when
  the notices change. The audit search of the player in the event JSON looks
  at every depth (`$.**.player`), since ground events nest the player.

# Open **[U]**

* The 3D view of the battle of study sections 24 and 81 (only the field and
  the report are built).
* Transport by fleets (B2) instead of paying Promethium; the siege
  scenario of section 81/82 with fleets in orbit.
* Whether capitals stay protected; upkeep of armies; how more than two
  realms share one field.
* All numbers are guesses until the balance phase (C) with the simulation.
