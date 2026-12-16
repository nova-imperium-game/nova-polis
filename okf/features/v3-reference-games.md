---
type: Research
title: Reference games for V3 - what each one teaches
description: Research note on the games that mix into the owner's description of v3 (Homeworld, Stellaris, Heroes of Might and Magic, Crusader Kings 3, Hansa-style trade simulations, Dwarf Fortress, Civilization) and a few close neighbours, with what to take, what to avoid and where the concept uses it.
tags: [v3, research, design]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T16:41:09Z" }
---

# Reference games for V3

**[V]** Research of 2026-12-06 for the overall concept
([V3 overall concept](/features/v3-concept.md)). Facts about the games come
from developer diaries, interviews and reviews (sources at the end); the
„take“ and „avoid“ columns are the assistant's judgment. The „Hansa DLC“
of the owner is the Crusader Kings III expansion „Silk & Silver“ (trade
leagues, markets, monopolies; researched in section 20 of
[Ideas of the interface study V3](/features/v3-study-ideas.md)); the
Hanseatic simulations (Patrician, Port Royale, Anno) are added as the
classic reference for routes and prices.

## 1. The games

| Game | What it does well | Take | Avoid | Used in |
|---|---|---|---|---|
| **Homeworld** (and 3) | A persistent fleet that carries over, ships as 3D formations with stances, a mother ship as a base, a cinematic camera | persistent fleets, formation and stance instead of per-ship orders, the mother ship | micro-management of single ships; the fleet screen as a separate mode | [Fleets and commanders](/features/v3-fleets-commanders.md) |
| **Sins of a Solar Empire 2** | one view from planet to system to galaxy, capital ships with levels and abilities | strategic zoom, capital ships with a few abilities | many parallel timers on one screen | semantic zoom, capital ships |
| **Stellaris** | the galaxy map is the main screen; right click shows only what the selected ship can do there; sectors and governors; layered tooltips (hover, hold, hover inside); starts at one system and widens | the card on the map, sectors with a focus, tooltips in layers | the late game with hundreds of planets by hand; 4.0 had to simplify trade and pops („pop groups“) because of cost in play and in time | map, sectors, tooltips; automation margin |
| **Heroes of Might and Magic** | a clear weekly rhythm; a hero with an army; one build action per town per day; few resources; creature growth per week; a skill choice from a few random offers | **one build per day** as a limit on decisions, a hero as the carrier of command and growth, random choice of 3 to 4 at a level-up | the rigid separation of map, town and battle screens | decision budget, commanders |
| **Crusader Kings 3** | opinion as a visible sum of modifiers (no hidden score), traits drive behaviour, schemes with a shown chance, a council with tasks, nested tooltips, alerts and an Issues tab, a guided tutorial | the opinion breakdown, schemes with chance, Issues list, nested tooltips, the council | the width of the character UI for a browser game; very many modifiers per tooltip | court, Lage, Lexicanum |
| **CK3 „Silk & Silver“, Hanseatic trade sims** (Patrician, Port Royale, Anno) | markets with fixed places, tolls, monopolies, trade leagues (Silk & Silver); price follows stock and consumption, convoys on routes with automatic round trips, standing in a city, monopolies and leagues | markets, tolls, monopolies and leagues as already researched; routes with automatic convoys, price memory | needing many clicks per route; arbitrage loops without a cost | [Trade](/features/v3-economy-hansa.md) |
| **Dwarf Fortress** | persons with personality and memory whose thoughts decide behaviour; things that interact because they share a vocabulary; „losing is fun“; a history log (Legends) | memories as facts, rules over facts, a log of causes | opacity: the cause is in a menu nobody opens; the Steam version added mouse UI because the depth was unreachable | [The ledger](/features/v3-systemic-interplay.md) |
| **RimWorld** | a storyteller that paces events by the colony's wealth and mood; several storytellers and difficulty levels; hidden mood shows at crises; detail on demand | an event director with wealth-scaled threat; selectable pacing per round | mostly negative events as the only drama | event director |
| **Civilization** | advisors (in VI as warnings and tips, in VII with ages that change the rules) and governors; the Civilopedia links every term | advice with a reason, ages as large stages, hyperlinked encyclopedia | advice that is always right (no tension) | [Advisors](/features/v3-advisors-court.md), Lexicanum |
| **Old World** | characters at court with traits and families; a currency called Orders that caps actions per turn; events with choices | a visible budget of decisions, family and heirs | - | decision budget, heirs |
| **Anno 1800** | population tiers: a new tier brings new needs and new buildings, not new menus; production chains shown as graphs | a tier ladder that adds one need at a time | - | [Progressive disclosure](/features/v3-progressive-disclosure.md) |
| **Terra Invicta** | a council of agents with tasks and factions in a space strategy game with politics | agents as the way to spend influence | the very large rule set at the start | Rat |
| **Victoria 3** | an economy of goods, pops and trade routes as a system; journal entries as guided goals | journal entries as visible goals | a steep first hour | Kommando |

## 2. What the games have in common

* **Complexity is layered, not removed.** The Stellaris interface hides
  nothing the player needs but puts the action on the map; CK3 added
  alerts, an Issues list, a guided tutorial, hints in the moment and
  nested tooltips to make a deep game learnable.
* **A limit on decisions keeps depth readable.** HoMM (one build a day),
  Old World (Orders), CK3 (a council that does tasks).
* **Systems that act on each other need one shared vocabulary.** DF's
  thoughts and CK3's opinion modifiers are the same idea: a record of
  what happened, read by rules.
* **A game that explains its causes is forgiven its depth.** DF is
  loved for it and blamed where it hides it; CK3 shows every modifier.
* **Late-game tedium is the main enemy.** Stellaris 4.0, Civ VII's ages
  and Sins' zoom all answer it; v3's answer is the delegation ladder and
  management by exception.

## 3. Sources

* PC Gamer, [The Crusader Kings 3 team is working hard to make the game
  easier to learn](https://pcgamer.com/the-crusader-kings-3-team-is-working-hard-to-make-the-game-easier-to-learn)
  (guided tutorial, hints, alert flags, Issues tab, nested tooltips).
* A Collection of Unmitigated Pedantry, [Teaching Paradox: Crusader Kings
  III, Part III](https://acoup.blog/2022/10/07/collections-teaching-paradox-crusader-kings-iii-part-iii-constructivisting-a-kingdom/)
  (opinion as a sum of modifiers, no hidden legitimacy score).
* PC Gamer, [Why I love Stellaris' slick interface](https://www.pcgamer.com/why-i-love-stellaris-slick-interface)
  (map as main screen, context actions, layered tooltips, one system to many).
* PCGamesN, [Stellaris 4.0](https://www.pcgamesn.com/stellaris/update-4-0)
  (trade simplified for cost, pop groups).
* Game Developer, [RimWorld, Dwarf Fortress and procedurally generated
  storytelling](https://gamedeveloper.com/design/rimworld-dwarf-fortress-and-procedurally-generated-story-telling)
  (event chains, hidden state, pacing by storytellers, traceable causes).
* T. Adams, „Characterization and Emergent Narrative in Dwarf Fortress“
  (personality, memory and thoughts as drivers).
* Anno Union, [DevBlog: residential tiers](https://www.anno-union.com/en/devblog-residential-tiers/).
* **[U]** The statements on Homeworld, Sins, HoMM, Old World, Terra Invicta,
  Victoria 3 and the Hanseatic simulations rest on the assistant's
  knowledge of the games and were not re-checked in sources this session.

## Abuse potential

None: a research page without a rule. The rules drawn from it are checked
on their own pages.
