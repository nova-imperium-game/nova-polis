---
type: Specification
title: Interplay matrix of v3 - which system acts on which, tested
description: The matrix of the systems of the v3 study (trade, pirates, influence, relations, mood and politics, supply, energy, fleets, missions and talks, the band, map and 3D view), the state of every coupling (works and is tested, only shown, missing), the integration tests behind it and the conclusions for requirements, talks, decisions and missions.
tags: [v3, design, systems, testing]
status: draft
generated: { by: "agent:claude", at: "2026-12-11T23:07:12Z" }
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
| **Pirates** | W Z06 | | W Z07 | W Z05 | | W L03 | | | | | W |
| **Influence** | A (toll, fewer raids) | A | | | W L08 | | | W Z09 | W L09 (reports) | W L08 | W |
| **Relations (houses, powers, guild)** | | W L04 | W Z11 | | | | | W L04 | W L05 | W L04 | W |
| **Mood and politics** | | | | | | | W L02 | | W L07 (6 of 44 choices) | W Z16 | W Z12, Z14 |
| **Supply, food, goods** | | | | | W L01 | | W L02 (via mood) | | W L06 | W | W Z15 |
| **Energy** | | | | | | | W L10 | | | W | W |
| **Fleets** | W (escort) | W (clearing) | | | W Z13 (garrison) | | | | | | W |
| **Missions and talks** | | | | W (houses) | W | | | | | W | |
| **Chronicle** | | W Z08 | | | W | | | | | | |
| **Laws (flood of laws)** | | | | | W Z27, Z28, Z29, Z31 (court, council, worlds by form), Z39–Z46 (form of government, standing fit), Z47–Z52 (other advisors) | | | | W Z32 (preview at the decision) | | |
| **Council (loyalty)** | | | | | W Z37 (revolt) | | W L11, Z36 | | | | |
| **Administrative laws** | | | | | W Z34 | | | | | | |
| **Ordal (mining, uprising)** | | | | W Z56 (sixth house), Z60 (hoarding) | W Z53, Z55 (wave) | W Z54 (Richtquarz) | | W Z54 (gates between galaxies) | W Z57 (guild mission) | W | W |
| **Dark matter** | | | | | | | | W Z58 (stream collapses), Z59 (price and contract), Z64 (flight order) | | | |
| **Gate wear (freight)** | | | | W Z70 (hacking a lock) | | W Z68 (Richtquarz by wear), Z69 (help with Adamant) | | W Z65 (wear by direction), Z66 (slower, risky), Z67 (collapse), Z71 (corridor exit) | | | |

82 couplings are tested and hold (study of 2026-12-11): Z01 to Z71
(Z24 to Z26 for the empire overview, Z27 to Z52 for the flood of
laws, section 87 of the ideas, Z53 to Z71 for Ordal and gate wear, section 89) and the former gaps L01 to L11, which
are now tests of kind „soll“ under their old IDs: L07 turned out to
exist, nine were closed on 2026-12-10 (#39), and L11 (council loyalty on
output) with the grading of loyalty. No gap is left.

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
| Z29 | laws → mood | every world measures the flood by its own form against the form of the seat world | Nox and Vesper under a governor |
| Z30 | time → laws | after eight weeks a law no longer counts; the next costs nothing | 6 to 0 |
| Z31 | laws → picture of the council | the picture murmurs only once more laws count than accepted | calm to murmuring |
| Z32 | laws → decision | what the decision shows beforehand happens exactly | predicted equals result |
| Z33 | traits → council | the thorough treasurer loses more loyalty than the loyal marshal | −4 against −2 |
| Z34 | administrative laws → flood of laws | an administrative law counts like any law | third costs attitude |
| Z35 | council loyalty → laws | under 30 a seat blocks the laws of its area | taxes stay, conscription passes |
| Z36 | council loyalty → output | under 15 the treasurer leaves, output −20 %, re-staffing lifts it | 1.68 to 1.34 to 1.68 |
| Z37 | council loyalty → mood | an ambitious seat rebels instead of leaving; every world loses mood | all worlds remember |
| Z38 | time → council loyalty | a seat regains 2 loyalty per week up to its start | 59 to 61 to 62 |
| Z39 | form of government → flood of laws | the form of the seat world sets the threshold | people 0/0/0/2, estates 0/3/6/9 |
| Z40 | form of government → flood of laws | under rule of the people a repeal takes a law out of the count | 2 to 1 |
| Z41 | council of estates → laws | the houses block laws on their rights under mood 50; repeal passes | taxes stay |
| Z42 | form of government → council loyalty | under tyranny the council does not block; under 15 the treasurer flees, the other advisors defect | treasurer leaves, spymaster defects |
| Z43 | form of government → flood of laws | under tyranny a repeal counts twice | 1 to 3 |
| Z44 | form of government → flood of laws | under rule of the people a flood is remembered longer | 6 to 12 weeks |
| Z45 | form of government → mood | standing fit: a democracy gains when the seat world becomes a rule of the people, loses under tyranny | 81 to 92, 74 |
| Z46 | form of government → decision | moving the seat names the change of fit per world, and it happens | named = happened |
| Z47 | council (marshal) → fleets | loyalty under 50: every flight 10 % longer, the flight order says so | ×1.1 |
| Z48 | council (spymaster) → reports | sabotage under 30: reports age a quarter faster | 54 h to 68 h |
| Z49 | council (astronomer) → research | loyalty under 50: new research 10 % longer | 14 to 15 |
| Z50 | council (herald) → mood | loyalty under 50: feasts and tax gifts weaker | 14 to 13 |
| Z51 | council (loyalty) → espionage | under 15 an advisor defects to Kaltmark with knowledge, −25 % until re-staffed | 0.75 to 1 |
| Z52 | form of government → council (loyalty) | under tyranny no advisor sabotages: under 30 it stays at −10 % | 0.75 to 0.9 |
| Z53 | Ordal mining → unrest | hard mining raises the unrest of the miners and the price of each unit | unrest and price rise |
| Z54 | Ordal uprising → jump gates | during the uprising no Richtquarz flows; the bridge between galaxies loses alignment | 100 to 75 |
| Z55 | Ordal uprising → mood | a victory hits every own world under mood 50 („Aufstandswelle von Ordal“) | memory added |
| Z56 | Ordal uprising → houses | a victory brings forth a sixth house | 5 to 6 houses |
| Z57 | guild mission → Ordal uprising | calling the guild ends the uprising and costs 100,000 Adamant | phase 2 to 0 |
| Z58 | dark matter → anomalies | the stream collapses when it is mined out | collapsed |
| Z59 | Ordal price → jump gates | without a contract no Richtquarz flows and the bridge loses alignment; an accepted price brings Adamant and holds it | 55 to 80 |
| Z60 | Ordal trade → relations | selling Richtquarz to Kaltmark to hoard costs standing with the guild | 61 to 57 |
| Z61 | Ordal stock → trade | hoarded Richtquarz loses 5 % a week while it is in no gate | 100 to 95 |
| Z62 | force (Ordal) → houses | retaking Ordal from the bund costs standing with every house and starts at unrest 60 | each house −4 |
| Z63 | form of rule → Ordal uprising | tyranny has no council of elders; popular rule pays double for a garrison | locked, 120,000 |
| Z64 | dark matter → flight order | a collapsed stream leaves the routes between galaxies | strom removed |
| Z65 | freight → gates | each side of a bridge wears by the freight sent from it | 35,000 t: 100 to 45; idle: 100 to 95 |
| Z66 | wear → fleets | below 60 the bridge is slower, below 30 a jump risks 10 % | factor 0.25 to 0.5, risk 0.1 |
| Z67 | wear → gates | a side at 0 collapses the whole bridge; it leaves the flight order | bruecke removed |
| Z68 | Richtquarz → gates | the guild uses Richtquarz by wear: more freight, more quartz | 1 to 6 a week |
| Z69 | resources → gates | others help with Adamant, +10 at most a week; price doubles every two weeks without quartz | 50,000, then 200,000 |
| Z70 | guild lock → relations | hacking the lock costs 10 standing and the passage is slower | guild −10 |
| Z71 | map → gates | the corridor exit limit is a fifth of the mean galaxy distance; the small galaxy lies within it | 170 of 237 |
| L01 | supply → mood | hunger lowers the mood of the world, a bit more every week; a fed world forgets it quickly | Golgatha 38 to 30 to 29 |
| L02 | mood → output | under mood 40 the output falls by 2 % per point, at most 40 % (the band threatened 40 % less) | 6.45 to 4.03 at mood 10, back to 7.49 at 90 |
| L03 | pirates → goods | clearing a nest lowers the situation on the goods lanes by one step; with both nests cleared „Piraten plündern deine Konvois“ is gone | concern true to false, situation 0 |
| L04 | relations → war | under standing 10 Kaltmark makes a demand (pay, send an envoy, refuse); refusing brings the plunderers back to the Aschenweg | demand false to true, route ok to plundered |
| L05 | relations → missions | a mission choice is open from standing 60 with the guild and locked below; two choices change the standing | open at 61, locked at 40 |
| L06 | supply → missions | when a world lacks food, the pilot offers to fly food; the Glutgeborenen choice „food instead of troops“ locks | pilot false to true, Glut true to false |
| L07 | mood → missions | missions read or change the mood of a world | 6 of 44 choices |
| L08 | influence → mood | a contested system with own share raises a concern in the band and costs mercantile worlds 2 mood per week; an escort ends it | concern true, Kestrel 64 to 60 |
| L09 | influence → reports | own influence in a system lets reports age more slowly (factor 1 + influence) | a report of 60 h counts 54 h, after a beacon 41 h |
| L10 | energy → output | throttled energy lowers the output in the same ratio; the rates of the study hold for today's energy | 6.45 to 0.00 with all cathedrals off |
| L11 | council loyalty → output | the treasurer under 50 loyalty lowers the output of every world by 10 % | closed 2026-12-10: 1.68 to 1.51 |

## 3. Conclusions

Answers to the owner's questions, from the study of 2026-12-09, before
the gaps were closed (section 4 says what changed):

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

## 4. Closing the gaps (2026-12-10)

**[E]** (owner, 2026-12-09) Close the missing couplings L01 to L06 and
L08 to L10: first hunger on mood and mood on output, then consequences
for standing and contested systems, then choices in missions and talks
by standing or shortage; each closed gap moves from „luecke“ to „soll“
in `zusammenspiel.js` (#39).

What the study does now **[V]** (all values are examples, in one part
`studie-v3/quellen/jsZ55.txt`):

* **Hunger (L01).** A world with less than 90 % of its housing fed gets
  a memory „Hunger“ that deepens by 3 per week (6 under 50 %), down to
  −20. A fed world halves it every week. The concern „Auf … fehlt
  Nahrung“ names the consequence for mood and output.
* **Mood and energy on output (L02, L10).** Under mood 40 the output
  falls by 2 % per point, at most 40 %. The output follows the energy:
  the rates of the study hold for the energy each world has today,
  throttled cathedrals or extractors lower them in the same ratio. The
  world window names both reductions beside the administration line.
* **Pirates and goods lanes (L03).** Clearing a nest lowers the
  situation on the goods lanes by one step; the nest card says so. The
  two pirate systems still keep separate numbers (the ledger of
  conclusion 1 would merge them).
* **Kaltmark's demand (L04).** Under standing 10 Kaltmark demands
  80,000 Adamant. The detail window offers three answers, each with its
  consequences: pay (standing +20, guild −2), send an envoy (20,000
  Psikristall, standing +12), refuse (the nest on the Aschenweg returns,
  the route and the goods lanes are plundered again, influence at 1:22
  falls; the demand returns after 4 weeks). The nest card warns when a
  clearing would push the standing under 10.
* **Contested systems (L08).** A contested system in which the player
  holds at least 10 % raises a concern in the band; mercantile worlds
  lose 2 mood per week (at most three such memories). Influence
  previews name the dispute and the fresher reports.
* **Reports (L09).** A report ages by the factor 1 + own influence in
  its system: at 50 % a third more slowly. The lexicon entry „Wissen
  altert“ says so.
* **Missions (L05, L06).** „Der Lotse ohne Gilde“ offers „Die
  Raumfahrergilde vorher fragen“ from standing 60 with the guild and
  „Ihn Nahrung fliegen lassen“ while a world lacks food; handing him
  over raises, arresting the envoy lowers the standing with the guild.
  „Was unter Golgatha wohnt“ offers „Nahrung statt Truppen schicken“
  only while no world lacks food. Each choice names its consequence.
* **[U]** Talks with houses and the court still offer fixed choices;
  only missions read standing and shortage so far.
* **[U]** The thresholds (90 % food, mood 40, standing 10, 60 with the
  guild) and the factors are examples; balancing them belongs to the
  game code.

## 5. Open

* **[U]** With which values the closed gaps work in the game.
* **[U]** A standing with the other players (Kaltmark, Nyx-Bund) is new
  in the study and an example value; whether the game keeps such a
  number for players or only for houses led by the game.
* **[U]** The matrix covers the systems the study simulates. Battles,
  research, the guild and the end of the round are not in it yet.
* **[U]** For the game itself the same statements become integration
  tests of the game code in the CI gate once the systems exist there.
