---
type: Specification
title: Interplay matrix of v3 - which system acts on which, tested
description: The matrix of the systems of the v3 study (trade, pirates, influence, relations, mood and politics, supply, energy, fleets, missions and talks, the band, map and 3D view), the state of every coupling (works and is tested, only shown, missing), the integration tests behind it and the conclusions for requirements, talks, decisions and missions.
tags: [v3, design, systems, testing]
status: draft
---

# Interplay matrix: which system acts on which

**[E]** (owner, 2026-12-09) A consequence like clearing a pirate nest
is marked at the decision: when the pirates stand under the protection
of Kaltmark, Kaltmark's mood towards the player worsens when the nest
is cleared; an escort does not have that effect.

**[E]** (owner, 2026-12-09) Such complexity can be checked by tests:
not only scenarios for the interface, also the interplay between the
systems is described by detailed integration tests and identified in
the requirements.

**[E]** (owner, 2026-12-09) A matrix is created which system interacts
with which, and further documents are derived from it on how they do
it. Questions to answer: how food influences a worsening relation, how
missions take it up, whether these systems take up the relation, and
whether talks, decisions and missions get new choices from it or not.

This page continues [The ledger](/features/v3-systemic-interplay.md),
which proposes the shared record of facts. Here the couplings are
counted on the study as it stands and each one has a test. The tests
live with the study (project files, `v3-studie/metrik/zusammenspiel.js`):
each loads the study at a fixed stage, performs one action and checks
the effect in **another** system. A test of kind „soll“ must hold. A
test of kind „Lücke“ names a coupling that the requirements ask for and
the study does not have; it is listed and reports „geschlossen“ once it
holds.

## 1. The matrix (study of 2026-12-09)

W = works and is tested · A = only shown as a number or text, no effect
· L = missing, a gap test exists · blank = no coupling intended so far.
The row acts, the column is affected.

| acts \ affected | Trade | Pirates | Influence | Relations | Mood, politics | Supply, goods | Energy, output | Fleets | Missions, talks | Band | Map, 3D |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **Trade and routes** | | W Z01 | W Z02 | W Z03 (none, by intent) | | | | | | W Z04 | W |
| **Pirates** | W Z06 | | W Z07 | W Z05 | | L L03 | | | | | W |
| **Influence** | A (toll, fewer raids) | A | | | L L08 | | | W Z09 | | L L08 | W |
| **Relations (houses, powers, guild)** | | | W Z11 | | | | | L L04 | L L05 | L L04 | W |
| **Mood and politics** | | | | | | | L L02 | | W L07 (4 of 41 choices) | W Z16 | W Z12, Z14 |
| **Supply, food, goods** | | | | | L L01 | | | | L L06 | W | W Z15 |
| **Energy** | | | | | | | L L10 | | | W | W |
| **Fleets** | W (escort) | W (clearing) | | | W Z13 (garrison) | | | | | | W |
| **Missions and talks** | | | | W (houses) | W | | | | | W | |
| **Chronicle** | | W Z08 | | | W | | | | | | |
| **Laws (flood of laws)** | | | | | W Z27, Z28, Z29, Z31 (court, council, council of estates) | | | | W Z32 (preview at the decision) | | |
| **Council (loyalty)** | | | | | | | L L11 | | | | |

32 couplings are tested and hold in the run of 2026-12-10 (Z24 to Z26
for the empire overview, Z27 to Z32 for the flood of laws, section 87 of
the ideas). 11 expected couplings were tested as
gaps: 10 are missing, 1 turned out to exist (missions do read and change
the mood of a world).

## 2. The tests

| ID | From → to | Statement | Value measured |
|---|---|---|---|
| Z01 | trade → pirates | an escort lowers the loss in the pirate area | 23 to 6 % |
| Z02 | trade → influence | an escort raises influence along the route and ends the contest for 1:39 | 55 to 62 %, contested to not |
| Z03 | trade → relations | an escort worsens no relation | unchanged |
| Z04 | trade → band | an escort takes the concern of the plundered route out of the band | 1 to 0 |
| Z05 | pirates → relations | clearing the nest costs standing with the patron Kaltmark and gains standing with the guild of navigators | 22 to 12, 61 to 64 |
| Z06 | pirates → trade | clearing the nest reopens the route | plundered to running |
| Z07 | pirates → influence | clearing the nest lets influence flow again | 10 to 44 % in 1:22 |
| Z08 | pirates → chronicle | the clearing stands in the chronicle with its reason | entry names Kaltmark |
| Z09 | influence → fleets | more influence at the target shortens the flight | factor 0.98 to 0.93 |
| Z10 | influence → resources | a beacon costs resources of the active world and raises influence behind it | 60,000 off, 10 to 46 % |
| Z11 | relations → influence | a broken alliance tears the corridor; 1:15 becomes contested | 59 to 0 % in 1:28 |
| Z12 | politics → 3D view | a garrison shows on the surface and ends the unrest there | unrest off |
| Z13 | politics → mood | a garrison leaves resentment on the world | memory of −12 |
| Z14 | politics → 3D view | a feast shows on the surface | banners |
| Z15 | supply → 3D view | missing food leaves quarters dark, thins the traffic, silences the dock | 100 to 25 % |
| Z16 | mood → band | a world under mood 40 raises a concern in the band | three concerns |
| Z17 | politics → mood | the home world has a fixed bonus on its mood, other worlds have none | Aurelia 80 at base 72, bonus +8 |
| Z18 | politics → mood | the bonus moves with the seat of the ruler | Aurelia 80 to 72, Nox 81 to 89 |
| Z19 | politics → resources | moving the seat costs resources of the active world | 120,000 Adamant, 60,000 Psikristall |
| Z20 | politics → politics | after a move the seat is locked; a second move fails and costs nothing | locked for 26 weeks |
| Z21 | occupation → mood | under occupation the bonus of the seat is negative | Aurelia 80 to 64 |
| Z22 | occupation → politics | under occupation the seat does not move without consent | seat stays |
| Z23 | relations → politics | the consent of the occupier depends on the standing | refused at 22, granted from 50 |
| Z27 | laws → court | from the third law in eight weeks every advisor at court loses attitude, and the law takes effect | 36/26 to 34/21 |
| Z28 | laws → council | two laws are taken, from the third every seat loses loyalty | 62/78/46/71/66 to 59/76/41/68/63 |
| Z29 | laws → mood | only worlds with a council of estates remember the flood of laws | Vesper only |
| Z30 | time → laws | after eight weeks a law no longer counts; the next costs nothing | 6 to 0 |
| Z31 | laws → picture of the council | the picture murmurs only once more laws count than accepted | calm to murmuring |
| Z32 | laws → decision | what the decision shows beforehand happens exactly | predicted equals result |
| L01 | supply → mood | hunger lowers the mood of the world | **missing** |
| L02 | mood → output | low mood lowers the output (the band threatens 40 % less) | **missing** |
| L03 | pirates → goods | clearing the nests also ends „Piraten plündern deine Konvois“ of the goods lanes | **missing**: two pirate systems side by side |
| L04 | relations → war | Kaltmark reacts when standing falls (attack, demand or talk) | **missing** |
| L05 | relations → missions | a mission choice depends on the standing with a house | **missing**: 0 of 41 choices |
| L06 | supply → missions | missions take up a lack of food or goods | **missing**: 0 of 41 choices |
| L07 | mood → missions | missions read or change the mood of a world | exists: 4 of 41 choices |
| L08 | influence → mood | a contested system raises unrest or an event | **missing**: only a red note |
| L09 | influence → reports | more influence lets reports age more slowly | **missing**: number only |
| L10 | energy → output | too little energy lowers the output rate | **missing**: shown in 3D and as a notice only |
| L11 | council loyalty → output | a seat with low loyalty runs its systems worse | **missing**: loyalty is shown only |

## 3. Conclusions

Answers to the owner's questions, from the study as it stands:

* **How does food influence a worsening relation?** Not at all so far.
  Food decides how many inhabitants a world carries and what the 3D
  view shows, but it writes nothing into the memory of the world, so
  the mood does not move (L01), and no house or power reads it.
* **Do missions take it up?** Missions read and change the mood of a
  world in 4 of 41 choices. No choice asks for the standing with a
  house or power (L05), none reacts to hunger or missing goods (L06).
* **Do these systems take up the relation?** Relations are written by
  talks with houses, by court decisions and now by clearing a nest.
  They are read by influence (alliance corridors) and by the risk of a
  succession dispute. Trade, fleets, missions and the band do not read
  them: a standing that falls to 0 has no consequence (L04).
* **Are there new choices in talks, decisions and missions?** No. The
  options are fixed per talk and per mission step. Nothing adds or
  removes an option because of a relation, a shortage or an influence
  state.

What follows **[V]**:

1. One shared record, as [The ledger](/features/v3-systemic-interplay.md)
   proposes: clearing a nest, hunger on a world, a contested system and
   a fallen standing are facts with an author, a target and a weight.
   Today each system keeps its own numbers, which is why the pirates of
   the map and the pirates of the goods lanes do not know each other
   (L03).
2. Every decision names its side effects on other systems at the place
   of the decision, the way the nest now does („Ansehen bei Kaltmark
   sinkt von 22 auf 12“), and the echo on the map shows them. The
   scenario measure can count this as a fact that must stand there.
3. The gaps are ordered by how often the player meets them: L01 and
   L02 (supply, mood, output) close the loop the band already promises;
   L04 and L08 give relations and contested systems a consequence;
   L05 and L06 let missions and talks offer or lock a choice by
   standing or shortage; L03 merges the two pirate systems; L09 and
   L10 turn shown numbers into effects.
4. Each closed gap moves from „Lücke“ to „soll“ in the test file, so
   the matrix and the tests stay one list.

## 4. Open

* **[U]** Which of the gaps are wanted, in which order, and with which
  values.
* **[U]** A standing with the other players (Kaltmark, Nyx-Bund) is new
  in the study and an example value; whether the game keeps such a
  number for players or only for houses led by the game.
* **[U]** The matrix covers the systems the study simulates. Battles,
  research, the guild and the end of the round are not in it yet.
* **[U]** For the game itself the same statements become integration
  tests of the game code in the CI gate once the systems exist there.
