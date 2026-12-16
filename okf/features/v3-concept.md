---
type: Specification
title: V3 overall concept - one game from many systems, kept simple to operate
description: The overall concept of v3 drawn from reference games (Homeworld, Stellaris, Heroes of Might and Magic, Crusader Kings 3, trade simulations, Dwarf Fortress, Civilization) - principles, layers of the interface, the delegation ladder, focus-driven disclosure, the two switches classic/modern, and the hand-over to the design study and to the requirements.
tags: [v3, design, concept, proposal]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T16:41:09Z" }
---

# V3 overall concept

**[E]** (owner, 2026-12-06) Peter asked on 2026-12-06 (thread „V3-Gesamtkonzept aus Vorbildern
erarbeiten“): research games that mix what v3 wants to be - Homeworld,
Stellaris, Heroes of Might and Magic, Crusader Kings 3, an economy
simulation of the Hansa kind, politics with interplay between missions,
actions, court and politics as in Dwarf Fortress, advisors as in
Civilization; find out how they are built, how functions are activated
step by step according to the player's focus so nobody is overwhelmed,
how operation stays intuitive while decisions stay powerful; prepare the
Lexicanum for it; name missing concepts, useful additions and gaps in the
logic; start from the assistant's own recommendations and ask little.
The player must be able to switch between classic and modern from round
to round.

**[V]** Everything below is a proposal built on the ideas already
collected ([Ideas of the interface study V3](/features/v3-study-ideas.md),
[The long game](/features/v3-long-game.md),
[The first hours](/features/v3-first-hours.md),
[Politics, peoples and vassals](/features/v3-politics.md)). It decides
nothing for the owner. All numbers are example values. The open points are
in O39 of [Open points](/open-points.md); the gaps are listed in
[V3 gaps](/features/v3-gaps.md).

## 1. The result in one paragraph

V3 is **one map, one court, one ledger**. The map is the place where
everything is looked at and ordered (Stellaris, Homeworld). The court is
the set of persons - advisors, heirs, governors, commanders, the leaders of
peoples - who carry the politics and who also are the way the game hides
complexity: **an advisor is the default setting of a system made visible
as a person** (Civilization, Crusader Kings). The ledger is one shared
record of facts („who did what to whom, by which means“) that every system
writes and every rule reads; it is what makes the systems act on each other
as in Dwarf Fortress, and it is what makes the game explainable, because
every number can answer „Warum?“. What the player sees is limited by a
**stage** (research, size, events) and by his **focus** (what he practises),
but nothing that can hurt him is ever hidden.

## 2. Ten rules of the design

1. **One place.** New mechanics arrive as things on the map or persons at
   court, never as a new menu tree. (Extends „The game zooms out“.)
2. **Three depths per system: Glance, Manage, Master.** Every system works
   at Glance with a sensible default and a single tile; Manage gives the
   normal controls; Master gives all of them. The depth is per system and
   per player ([Progressive disclosure](/features/v3-progressive-disclosure.md)).
3. **The delegation ladder.** For every domain the player may let an
   advisor or governor do it, set a policy, or do it by hand, and move up
   and down without loss. Hand work is never forced and never worthless
   ([Advisors and court](/features/v3-advisors-court.md)).
4. **Nothing that hurts is hidden.** What is not opened is summarised;
   a risk always raises an alert, also in a hidden system.
5. **Every number explains itself.** Each value that comes from a rule has
   a breakdown that can be opened to the rule's Lexicanum article, and
   tooltips contain tooltips ([Lexicanum for V3](/features/v3-lexicanum-concept.md)).
6. **Rules fire, scripts do not.** Content is data; events are rules with
   conditions over the ledger; a generator only writes the situation and
   tags the choices with means ([The ledger](/features/v3-systemic-interplay.md)).
7. **A budget of decisions, not a clock of clicks.** The game clock runs
   on; the player's strategic choices draw from a budget that refills
   (one to three a day, essential ones rarer), so that a player who is
   online more reacts better but not unboundedly more
   ([Gaps](/features/v3-gaps.md), L1 and L14).
8. **Automation is never strictly better than hand and never a
   punishment.** It costs a margin of yield, not a failure.
9. **Prominence follows relevance and zoom level.** On a map the thing the
   player can act on is the strongest; what is far or unknown is small,
   dim and without detail. This is also the design language for the
   zoom-out (the first galaxies must not dominate the far view).
10. **Classic and modern are two switches.** The rule set is per round;
    the interface is per player and can be changed any time. Every modern
    feature has a plain list form so that either interface can use it
    ([Classic and modern](/features/v3-mode-switch.md)).

## 3. The layers of the interface

| Layer | What it is | Reference | Always there? |
|---|---|---|---|
| **Karte** | the one place: worlds, fleets, battles, routes, sectors; semantic zoom | Stellaris, Homeworld, Sins | yes |
| **Karte-Aktionen** | the card „Was kann ich hier tun?“ on every thing | Stellaris right click | yes (built in the study, section 27 of the study ideas) |
| **Kommando** | next good step, at most two further hints, the tutorial voice | CK3 hints and Issues, Civ advisor | yes, slimmed by stage |
| **Lage** | list of what deviates and needs a decision, ranked, capped | CK3 alerts, Stellaris situation log, management by exception | from stage 3 |
| **Hof** | persons: Rat (advisors), heirs, governors, commanders | CK3 council, Old World, Terra Invicta | from stage 4 |
| **Gesetze und Wege** | laws, forms of rule, doctrines, policies per domain | Stellaris policies, CK3 laws | from stage 4 |
| **Chronik** | the ledger as history per thing; „Warum?“ | DF Legends, CK3 opinion | from stage 3, deepens |
| **Lexicanum** | rules, things, traits, means, guides, generated from data | Civilopedia, CK3 encyclopedia | yes, by stage |

## 4. How it fits the existing proposals

* The **four threads** (horizon, energy, finds, renown) and the **fifth
  thread, the mood of the peoples**, stay. The ledger is their common
  record: every thread is a kind of fact.
* The **six epochs** are the large stages. They change what the player
  commands; the delegation ladder is how each epoch hands the lower level
  to a rule („what was a click becomes a setting“ is the same idea).
* The **careers** are the memory of the player's focus. The interface
  reads them: a Händler is offered the route planner at Manage depth
  earlier than a Kriegsherr is.
* **Means** (force, mercy, money, secrecy, …) are the vocabulary of the
  ledger. Section 3 of [The ledger](/features/v3-systemic-interplay.md)
  adds the missing kinds of facts beyond missions and politics.
* **Advisors** of the study (section 15) become the Rat of
  [Advisors and court](/features/v3-advisors-court.md), with three jobs:
  advise, act, remember.

## 5. What this asks of the design study (hand-over)

The thread „V3-Interface als klickbare Designstudie“ checks the design
language and adapts the interface. From this concept it needs:

* semantic zoom with the rule of rule 9 (galaxies at the far level small,
  dim and unlabeled except the own and the known; the weight of a glyph
  follows relevance, not its order of creation);
* Glance, Manage and Master as visible depth switches per window, the
  option „Alles zeigen“ (greyed with reason) as already decided;
* the Lage list and the Chronik with „Warum?“;
* the Rat as a window with the delegation ladder per seat;
* nested tooltips with a link to the Lexicanum;
* the interface switch classic/modern in the options, working while the
  game runs.

## 6. What this asks of the requirements

The thread „Anforderungen für V3 erfassen“ should treat as requirements:
the ten rules above; the five gaps G1 to G5 and the logic gaps L1 to L14 of
[V3 gaps](/features/v3-gaps.md); the Lexicanum coverage test; a list form
for every modern feature; the presets of the feature switches. Architecture
and technology are not decided here (owner, 2026-12-06): this concept
names only the properties the architecture has to carry - one event
ledger, deterministic rules with a seeded generator, content as data, a
list form beside every card, and a headless simulation to test balance.

## 7. Research basis

The reference games and what each one gives are in
[Reference games](/features/v3-reference-games.md).

The guiding concepts of v3 at a glance (show, don't tell, the zoom levels, and
the pointers to these pages) are in [V3 principles](/features/v3-principles.md).

## Abuse potential

Combined review of the concept (individual pages carry their own).

* Hiding: the depth switches hide interface only; an alert always names a
  risk (rule 4). Asset hiding is not touched by this page.
* Information asymmetry: advisors and the Lage list show a player more
  about the world; the size of that advantage and its fair limit are open
  in [Advisors and court](/features/v3-advisors-court.md).
* Combination „delegation ladder × offline play“: an advisor that acts
  offline must not be a way to play 24 hours; the decision budget (rule 7)
  caps what a policy may spend. Test: a deterministic run of a week
  offline with the default policies never spends above the budget.
* Combination „modern interface × classic rules“: the interface never
  shows what the rule set does not have; test: every list form shows only
  data that exists in the round.
