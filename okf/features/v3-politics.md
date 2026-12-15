---
type: Specification
title: Politics, peoples and vassals - ideas of the owner
description: The owner's ideas of 2026-12-05 on politics inside an empire and between players - succession, democratisation, tyranny, native species, vassals - and on the kind of game this is meant to become. Collected, not yet designed.
tags: [v3, design, politics]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T16:41:09Z" }
---

# Politics, peoples and vassals

**[E]** The owner's ideas of 2026-12-05 (thread of the interface study
V3). He wants to brainstorm further once the current tasks are done: the
assistant is to build a first version, lead him to it and ask questions.
Nothing here is designed yet. Open questions: O38 in
[Open points](/open-points.md).

## 1. What the owner asked for

* **[E]** (owner, 2026-12-05) Politics comes into the game: with benefits, drawbacks and
  problems that also affect other players. Succession to the throne,
  democratisation on planets and so on, with effects on what the player
  is able to do.
* **[E]** (owner, 2026-12-05) Intrigue and politics can be influenced through the
  multiplayer. Example: the democratisation of one planet has effects on
  another one; its ruler puts down the riots and so becomes a tyrant;
  the population of the first planet then wants to attack the tyrant,
  because it sees its democracy in danger.
* **[E]** (owner, 2026-12-05) On worlds that a player takes there are in part already
  species. He can leave them alone, force his will on them, or make them
  allies or vassals as in Stellaris; they can break away again.
* **[E]** (owner, 2026-12-05) Between players this does not work as such, but a player can
  receive benefits as a vassal when he submits to another player.
* **[E]** (owner, 2026-12-05) Asteroid belts in some systems, mined by salvage ship or lived
  in, bring missions with political consequences.
* **[E]** (owner, 2026-12-05) The owner's words for the whole: „a turn-based 4X building
  game with ideas from Homeworld, Stellaris, Crusader Kings, Heroes of
  Might and Magic and similar titles“.

## 2. First thoughts

* **[V]** Politics is the fifth thread next to horizon, energy, finds
  and renown of [The long game](/features/v3-long-game.md): the mood of
  the peoples. It answers to what the player does (pollution of the
  macropolis, sieges, tribute, shares of a Dyson sphere) and limits or
  widens his options.
* **[V]** Every world has a form of rule; changing it costs time and
  stability. Neighbouring worlds, also those of other players, feel it.
* **[U]** „Turn-based“ against the running clock of the game today: are
  rounds meant for battles only, for politics (for example one council
  per day), or for the whole game? To ask the owner.
* **[U]** How much of this a player may ignore without losing, and how
  it is kept from becoming a second game beside the first.

## 3. First version in the study

A first version to touch, built in the interface study on 2026-12-05
(window „Hof und Politik“). Everything here is a proposal **[V]** for the
talk with the owner; no value is decided.

* **[V]** Four forms of rule per world, each with a gain and a price:
  „Statthalter“ (faster building, tribute stirs unrest), „Ständerat“
  (trade, loyal advisors, slower orders), „Volksherrschaft“ (research and
  mood, war needs consent), „Tyrannei“ (no unrest, armament, less
  research, free worlds turn against the ruler).
* **[V]** Decisions travel: where one world votes, the mood of the worlds
  without a vote sinks. The chain of the owner is playable: Nox votes,
  Golgatha riots, the player allows the reform, offers a council or puts
  it down; putting it down makes him a tyrant, Nox calls for the
  liberation of Golgatha and a friend with free worlds offers help.
* **[V]** Succession: a daughter (war), a nephew (trade) or a choice by
  the council. Without a settled succession the death of the ruler brings
  a dispute in which other players can back a claimant.
* **[V]** Native peoples per world with four ways: leave alone, force,
  ally, vassal. Vassals pay and send troops and break away when the mood
  is low or another player offers protection.
* **[V]** Advisors (see section 15 of
  [Ideas of the interface study V3](/features/v3-study-ideas.md)) with
  loyalty, a proposal to accept or decline, a list of what they know
  about the player, and three ways to part: dismiss (talks if loyalty is
  low), imprison, execute (both keep the secret and scare honest
  candidates away).
* **[V]** The fief between players: protection, trade and a share of a
  monument against tribute, following into war and a say in the
  succession.

## 4. Politics is a system, not a script

The owner's direction of 2026-12-05.

* **[E]** (owner, 2026-12-05) Politics works in systems as in Dwarf Fortress and is not
  programmed in advance; it follows logically. An advisor whom the player
  has betrayed will betray the player too. An advisor with the trait
  „tückisch“ earns the player's trust first and betrays him later. So as
  in Dwarf Fortress or Crusader Kings III.
* **[E]** (owner, 2026-12-05) The model for politics is Crusader Kings; the model for missions
  is Stellaris: a mission lives on over several steps and has
  consequences.
* **[V]** Proposal: every character (advisor, heir, governor, leader of a
  people) has traits, a memory of what was done to him and by whom, an
  opinion of every other character that is computed from both, and goals
  of his own. Events are not written as chains: a rule fires when its
  conditions hold (for example: low opinion, the trait „rachsüchtig“ and
  an opportunity). The player sees opinions only as far as his knowledge
  reaches; a devious character shows a false one.
* **[V]** Built in the study: persons with visible and hidden traits and
  a list of memories with a value and an age; the stance is the sum of the
  memories as the traits weigh them. Each week every person checks the
  same rules in order and does at most one thing: a devious person shows a
  better stance than the real one, collects trust and strikes when the
  realm is weak (succession open or a world in unrest); a person with a
  broken promise or with blood to avenge plots and then betrays, a
  vengeful one strikes at the heir; an honest person warns of others and
  leaves a ruler who executes; a greedy one takes money from outside; kin
  remember what was done to their own. The spymaster can examine a person,
  but her report is only as true as her own stance.
* **[V]** Built in the study, same day: worlds, peoples and heirs follow
  the same system. A world has traits (for example „freiheitsliebend“,
  „neidisch“, „kaufmännisch“, „trotzig“) and memories; its mood is a base
  value plus the memories as the traits weigh them. Worlds watch one
  another: a week after one world may vote or is put down, every other
  world stores a memory whose weight depends on its traits. A demand
  (unrest, a call to free a tyrannised world, a free world that wants to
  leave) arises when the state fulfils the rule, not from a written chain.
  A people keeps memories of its own treatment and of how other peoples
  were treated; a coerced people breaks away when the realm is weak, a
  content one offers an alliance. The heirs are persons like the advisors:
  the one passed over remembers it according to his traits, plots, is
  reported by an honest advisor, and raises a claim on the world with the
  worst mood when the realm is weak.
* **[U]** Which traits exist, how the memory fades, how much of it other
  players can see or use.

## 5. The owner's answers of 2026-12-05

Seven questions were put to the owner; these are his answers.

* **[E]** (owner, 2026-12-05) The form of rule is set per world. In addition there is general
  politics for the whole realm, for example taxes. As in Stellaris, worlds
  can develop a dynamic of their own, and so the story develops. The
  player can take measures there as in Crusader Kings, suppress and so on.
* **[E]** (owner, 2026-12-05) When the player changes things in the whole realm or passes
  laws, this stirs discontent on different worlds, depending on their
  traits. How to contain it is the art: for example tax gifts for some
  worlds, at which others then look with envy; but a war unites the realm
  against a common enemy.
* **[E]** (owner, 2026-12-05) The commander really dies, and the player goes on with the heir
  and his traits. He can die more often than once or twice a round. The
  player must care for the heir in order to influence his traits;
  otherwise he gets a steward („Truchsess“).
* **[E]** (owner, 2026-12-05) An advisor who defects takes real knowledge with him: only
  what he knew in his office, and with a date of expiry.
* **[E]** (owner, 2026-12-05) Advisors, heirs and governors are game characters only. Players
  in such roles are thinkable later, not now.
* **[E]** (owner, 2026-12-05) Marriages and dynasties: as much as needed, not „lean“ for its
  own sake, and so that the logic can be followed realistically.
* **[E]** (owner, 2026-12-05) The player may start intrigues against other players (bribe
  their advisor, support an heir). This is a core of the game.
* **[E]** (owner, 2026-12-05) Time: one to three political decisions a day. Essential ones
  such as marriage and children come more rarely, perhaps every two or
  three days. Who plays many hours a day decides more often, because he can
  react. Later politics takes over a large part of the play, next to
  waging war: single worlds are no longer managed one by one but driven by
  politics and directives, so the player steers systems and later whole
  galaxies.
* **[E]** (owner, 2026-12-05) When the player is not online, things can develop a dynamic
  without him: not so that he suddenly stands with nothing, but so that he
  thinks he should have been there and could have taken countermeasures.
  Other players can react to it too, because the Herold reports.
* **[V]** Built in the study after these answers: a tab „Gesetze“ with four
  laws for the whole realm (taxes, conscription, trade, the right of the
  peoples). Each law shows in advance how every world takes it, computed
  from the traits of the world; while a war runs, discontent counts half.
  Measures per world: a tax gift (other worlds envy it), a feast, a
  stronger garrison (no uprising for three weeks, the grudge grows). A
  demand that gets no answer for two weeks is settled by the world itself.
  A button lets three weeks pass without the player and lists what
  happened. The commander can die: the heir takes over with his traits,
  the court remembers only half; without an heir a steward rules who may
  pass no laws. A tutor from the court hands one of his traits to an heir
  in three weeks, a hidden one too if he is ill-disposed. Marriages with
  the houses of three players give an alliance, a claim of inheritance on
  both sides and a child with one trait of each parent. Three intrigues
  against players with a chance from the spymaster's traits and stance.
  A departing advisor's knowledge is listed with the player who has it and
  expires after four weeks.
* **[U]** How death is triggered and how often; which laws exist; whether
  a claim of inheritance can really move a world between players; how an
  intrigue against a player stays fair when he is offline.


## 6. Missions and politics share one vocabulary

* **[E]** (owner, 2026-12-05) Missions and events on planets must
  influence the court and politics system, and the other way round. Some
  choices at mission level are not available under certain political
  decisions and forms of rule. The systems are nested this way, and the
  design must allow such content to be generated.
* **[V]** The study couples both through one shared vocabulary, the
  "means" (Mittel): force, mercy, own sacrifice, money, secrecy, a say
  for the world, arming the people, levy, faith, trade. Every choice in
  a mission carries one or two means as data.
* **[V]** Politics to missions: a form of rule or a law locks a means.
  Examples of the study: no force under popular rule, no force against a
  people under the law "equal right", nothing secret under a council of
  estates, no levy without conscription, no trade deals under a
  protective tariff, no troops under a steward. A locked choice stays
  visible and names the rule that locks it.
* **[V]** Missions to politics: every world remembers a means according
  to its traits, with the same memory mechanic as laws. Other worlds
  hear of it in a weaker form. What the player does twice becomes an
  expectation in the realm (a precedent), for example worlds under a
  governor expect a say once the player has granted it elsewhere twice.
* **[V]** Generation: an event is a situation template plus a world
  picked from the state (mood, traits, memories, form of rule) plus
  choices that only name their means. Locks, previews and consequences
  follow from the means, so a generator, a table or a language model
  only has to write the situation and tag the choices.
* **[U]** The final list of means; whether means also apply to
  characters at court and to other players; how many precedents make an
  expectation; whether a generated event may change a form of rule.
