---
type: Specification
title: Fleets and commanders - formations and stances instead of per-ship orders
description: How the battle and fleet ideas of the study (squadrons, capital ships, rounds, places on the map) become simple to operate in the manner of Homeworld, Sins and Heroes of Might and Magic - a commander as the carrier of command, three levels of command, a limited choice of skills, supply.
tags: [v3, design, fleets, battle]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T16:41:09Z" }
---

# Fleets and commanders

**[E]** Owner, 2026-12-05: battles of many rounds, squadrons with traits,
capital ships with a course and a stance, shields with a direction, battles
as places on the map, mother ships
([Ideas of the interface study V3](/features/v3-study-ideas.md), sections
8, 9, 14 and 17; [The long game](/features/v3-long-game.md), section 6).
This page names how they are operated and how they meet the court.

## 1. Three levels of command

**[V]** After Homeworld (formation and stance, not single ships), Sins
(capital ships with a few abilities) and Heroes of Might and Magic (a hero
carries an army):

| Level | Unit | The player sets | Depth |
|---|---|---|---|
| **Flotte** | all ships at a place | a **stance** (hold, escort, raid, siege) and a **target priority** | Glance |
| **Verband** | a squadron group or a capital ship | formation, side of approach, trait, target point (section 17 of the study) | Manage |
| **Einzelschiff** | one ship (rare ones, mother ships) | abilities, repair, fitting | Master |

The Marschall of the Rat sets stance and priority by the doctrine of the
player at the Rat rung; so a fleet that nobody commands is not lost
(delegation ladder, [Advisors and court](/features/v3-advisors-court.md)).

## 2. The commander

**[V]** Every fleet above a size has a **commander**: a person of the court
(traits, memories, loyalty) as in the study, who is the Rat rung of that
fleet.

* He gives the fleet a **trait** that all its squadrons share by default
  (cautious, bold, flanker), which the opponent can guess from the 3D view
  as the study wants.
* He levels with the fleet's battles (renown). At a level-up the player
  chooses **one of three offered skills** at random from the commander's
  list (HoMM): few choices, each with a price, never a wall of options.
* He can die in battle, and the fleet then runs under its traits until a new
  commander is named; the heir logic of the court applies.
* His **loyalty** is a ledger sum
  ([The ledger](/features/v3-systemic-interplay.md)): a commander who
  was passed over, never rewarded or whose fleet was thrown away has facts
  against the ruler. A commander with low loyalty and the trait
  „ehrgeizig“ may plot; the loyalty is shown, the plot only if the
  Späher finds it.
* A **mother ship** has a captain with the same record: the mother ship
  is where the Nomad career lives.

## 3. Rounds and the clock

**[V]** A battle is a process in rounds at a fixed interval
([The long game](/features/v3-long-game.md), section 6). The player's
choices per round are the **decision** of the battle: one stance or
formation change per fleet per round, nothing else, so that a battle of
days is a few considered choices and not a vigil. With „auf Gedeih und
Verderb“, retreat and relief as the only other orders.

## 4. Supply

**[V]** Gap G15 of [V3 gaps](/features/v3-gaps.md): a fleet far from a
base, a harbour or a mother ship lacks supply (Promethium is the first
supply already, [Auspex-Sondenschiff](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/auspex-probe-ship.md) uses
it as the running cost). Proposal: a fleet has a **range of supply** around
bases and supply routes of the trade
([Trade](/features/v3-economy-hansa.md)); beyond it its fuel use rises and
repair stops. That is what gives distance, the Nomad and the convoy a
purpose, and it is the reason a big fleet cannot be everywhere.

## 5. Open

* **[U]** The list of commander traits and skills and their prices.
* **[U]** The supply range and the cost beyond it.
* **[U]** Whether classic rounds (without commanders) use stances only
  (**[V]** yes).

## Abuse potential

* **Hiding a fleet far away:** a fleet beyond supply range loses fuel and
  repair but stays visible to Auspex and reachable; a fleet cannot be
  parked beyond reach. Test: send the fleet to the farthest known target and
  assert that it stays on the map and in reach and that its upkeep rises.
* **Commander as a bribe target:** bribing a commander is an intrigue with a
  visible chance; it needs the Späher; a successful bribe makes the
  fleet defect with at most its traits and a share of its ships for a
  limited time, never all of it at once; an alert tells the owner.
  Test: a bribe at 100 % leaves the owner an alert in the same tick.
* **Re-rolling commanders by sacrificing them:** a commander's death in a
  deliberate loss gives the fleet and the ruler facts of reckless use and
  the offered skills are seeded per commander; test: a sequence of
  sacrificed commanders never reaches a better seeded list.
* **Offline battles:** the stance and priority of the Rat rung apply; a
  battle against an offline player gives him a stance at the doctrine, and
  the protection of small players of [The long game](/features/v3-long-game.md),
  section 10, stays open.
