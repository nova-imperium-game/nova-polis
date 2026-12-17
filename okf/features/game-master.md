---
type: Specification
title: The game master
description: Role gm without a realm, the GM surface /gm with the tables of the realms, interventions with a mandatory reason, compensation booked on top, the read-only player view and the log (#168).
tags: [game, admin, game-master, support, audit]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T21:49:54Z" }
sources:
  - { id: nova-polis-168, resource: "https://github.com/nova-imperium-game/nova-polis/issues/168" }
---

# Decisions of the owner

* **[E]** Game-master tools as in World of Warcraft: a game master (GM)
  evens out faults and shortcomings of the system for single players, for
  every system, quickly and easily (owner, 2026-12-16, #168).
* **[E]** The GM is a role of its own without a realm. A GM account comes
  only from an invitation as GM in the admin panel; a player account never
  becomes a GM. A GM cannot play and is invisible to the others (owner,
  2026-12-16, #168).
* **[E]** The admin panel and the GM surface are surfaces of their own,
  apart from the game; players have no access. An admin can switch to the
  GM tools. The main view of the GM surface are tables and overviews; the
  galaxy map as the player sees it is useful but second (owner, 2026-12-16,
  #168).
* **[E]** First scope: look at a realm as its player sees it, credit and
  deduct goods and money (also take away what was gained unlawfully),
  delete fleets, reset a stuck fleet, convoy or mission, message the player,
  take back single actions of a player (owner, 2026-12-16, #168).
* **[E]** Taking back an action is a compensation from now on: plus or
  minus is booked on top as a marked manual change; nothing is recomputed
  or replayed (owner, 2026-12-16, #168).
* **[E]** Crediting and deducting are unlimited; a reason is mandatory;
  everything is logged without gaps. The GM decides per action whether the
  player gets a notice (owner, 2026-12-16, #168).
* **[E]** Impersonating a player means only looking and moving: the GM sees
  exactly what the player sees and navigates freely, but does not act as the
  player; changes go through interventions with a reason. The GM gets its own
  logged session and never the token of the player (owner, 2026-12-16,
  #168).
* **[E]** The GM can jump with one click into the view the player has open
  right now, for good support (owner, 2026-12-16, #168). Not built yet [U].
* **[E]** The email of a GM is not used by any other account; a GM always
  has a second factor (a passkey counts). Built by the login thread (owner,
  2026-12-16, #168).

# How it is built [V]

* Role `gm` (`models::ROLE_GM`, `User::is_gm`); `User::is_master` is a GM
  or an admin. The invitation form of the admin panel chooses the role.
  `seats::store` refuses GMs and admins; the login of a GM opens `/gm`, of
  an admin `/admin`; `/` sends a GM or admin without a chosen realm to its
  surface.
* `/gm/reiche`: a row per realm (seat, name, worlds, Adamant, ore, notices
  kept). `/gm/reiche/{seat}`: worlds with every store, the ore of the home
  world, the actions of the player (`game_events` by actor, newest first,
  `gm.action_rows`) with „Ausgleichen“, the interventions in the realm and
  the forms „Lager buchen“, „Erz buchen“, „Nachricht“.
* An intervention is a command of the rules (`polis_core::gm`,
  `Command::Gm`), stored and replayed like a player's, so the world stays
  the sum of its commands. Refused: unknown realm, empty reason or longer
  than `gm.reason_max_chars`, a booking of 0, a world of another realm, a
  store below zero.
* „Ausgleichen“ fills the form with the bookings that take the known costs
  of the action back (building, facility, workshop); the GM checks and
  books. Other actions the GM evens out by hand.
* The event of an intervention has the action „Spielleitung“: the public
  feed leaves it out. With a notice the realm keeps it (`World::gm`, the
  newest `gm.notes_kept`) and sees it in the tab „Funk“ of the band as
  „Spielleitung: <change>“ with the reason, without the name of the GM.
* The log (`audit_entries`, role `gm`): `gm.read` for every page,
  `gm.view` for every chosen realm, `gm.adjust`, `gm.adjust-ore`,
  `gm.message` with the sentence „Spielleitung: <change> für <realm> –
  <reason> (mit Hinweis|still)“.
* Player view („Spieleransicht“): `POST /gm/ansehen` sets
  `users.viewing_seat` of the GM account; `/` and `GET /fenster/{key}` then
  show the game of that realm (map with its fog, windows, band) with every
  action locked; `POST /handeln` stays 403. Seat 0 ends it.
* Admin and GM run on their own host and port in production (admin panel
  thread, owner 2026-12-16); the routes of this page stay the same.

# Open [U]

* Part 2: the jump into the current view of the player (open windows and
  pick of the map).
* Part 3: delete a fleet, reset a stuck fleet, convoy or mission.
* Tickets of the players land on the GM surface (own thread).
