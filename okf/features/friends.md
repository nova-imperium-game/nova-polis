---
type: Specification
title: Friends
description: Two realms are friends once both have named each other in the window „Soziales“; friends are a group a Dyson swarm can feed (study „Soziales“ and §12; build plan B5).
tags: [game, social, relations, monument]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T18:00:00Z" }
---

# Decisions of the owner

* **[E]** Build the whole study; Claude decides the details as [V] (owner,
  2026-12-12), and decides open points on the basis of existing decisions
  (owner, 2026-12-16).

# Rules **[V]**

* `polis_core::friends`, `World.friends`: who has named whom. A realm names
  another (`friends::Order::Name`); once both have named each other they
  are friends. Ending (`Order::Drop`) ends the friendship or the offer on
  both sides; it also withdraws or declines an offer. The command belongs
  to the system `Relations`.
* The study asks for a player name and sends an „Anfrage“; here a realm
  names one of the realms it knows: those with a world in one of its
  systems and the members of its guild. So nobody needs the list of all
  players of a round of 2,000.
* Effect: a Dyson swarm released to the friends feeds the worlds of the
  owner's friends in its system
  ([Monuments on the map](/features/monuments.md)).

# Window „Soziales“ **[V]**

* `server/src/game/windows/social.rs`, drawn by
  `server/resources/js/windows/Soziales.tsx` with the sections of the
  worlds; the menu entry existed already.
* Sections: FREUNDE (n) with „Freundschaft beenden“; ANFRAGEN („X möchte
  dein Freund sein“, „Annehmen“, „Ablehnen“); GESENDET („Anfrage an X“,
  „Zurückziehen“); BEKANNTE REICHE with „Anfrage senden“; what friends
  bring. Actions `data-n="freund"` and `data-n="freund-weg"`, `data-a` the
  seat of the other realm.
* e2e: `e2e/monumente.spec.ts`, seed `szenario-freunde`.

# Open **[U]**

* Messages, the guild tab and the block list of the study's „Soziales“.
* Friends seeing each other's systems through the fog (study: „Freunde
  sehen deine Systeme durch den Nebel des Krieges“) and green on the map.
* A notice when someone asks.
