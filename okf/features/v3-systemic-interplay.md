---
type: Specification
title: The ledger - how the systems of v3 act on each other
description: Proposal for the shared record of facts that missions, court, politics, economy, fleets and energy write and that rules read (the Dwarf Fortress and Crusader Kings idea), the event director, the "Warum?" chain, the matrix of couplings between systems and the rules that keep it from becoming chaos.
tags: [v3, design, systems, politics]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T16:41:09Z" }
---

# The ledger: systems that act on each other

**[E]** Owner, 2026-12-05 and 2026-12-06: politics works in systems as in
Dwarf Fortress and is not scripted; missions and events must influence the
court and politics and the other way round
([Politics, peoples and vassals](/features/v3-politics.md), sections 4
and 6); the interplay of missions, actions, court and politics is to be
analysed. This page names the shared structure.

## 1. The fact

**[V]** The study already has memories (for persons and worlds) and means
(for missions and laws). They are one thing seen from two sides. The
concept calls it a **fact** and keeps one record of them, the ledger:

> fact = { subject, actor, kind, means, weight, place, time, cause }

* **subject**: who it happened to - a person, a world, a people, a sector,
  a guild, a player's realm;
* **actor**: who did it (or none: an event of the director);
* **kind**: a short list that is open to extension by data: *mission*,
  *law*, *verdict*, *trade*, *battle*, *build*, *pollution*, *gift*,
  *betrayal*, *marriage*, *death*, *discovery*;
* **means**: the vocabulary of the study (force, mercy, own sacrifice,
  money, secrecy, a say for the world, arming the people, levy, faith,
  trade); a fact of any kind may carry one or two;
* **weight**: a signed number before the traits of the reader are applied;
* **cause**: the id of the fact or rule that led to it - this is what
  makes „Warum?“ possible.

**Rules read facts, not scripts.** A rule is a condition over facts and
state plus an effect (which writes new facts). Opinion, mood, loyalty and
a people's will are all computed sums over the facts the reader has
(CK3's opinion modifiers), weighted by the reader's traits (DF's thoughts).
Memory fades by kind; some facts become precedents when repeated.

## 2. Why one ledger

* **Interplay without wiring.** A new system only has to write facts of
  known kinds and read facts it cares about. It does not have to know any
  other system. A tax law, a pit mine and a siege then touch the same
  people without code that names the pair.
* **Explainability.** Every computed number can list its facts with
  weights and causes, and each fact its own cause: the tooltip of the
  tooltip. DF is loved for the interplay and blamed where the cause is
  not shown; CK3 shows every modifier. V3 does as CK3.
* **Lexicanum.** Kinds, means, traits and rules are data, so their
  articles are generated ([Lexicanum for V3](/features/v3-lexicanum-concept.md)).
* **Testing.** Because rules are deterministic over a record, a headless
  run can play a year in seconds and assert properties (no loop, no
  runaway), see [V3 gaps](/features/v3-gaps.md), G12.

## 3. The couplings

**[V]** Matrix of what flows from a system (row) into another (column) as
facts. A dash is no coupling decided. Cells marked **gap** are couplings
the concept needs and the ideas so far have not designed.

| from \ into | Economy and trade | Court and persons | Peoples and worlds (mood) | Fleets and battle | Missions | Knowledge and Herold |
|---|---|---|---|---|---|---|
| **Economy and trade** | prices, routes | wealth buys loyalty; a monopoly makes enemies | taxes and goods feed mood; shortages unrest | upkeep, supply of a fleet (**gap**: supply) | goods for missions | trade news spreads |
| **Court and persons** | the Kämmerer's policy | marriage, claims, plots | a governor's traits colour his world | a commander's traits and loyalty | traits unlock or lock choices | an advisor's leak |
| **Peoples and worlds** | production by mood | demands, revolts, claims | envy between worlds | levies, desertion, war weariness | events by mood and traits | the Herold reports unrest |
| **Fleets and battle** | trade routes raided, tolls enforced | victory makes fame; defeat kills | occupation, bombardment, tyranny | veterans, losses | battles as mission steps | reports, the cut of the Herold |
| **Missions** | rewards, costs | persons as the means of a step | precedents (what is done twice) | fleets committed | chains of steps | finds |
| **Knowledge and Herold** | maps and recipes traded | what a person knows | news changes opinion | intelligence | leads to missions | the aging of knowledge |
| **Energy and pollution** | output vs. price of growth | - **gap** | pollution is a fact against the ruler | - **gap** | the pit as a mission source | the Eye's finds |

**[V]** Gaps in this matrix go to [V3 gaps](/features/v3-gaps.md) as G15
(supply), G16 (pollution and the court) and G17 (energy and fleets).

## 4. The event director

**[V]** A server-side **director** picks events by the state of each realm
(RimWorld's storyteller, adapted):

* it reads size, wealth, mood and recent facts of each player and the
  round's difficulty, and chooses an event of a kind that rules allow;
* the **threat scales with the weakness of the realm and the strength of
  the group**, not with the clock: a small group of friends gets a fight it
  can win together ([The long game](/features/v3-long-game.md), section 7);
* it keeps a **pace**: at most one major event per realm per day and a
  rest after a bad one; the pace is a round setting (names as in
  RimWorld: calm, steady, harsh - the labels are placeholders);
* it is seeded per round and reproducible, so an event is a function of
  the seed and the ledger, not of luck at the moment
  ([Determinism of the rules](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/architecture/determinism.md));
* a director event is a fact like any other, with the director as actor
  and a visible cause (the cause is always a named rule or act).

## 5. „Warum?“

**[V]** Every number and every event can show its chain: the value, the
facts it sums (with weights after traits), each fact's cause back to the
act of a player, the law, or the director. The Chronik of a thing is the
list of its facts. The player never needs to open it; it is there when
something surprised him, which is how DF stays fun when „losing“.

## 6. Rules that keep it from becoming chaos

1. **No rule without a lever.** A rule that hurts the player must be
   something he can influence by an action he sees, before it fires.
2. **No lever without a preview.** The action card shows the effect of a
   law or a means on the worlds it touches (as the study's „Gesetze“).
3. **Damping.** Every sum has a cap and every fact fades; a rule that
   writes facts it reads carries a cooldown, so there is no spiral without
   an event that is shown as one.
4. **Visible spirals.** A feedback loop that the design wants (envy, war
   weariness) is named in the Lexicanum; one that was not meant is a
   defect that the simulation test must find.
5. **Offline.** A fact never removes an asset while the player is away; it
   may lower mood and offer a demand ([Politics](/features/v3-politics.md), section 5).

## 7. Open

* **[U]** The list of kinds and the fading per kind; the budget of facts
  per subject (a limit like 200 per world, oldest and weakest first).
* **[U]** Whether the ledger of a round is kept in the round archive
  (**[V]** yes, as the chronicle of the round).

## Abuse potential

* **Facts as a weapon on others** (framing: writing a false fact about
  someone): a fact is written only by an act in the game; intrigue facts are
  marked as secret until found out, and a framing scheme has a chance and a
  reputation cost on failure. Test: a player cannot write a fact whose
  actor is another player.
* **Spirals for sabotage:** pushing another realm into unrest through
  chained facts (feeding envy with gifts to rivals of his worlds). Rule:
  facts from other players are weighted by distance and by whether the
  reader knows the actor (a gift to the worlds of another realm counts as
  nothing there without a diplomatic channel), and the damping of section 6.
  Test: a deterministic run of 100 gifts to the worlds of a rival does not
  take any of them below the unrest threshold.
* **Director exploitation:** dropping wealth to lower the threat. Rule: the
  director reads a smoothed average over several days, not the current
  value, and the threat has a floor by the round's epoch.
* **Offline:** see rule 5 above.
