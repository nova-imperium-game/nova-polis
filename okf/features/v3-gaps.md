---
type: Specification
title: V3 gaps - missing concepts, useful additions and holes in the logic
description: The list the owner asked for on 2026-12-06 - concepts the ideas of v3 do not yet have (G), holes in the logic where two decided ideas contradict or leave a loophole (L), and useful additions (A), each with the assistant's recommendation as the starting point.
tags: [v3, design, gaps, requirements]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T16:41:09Z" }
---

# V3 gaps

**[E]** Owner, 2026-12-06: name the missing concepts, useful additions and
the gaps in the logic clearly, so that they can be worked out; take the
assistant's recommendation as the starting point; ask little. Each entry
has a **recommendation [V]**, which counts as the working decision until
the owner changes it. The requirements thread keeps its own catalog
(design repository, `anforderungen/v3-anforderungen.md`) with its own
numbering; the entries here are to be mapped onto it there.

## 1. Missing concepts (G)

| ID | Missing | Why it matters | Recommendation [V] |
|---|---|---|---|
| G1 | **A decision budget.** „One to three political decisions a day“ is decided, but not what counts as a decision, how it refills, whether it is per realm or per domain | without it the clock runs and online time buys more power than the owner wants | a **rolling budget**: three decision points refill one per eight hours and are stored up to three (no midnight, so time zones do not matter, L14); essential acts (marriage, succession, law) cost 2 or 3; routine acts (a policy, a route, a stance) cost nothing; the budget is per player, shown in the Kommando |
| G2 | **Defaults for every system.** What happens if the player does nothing | the offline player and the beginner both need a safe path | the Rat rung of the [delegation ladder](/features/v3-advisors-court.md) is the default; every system must define it before it is built (a line in its OKF page) |
| G3 | **An event director** with pacing and scaling | events „by the clock“ hurt small groups and bore large ones | [The ledger](/features/v3-systemic-interplay.md), section 4 |
| G4 | **A record of causes („Warum?“)** | systemic play without it feels like luck | the ledger with a cause on each fact |
| G5 | **The Lage list as a design object**: ranking, cap, kinds, how an alert is cleared | management by exception works only if the list is short and right | at most seven open lines, ranked by urgency × the player's career; the rest collapses to „+n weitere“; an alert is cleared by an act or by an expiry, never by hiding |
| G6 | **What carries over between rounds** | the player moves between classic and modern | [Classic and modern](/features/v3-mode-switch.md), section 4 |
| G7 | **Joining late** | epochs and politics assume a start together | join in the stage of the round's median player minus one, with the maps and recipes already traded cheap („what others have discovered becomes cheaper“ is decided); no court at first, the heir logic starts with a steward |
| G8 | **How the power from outside scales** | „small groups get a fight they can win“ is decided, the rule is not | the threat is a function of the sum of strength and the median wealth of the realms, smoothed over days; the director's floor by epoch |
| G9 | **The chronicle as a product** | the ledger can write the story of the round; the owner wants reports and history | the round archive keeps the ledger's notable facts as the chronicle ([Round archive](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/round-archive.md)) |
| G10 | **Phone and accessibility** | the map and cards must work on a phone and with a keyboard and a screen reader (U5) | the list form of every modern feature ([Classic and modern](/features/v3-mode-switch.md), section 2) is the accessible form; the map is never the only way to an action |
| G11 | **A pipeline for generated content** | missions and events may be generated; „approved by the operator“ is decided, the process is not | a content row has a state (draft, approved, live), a test that plays it through the rules, and a switch; generation never writes rules, only situations and tagged choices |
| G12 | **A headless simulation for balance** | loops, spirals and prices cannot be found by reading; abuse review is judgment work | a deterministic runner that plays a seeded round of bot players at speed and asserts properties (no loop above X, no unrest spiral without a named cause, offline week safe); a regression suite in the CI gate; architecture to be decided later, the property is named here |
| G13 | **One vocabulary** (Kommando, Lage, Hof, Rat, Herold, Chronik, Regelsatz, Oberfläche, …) | the design language is words as well as pictures | a glossary page in the Lexicanum (type „Begriff“) and a lint that the interface uses the glossary's words |
| G14 | **Goods and fee levels of the economy** | trade is where loops live | [Trade](/features/v3-economy-hansa.md), section 5 and G12 |
| G15 | **Supply of fleets** | distance and the Nomad need a cost | [Fleets and commanders](/features/v3-fleets-commanders.md), section 4 |
| G16 | **Pollution and the court** | energy has a price on mood but not on persons (an advisor, a governor, an heir of a polluted world) | pollution is a fact against the ruler on the worlds and persons it touches; a polluted world raises the unrest line and a governor with „grün“ or „freiheitsliebend“ traits reacts; so a pit mine changes the politics of its sector |
| G17 | **Energy and fleets** | the Dyson swarm, the stream and the pit give energy; the study has no use of energy in battle | shields and drives draw a share of the energy of the nearby worlds: a battle in a poor system is weaker; to be tested in the simulation before it is decided |

## 2. Holes in the logic (L)

Each is a place where two decided or proposed ideas meet and need a rule.

| ID | Hole | Recommendation [V] |
|---|---|---|
| L1 | **„Turn-based“ against the running clock** (O38) | The clock stays continuous. Rhythm comes from **three units**: the *day* (the decision budget refills; politics advances), the *round of a battle* (fixed interval) and the *week* (the court and the peoples take their step, as in the study: „Each week …“). Nothing waits for the player. This makes „turn-based“ a feel of the budget and not a mode |
| L2 | **Intrigue against a court the victim has not opened** | an act against a system needs the target's alert at that tick ([Progressive disclosure](/features/v3-progressive-disclosure.md), abuse) |
| L3 | **Offline dynamics against protection**: „the player thinks he should have been there“ vs. an assault on assets | an offline fact lowers mood and opens demands; it **never removes an asset** and never ends the round for him; the Rat acts; the vacation mode stays the full pause |
| L4 | **Heirs die „more than once or twice“, and traits are valuable** | death comes from the event director and from battles, never from a player's wish; the traits of an heir are seeded from parent and tutor; killing an own heir is a tyranny fact. Deliberate suicide for re-rolling yields nothing |
| L5 | **Vassals between players** can be farmed with a second account | one liege per vassal, a cooldown on a change, a cap on tribute, and a linked-account check ([Account sharing](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/account-watch.md)) |
| L6 | **Leaking advisors as information laundering** | expiry after four weeks; a leaving advisor cannot join a linked account ([Advisors](/features/v3-advisors-court.md)) |
| L7 | **Careers exist only in modern rules; classic rounds have none** | stated: careers, the court and the ledger belong to the rule set „Modern“; a classic round with the modern interface shows no careers |
| L8 | **Newbie protection and staged flight/contact** | stages never lift a protection by themselves; the protection ends by its own rules; a new player is not reachable by intrigue before the court is open |
| L9 | **Automation strictly better than hand (or the opposite)** | the margins of the ladder (10 to 20 % at the Rat rung, about 5 % at Politik), checked in the simulation |
| L10 | **Epoch-limited rounds** (the round setting names the last epoch) against careers that grow over the whole arc | the career titles at a short round's end are scaled by the epochs offered; the highscore categories are per round length |
| L11 | **The Lexicanum is staged, but a link can point below the stage** | a stub resolves ([Lexicanum for V3](/features/v3-lexicanum-concept.md), section 3) |
| L12 | **The number of switches multiplies the combinations** | presets that are tested, the free choice marked ([Classic and modern](/features/v3-mode-switch.md), section 3), a dependency graph checked in CI |
| L13 | **Facts that write facts can spiral** | caps, fading, cooldowns, a simulation property ([The ledger](/features/v3-systemic-interplay.md), section 6) |
| L14 | **„A day“ differs by time zone** | a rolling budget, not midnight (G1) |
| L15 | **Forms of rule and means lock choices, but the locked choice may be the only one** | a mission must offer at least one open choice under any form of rule; a lint over the mission data |
| L16 | **A governor automates a sector but also decides politics** | the governor's policy may spend only the sector's budget and may not pass laws, declare war or spend dark matter (as the study says); the list of acts he may not take is data and shown |
| L17 | **The Herold and Auspex spy on offline players** | what the Herold reports about an offline player is limited to public acts; the Auspex stays as decided, with its running cost |

## 3. Useful additions (A)

| ID | Addition | Where it helps |
|---|---|---|
| A1 | **Journal goals** (Victoria 3, Civ): the Kommando shows a short list of goals for the current stage and career, each with progress | onboarding and focus without a tutorial wall |
| A2 | **Storyteller names for the pace** (calm, steady, harsh) as a round setting | the admin tunes a round to a group |
| A3 | **A „review of the week“** after absence: the facts of the week in a short list with „Warum?“ | the offline player returns to a story, not a mystery |
| A4 | **Replay of a battle from its ledger** | the report and the cut of the Herold from one source |
| A5 | **An observer seat for a round** (guild mates, the admin) | learning, teaching, and the chronicle |
| A6 | **A cheat sheet per career**, one page, auto-generated | the personal focus without reading the Lexicanum |
| A7 | **Difficulty of the NPC powers** as a setting next to the director's pace | small and large groups |
| A8 | **A sandbox round** (one player, every system on, no clock) for the owner and for learning | test of the whole concept before a real round |

## 4. What to decide first

**[V]** The order for the owner, by how many others depend on it: L1 and G1
(the rhythm and the budget), G2 and the ladder margins (L9), the ledger's
list of kinds (G4), the Lage list (G5), the presets (L12), then the rest.
The assistant proceeds on the recommendations in the meantime.

## Abuse potential

None of its own: this page is a list of gaps. Each row that touches a
rule names its test in the page of the feature that will carry it.
