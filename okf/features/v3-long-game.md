---
type: Specification
title: The long game - one arc from the first mine to the war of galaxies
description: Proposal of how the owner's ideas of 2026-12-05 become one game instead of many systems - six epochs, the threads that run through all of them, the careers of the players, sectors, battles on the map, and what feeds what.
tags: [v3, design, proposal]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T16:41:09Z" }
---

# The long game: one arc

**[E]** The owner asked on 2026-12-05 (thread of the interface study V3):
the ideas must feel like one piece and not like systems that do not mesh;
they must flow into each other, allow different styles of play, and every
player finds himself in them with his own focus. The ideas themselves are
in [Ideas of the interface study V3](/features/v3-study-ideas.md).

**[V]** Everything below is the assistant's proposal of how they fit
together. Nothing is decided, nothing is built, all numbers are example
values. Open questions: O37 in [Open points](/open-points.md).

## 1. The one idea: the game zooms out

The player always does the same three things - **look, set a direction,
step in by hand** - but the thing he does them to grows: a field, a world,
a system, a sector, a galaxy. Each epoch adds one level above and hands
the level below to a rule the player has set. Nothing is taken away: he
can zoom down to a single field at any time and place it himself.

So the star map is the one place of the game. Zoom is the rank of command.
The same card „Was kann ich hier tun?“ answers on every level, a battle is
a place on the map one zooms into, and a new mechanic never arrives as a
new menu but as a new thing on the map.

## 2. Four threads that run through all epochs

A system belongs in the game when it hangs on at least two of these.

| Thread | What it is | Early | Middle | Late |
|---|---|---|---|---|
| **Horizon** | what the player sees is what he can do (Astronomie, fog, Auspex) | own system, neighbours | galaxy, guild borders | other galaxies, deep space |
| **Energy** | what everything runs on, and what it costs the world | solar, fusion | macropolis and pit: output against pollution, the planet burns out | Dyson swarm, the star itself; astrophages eat it |
| **Finds** | things one cannot simply build: items, recipes, blueprints, maps, dark matter | expedition finds | equipment, recipes, mission devices | blueprints of whole technologies, sold to others |
| **Renown** | what one's units and one's name have lived through | first reports | veterans, the Herold | flagships with a history, careers, the chronicle of the round |

How they pull on each other:

* **Energy pushes the horizon.** A macropolis and a pit yield more and
  more and ruin their planet; deposits and places such as the Schlund run
  dry. Who wants to keep growing has to look further - new worlds, then
  new systems, then the star itself. Exhaustion is the motor of expansion,
  not a punishment.
* **The horizon yields finds.** Every stage of Astronomie puts new kinds
  of places on the map, and every kind of place gives something no factory
  gives: finds at the asteroid belt, dark matter at the stream, heavy
  elements in the Aschenkrone, blueprints in the far galaxy.
* **Finds become renown.** A found shield is fitted, taken apart for its
  recipe or traded. A fleet that carries it and survives becomes a
  veteran. A veteran fleet that falls is news.
* **Renown comes back as energy and horizon.** A career opens things
  (section 4), the Herold makes offers and threats public, and a name that
  is known gets partners - or hunters.

## 3. Six epochs

The length is given as a share of the round; section 8 has the time scale.
An epoch does not end by the calendar alone: the player enters the next
one by research (Astronomie), and the round as a whole moves on by events.
So a late or slow player is never locked out - what others have already
discovered becomes cheaper to learn, and star maps can be traded.

| # | Epoch | Share | The player commands | New on the map | New to do |
|---|---|---|---|---|---|
| 1 | **Heimat** | 0-5 % | fields of one world | the own system | build on fields, first mines and first district, classic research, the neighbour in the same system |
| 2 | **Nachbarschaft** | 5-20 % | several worlds | neighbouring systems, then the sector; the fog | scout and spy, colonies, first trade and first raids, solo missions of NPCs, expeditions to position 16, moons, the guild |
| 3 | **Galaxie** | 20-45 % | systems | the whole galaxy, its core, influence areas | macropolis and pit come of age and pollute, sieges, unions, raids for groups, items and recipes, veterans, the first mother ship as a moving base, the core passage |
| 4 | **Zwischen den Galaxien** | 45-70 % | sectors | other galaxies and star types, the stream of dark matter, the Schlund, the Aschenkrone | sectors with a focus, salvage operations from a mother ship, risky routes, story chains of missions, trade in technologies, battles that last days |
| 5 | **Tiefer Raum** | 70-90 % | a galaxy, or a niche | the far galaxy, Dyson spheres, first signs of another power | the Dyson swarm, the astrophage crisis (solved together or exploited), places run dry, galaxies drift and collide |
| 6 | **Der Sturm von außen** | 90-100 % | alliances of galaxies | the NPC power moves in | hold together against it or use the chaos; the Endzeit ([Endzeit](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/endzeit.md)) and the chronicle of the round |

What each epoch hands down: in epoch 3 a world can follow a building
template, in epoch 4 a sector follows a focus, in epoch 5 a galaxy follows
a doctrine. What was a click becomes a setting, and the setting stays
visible and can be overruled on the spot.

## 4. Careers: every style has its own way up, and needs the others

Every action already gives experience with a reason (the study shows
this). The proposal sorts these reasons into careers. A career is not a
class chosen at the start: it grows from what the player does, he can
follow several, and the highscore gets a category for each
([Highscore categories](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/highscore-categories.md)).

| Career | Grows by | Its strength late in the game | Needs from others |
|---|---|---|---|
| **Herrscher** (economy and order) | fields, macropolis, sectors, the Dyson swarm | more sectors per governor, cheaper overdrive, shares of a swarm to hand out | protection, finds for the overdrive, new places |
| **Kriegsherr** (war) | battles, sieges, veterans | larger unions, fleets keep more experience, better salvage after a battle | supply, intelligence, equipment |
| **Erforscher** (discovery) | Astronomie ahead of the others, expeditions, story chains | sees further and earlier, safer risky routes, finds blueprints | escorts, buyers for maps and blueprints |
| **Händler und Schmied** (trade and craft) | exchange, convoys, recipes, special orders | builds mission devices and equipment for others, lower fees, escrow | raw finds, safe routes |
| **Nomade** (the moving base) | time away from a home world, mother ships | builds and repairs on the move, supports sieges and salvage anywhere | places to salvage, a harbour after a loss |

The crossings are the point. A raid needs a device only a Schmied builds
quickly. A Herrscher's swarm darkens the sun for the neighbour unless he
shares it. An Erforscher finds the antidote and decides who gets it and
at what price. A Kriegsherr's siege goes faster with a Nomade's mother
ship in the orbit. Missions are matched in the background so that the
reward of one player is the need of another
([ideas](/features/v3-study-ideas.md), section 4).

## 5. Commanding hundreds of worlds

* **Sector.** A group of systems the player draws on the map (by default
  his influence areas). A sector has a **focus** - Eco, Militär,
  Forschung, Ausbeutung, Festung - and a **budget** (share of the output
  it may spend by itself).
* **Statthalter.** Each sector has a governor, an NPC with experience and
  one or two traits, who carries out the focus: building templates on the
  fields, balancing stocks by convoy, keeping a defence. He gains
  experience as buildings do, and an item can change what he is good at.
  This is the same experience and item system as for fleets, one level up.
* **Management by exception.** The player does not see hundreds of worlds,
  he sees what deviates: a sector that falls behind its focus, an attack,
  a stock that runs over, a decision the governor may not take (declare
  war, tear down, spend dark matter). The „Lage“ of the study becomes this
  list.
* **Stepping in.** Every world can be pinned „von Hand“. Then the governor
  leaves it alone, or - one field placed by hand - builds around it. The
  path stays: galaxy, sector, system, world, field, with the same card on
  each level.
* **Unlocking.** Sectors come with a research in the manner of
  „Verwaltung“ in epoch 4, the number of sectors with the career
  Herrscher. Before that the player has few enough worlds to do it by
  hand, and that is the classic feeling of the start.

## 6. Battles are places on the map

* A battle is not a result but a process: it has a place, a start, rounds
  at a fixed interval, and it ends by victory, retreat or the order „auf
  Gedeih und Verderb“. While it runs, reinforcements can arrive, a third
  party can join, a mother ship can be brought up. That makes distance,
  speed and moving bases matter, and it gives friends time to help.
* State outlives the battle. Large ships have a hull and subsystems
  (drive, weapons, shield, core) that fail one by one; swarms have one
  state per squadron. A battered fleet stays battered until it is repaired
  in a shipyard or at a mother ship - the repair the owner wants to talk
  about later belongs here.
* The same events feed three things: the live view for those allowed to
  see it (own world, own fleet, or spied by Auspex), the report, and the
  cut of the Herold with an automatic camera.
* Debris stays on the map, is salvaged, and forms a moon over time when
  the probability says so. A Weltenbrecher leaves a broken planet - and a
  new place to mine.

## 7. A world that is not finished

* **Content as data.** A mission is a chain of steps from a kit of step
  types, a place is a kind with yields and risks, an event is a trigger
  with stages. New content is a row in the database, not a release.
* **Generated, then curated.** An AI connection may propose missions,
  story chains, places and names; they enter a round only after the
  operator has approved them in the admin panel, and the rules that decide
  outcomes stay deterministic
  ([Determinism of the rules](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/architecture/determinism.md)).
* **A universe that moves.** Places run dry and new ones appear; late in a
  round galaxies drift, merge and exchange systems; planets can collide.
  These are announced events with a long warning, shown on the map, so
  they are something to plan for and to fight over, not a random loss.
* **A power from outside.** Far away, NPC powers sit from the start and
  are found late (epoch 5). The more the players look and take, the
  earlier it stirs; in epoch 6 it moves in. It scales with the number and
  strength of the players, so a small group of friends gets a fight it can
  win together.

## 8. Time scale

* **[E]** About five years at speed 1x until the clash with the powers from
  outside, so about one year at 5x, which feels right with the classic
  rules (owner, 2026-12-05).
* **[V]** With the shares above, at 5x: Heimat about two and a half weeks,
  Nachbarschaft eight weeks, Galaxie three months, Zwischen den Galaxien
  three months, Tiefer Raum ten weeks, Der Sturm five weeks. A shorter
  round stops after an earlier epoch: the round setting names the last
  epoch, and everything after it is not offered.
* **[V]** The start is the classic game with the new interface: epoch 1
  and 2 need nothing of the later systems.

## 9. What this means for the build order

**[V]** In the order in which each piece is useful by itself:

1. the map as the one place with the action card and the fog in three
   steps (study: built);
2. Astronomie as the gate of the epochs, and „offered“ per epoch (uses
   #373 and #375 of [v3](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/ops/v3.md));
3. macropolis and pit with pollution, as the visible price of growth;
4. finds: inventory, equipment, recipes, with missions as data;
5. experience for fleets, defence, buildings and governors;
6. battles as a process, first as rounds over time without 3D, then the
   live view;
7. sectors with a focus;
8. mother ships and salvage operations;
9. the events of the late game: places that run dry, astrophages, the
   Dyson swarm, the power from outside.

## 10. Open

* **[U]** Whether a career gives fixed bonuses or only titles and access.
* **[U]** How much a governor may decide, and what a careless focus costs.
* **[U]** How battles over days treat players who are offline, and what
  protects a small player from being held in a battle.
* **[U]** How the macropolis and the moving base look per race
  (the owner: later).
* **[U]** Which epochs belong to the rule set „Modern“ only (O36).
