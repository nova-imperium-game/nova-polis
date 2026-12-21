---
type: Specification
title: Research, Astronomie, the Dyson swarm and the stages of a round
description: The research tree and how a goal leads through it, Astronomie as the gate of the stages and the fog, the Dyson swarm as a monument with energy and shadow, the astrophages, the next good step of a new realm, the stages and eras, and the star date (issue #121, build plan B8).
tags: [game, research, astronomy, dyson, astrophage, first-hours, stages]
status: draft
generated: { by: "agent:claude", at: "2026-12-13T10:03:16Z" }
sources:
  - { id: nova-polis-121, resource: "https://github.com/nova-imperium-game/nova-polis/issues/121" }
---

# Decision of the owner

* **[E]** Build the whole V3 study and everything worked out in the OKF;
  Claude decides the details and marks them [V] (owner, 2026-12-12, #121).
  The ideas come from sections 1, 2, 3, 7, 12, 19, 22, 52, 57 and 67 of
  [Ideas of the interface study V3](/features/v3-study-ideas.md),
  [The first hours](/features/v3-first-hours.md) and
  [The long game](/features/v3-long-game.md).

# Research **[V]**

* `polis_core::research` holds per realm what is done, the level of
  Astronomie, what runs and the goal of the tree. A realm researches one
  thing at a time; a research or a level of Astronomie is paid from the
  capital when it starts and is done when its time has come. Like the ticks,
  „done“ is no event of its own: `World::advance` settles it exactly at its
  moment, so its effect counts from then.
* **The tree** (`research/tree.rs`): Kommunikation 1 to 3 (first flight,
  satellites and messages, the guild, as the first hours ask), Machina-
  Energetik (more energy of the Sonnenkathedralen), Lichtlanzen-Lehre,
  Warp-Theorie, Schildkuppel, Warp-Antrieb, Ionen-Lehre, Sternennetz der
  Gelehrten and Kogitator-Doktrin (the automation of section 57), Plasma-
  Lehre, Kathedralschiff, Raketensilo, Vernichter, Belagerungsbomber, the
  Dyson-Schwarm (needs Astronomie 6, the deep space where the old spheres
  stand) and the antidote against the astrophages (only while they eat a
  sun of the realm). Each research names in one sentence what it opens.
* The row of a research follows from what it needs (1 + the deepest need);
  price and time grow per row by `research.cost_growth_permille` and
  `research.duration_growth_permille` from `research.cost_*` and
  `research.duration_ms`.
* **Goal (section 67).** A click on a research that is ready offers it at
  once; a click on any other makes it the goal, and the bar names the next
  step on the way („Nächsten Schritt erforschen“). The way lists what is
  missing, needs first.
* Other systems ask `research::knows(world, player, tech)` before they offer
  a ship, a building or a guild; ships and buildings themselves are theirs
  (B2, B6). Only Machina-Energetik, the swarm and the antidote act in the
  rules of research.

# Astronomie **[V]**

* Seven levels as in the study (jsQ `ASTRO`): Heimatsystem, Nachbarschaft,
  Sektor, Galaxie, Nachbargalaxie, Galaxienhaufen, Tiefer Raum. Level 1
  costs `astronomy.cost_*` and `astronomy.duration_ms`, each further level
  grows by its growth in ‰.
* When a level is done it lifts the fog around the capital: Nachbarschaft
  and Sektor within `astronomy.radius_neighbourhood` and
  `astronomy.radius_sector`, Galaxie the whole own galaxy, Nachbargalaxie
  also the next one, from Galaxienhaufen on every galaxy. The deep space has
  no systems yet **[U]**.
* Interface for the map and scouting (B3): `research::astronomy(world,
  player)` and `research::astronomy_stage(settings, moment, level)` with
  name, what it shows, price and time.

# The Dyson swarm and the astrophages **[V]**

* A swarm is a monument: at most one per star, held by the realm that
  built it. It is built around the sun of the capital in
  `dyson.levels` levels, each costing `dyson.cost_*` and taking
  `dyson.duration_ms` times the level.
* Each world has a light in ‰ that its Sonnenkathedrale works with
  (`Planet::light_permille`). Full light is 1000; Machina-Energetik adds
  `research.energetics_permille`; a swarm adds `dyson.energy_permille` per
  level to the worlds of its owner and of those it feeds; every other world
  of the system stands in its shadow and loses `dyson.shadow_permille` per
  level; the astrophages take `astrophage.energy_loss_permille`.
* The owner releases the energy to the guild, the friends or the buyers of
  shares (a switch each, „Anteile anbieten“ for the sale). Who belongs is
  `sky::Bonds`: the members of the owner's guild (B6), the realms that
  named each other as friends ([Friends](/features/friends.md)), and every
  realm whose bought share still runs; see
  [Monuments on the map](/features/monuments.md).
* The astrophages come once a round at `astrophage.onset_ms` and eat the
  sun of one capital, drawn from the seed. `astrophage.spread_ms` after a
  blight arrived it infests the nearest system (by star distance) that has
  an owned world, is not eaten yet and not fully protected; switch
  `astrophage.spread`. A realm that knows the antidote is shielded: its
  worlds keep their light in an infested system. The blight ends only when
  every owner in the system knows the antidote (#830, #836, #831). The
  search by expedition (B6) and stealing the energy of others are **[U]**.

# Stages, eras and the star date **[V]**

* Twelve stages as in [The first hours](/features/v3-first-hours.md); a
  realm stands on the last one it reached: Landung, Koordinaten
  (Astronomie 1), Erster Flug (Kommunikation 1), Erster Kontakt
  (Kommunikation 3), Kolonien (a second world), Schild und Dock
  (Schildkuppel), Galaxie (Astronomie 3), Zwischen den Galaxien
  (Astronomie 4), Sektoren (`stage.sector_worlds` worlds), Monumente
  (Astronomie 6), Zeichen (the astrophages have come), Der Sturm (the power
  from outside has appeared, see
  [The power from outside](/features/power-from-outside.md)).
* Each stage belongs to an era: Wiege, Fahrt, Reiche, Weite, Monumente,
  Dämmerung, letzte Sterne (the study's `STE`).
* The star date counts tenths, one per `stardate.ms_per_tenth` of game
  time; a round of 30 days reads about „Sternzeit 1.000,0“.
* **The next good step** of a new realm while it stands at most on „Erster
  Flug“: raise the Adamant-Tiefbohrung once, then Astronomie 1, then
  Kommunikation 1, each with why and the window that does it.

# Windows, notices and seeds **[V]**

* Windows of the shell (`server/src/game/windows/research.rs`, drawn by
  `server/resources/js/windows/Forschung.tsx`): `research` (the bar with
  goal, „Nächster Schritt“ with cost and time, „Nächsten Schritt
  erforschen“; the tree with „Erforschen“ or „Als Ziel“ per research),
  `astro` (the horizon, the ladder with „Erforschen“ for the next level,
  the Dyson-Sphäre with „Stufe bauen“, where the energy flows, receivers
  and those in the shadow, „Gilde beliefern“, „Freunde beliefern“ and „Anteile anbieten“ with price
  and term; the
  astrophages), `cmd` (Kommandozentrale: round, rule set from
  `round.ruleset`, star date, era, stage, the next good step, the button
  „Rundgang“) and `rundgang` (the twelve stages, „du bist hier“).
* The header of the game has the button „Horizont“ (`data-n="open"
  data-a="astro"`, the study's `#hz`).
* Notices: the next good step of a new realm as an info in the band; in the
  sheet „Universum“ the astrophages and the Dyson swarms of the systems the
  player knows, with what they mean for the player's worlds. A row with
  details unfolds them on a click (section 51), and its button can carry
  its own label („Missionen öffnen“).
* Seeds of the scenarios forschung, astronomie, dyson-freigabe, astrophagen,
  schieber-universum, erster-schritt and runde-und-zeit from
  `server/seeds/research.json` (test data) on the realm of the study.

# Open **[U]**

* All numbers are first guesses; the simulation sets them.
* What the deep space, halo rings (section 22) and the old texts of the end
  of the round (section 19) add to research.
