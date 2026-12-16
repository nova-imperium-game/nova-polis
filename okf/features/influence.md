---
type: Specification
title: Influence along corridors
description: Influence flows from the capital along the corridors of a realm and loses points per jump; beacons, shares of several powers per system, control, say and presence, contested systems, the preview of every decision (ideas §83; build plan B5).
tags: [game, influence, beacons, politics]
status: draft
generated: { by: "agent:claude", at: "2026-12-13T06:05:23Z" }
---

# Decisions of the owner

* **[E]** Fields of influence bring advantages and are worth enlarging;
  several factions in one system must be handled (owner, 2026-12-09, ideas
  §83).
* **[E]** Build the whole study; Claude decides the details as [V] (owner,
  2026-12-12).

# Rules **[V]**

* `polis_core::influence`. From the system of the capital
  (`influence.source` points, also 100 %) influence flows along the
  corridors of the realm and loses per jump `influence.loss_jump`, over a
  plundered route without escort `influence.loss_plundered`, over an ally's
  corridor `influence.loss_ally`, through the stream to another galaxy
  `influence.loss_stream`; to an own beacon only its own loss.
* Corridors: warp routes the realm surveys (`OpenCorridor`, from a system it
  reaches to a known one, `influence.corridor_adamant`), trade routes (laid
  by B1 through `Influence.corridors`), ally corridors. An escort on a
  plundered corridor (`Escort`) takes the extra loss away; B1 couples its
  routes and escorts to these corridors.
* Shares: every realm with a corridor or its capital in the system, plus the
  powers led by the game; scaled to 100 % when they add up to more. Control
  from `influence.control`, a say from `influence.say`, presence from
  `influence.presence`. Two sides at `influence.contested` or more make the
  system contested; allied powers count as one side. A command that makes a
  system contested costs every owned world there `influence.contested_weight`
  of mood (`politics::Cause::Contested`, once; it fades as every memory).
* Beacons need a say, one per system: Astropathenchor, Relais,
  Navigatorhaus, prices in `[influence.*]`.
* Fleets fly faster by `influence.speed_permille_of_share` of the own share,
  plus `influence.navigators_speed_permille` at an own Navigatorhaus
  (`influence::speed_bonus`, for B2).
* Every command writes a `Shifted` event per system whose share moved.
  Every decision shows its effect before it is taken: „1:39 von 55 auf
  62 %, nicht mehr umstritten“ (`influence::preview`).

# Windows **[V]**

`einfluss` (table, decisions, thresholds) and `einfluss:<g:s>` (one
system). A system picked on the map shows the same lines and decisions as a
part of the window `auswahl` (`windows::influence::selection` in
`SELECTION_PARTS`), for every known system where the realm has influence or
a corridor or a power holds a share. A row of the table opens that selection
with the shell's handle `zeige` (`data-a="sys:<g:s>"`).

# Open **[U]**

* Where the powers led by the game hold shares in a real round; today only
  the scenarios set them. Whether shares of powers move.
* Fresher reports, cheaper convoys, fewer pirates and more loyal governors
  wait for B1, B3 and B4.
