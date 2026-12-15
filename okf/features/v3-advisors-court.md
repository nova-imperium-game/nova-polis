---
type: Specification
title: Advisors and court - the delegation ladder made into persons
description: Proposal for the Rat (council of advisors) of v3 - advise, act, remember - the delegation ladder from advisor to policy to hand, seats and how they open, characters at court, schemes with a shown chance, and how it keeps the interface simple.
tags: [v3, design, politics, advisors]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T16:41:09Z" }
---

# Advisors and court

**[E]** Owner, 2026-12-05: advisors are unlocked by research as in
Civilization, can be hired and fired, carry information when they leave,
and everything has consequences as in Crusader Kings
([Ideas of the interface study V3](/features/v3-study-ideas.md), section
15; [Politics, peoples and vassals](/features/v3-politics.md)). This page
adds how they serve the simplicity of the interface.

## 1. The idea: an advisor is a default setting with a face

**[V]** Every domain of the game that has more than a few controls gets a
**seat** at the Rat. The person in the seat is at once

1. the **adviser**: he proposes next steps for his domain, each with a
   reason, an expected effect and a confidence; the proposals are what
   the Kommando shows as „the next good step“ in that domain;
2. the **actor**: he carries out a **policy** the player has set (the
   doctrine of the domain) within a budget, also while the player is away;
3. the **witness**: he remembers what he saw and may leave with it.

So the player does not meet complexity as a screen of options but as a
person who does it and can be asked. Taking more control means taking
work from him, which is exactly the depth switch of
[Progressive disclosure](/features/v3-progressive-disclosure.md).

## 2. The delegation ladder

| Rung | Who decides | What the player sees | Typical stage |
|---|---|---|---|
| **Rat** | the advisor, by his traits and the standing policy | one tile, a weekly line, alerts on deviation | Glance |
| **Politik** | the player sets the policy (focus, limits, priorities); the advisor executes | the policy form, the effect preview | Manage |
| **Hand** | the player, every step | the full controls | Master |

* **[V]** Moving between rungs loses nothing. Going up resets nothing; going
  down leaves the last hand settings as the policy.
* **[V]** Rule of margins: the Rat rung yields a bit less than the Hand
  rung (example: 10 to 20 % of the surplus in the domain), the Politik
  rung about 5 %, so that doing it by hand pays for those who like it and
  is never needed; and the Rat rung never fails by itself (a safe default,
  section 6 of Progressive disclosure).
* **[V]** An advisor errs by his traits: a „gierig“ one over-spends, a
  „tückisch“ one proposes what helps him; the shown confidence is honest
  only as far as his loyalty. So the player has a reason to look, which
  makes the ladder a game and not a convenience.

## 3. Seats

**[V]** Proposal of five seats that map to the careers and the threads;
more may follow with epochs. Each seat opens by a trigger as in section 3 of
Progressive disclosure (the first by research, the others by size,
event or practice):

| Seat | Domain | Advises on | Acts on | Leaks, if he goes |
|---|---|---|---|---|
| **Kämmerer** | economy, trade, energy | build orders, routes, tolls, taxes | policy of production and convoys | stock levels, routes, prices paid |
| **Marschall** | fleets, defence | stance, formation, targets, repairs | doctrine of fleets, patrols | fleet strengths and positions as of his last day |
| **Späher** | intelligence, intrigue | what is known and not, risks, intrigues with chance | scouting, counter-spy | the sources, the priorities of the player |
| **Astronom** | research, horizon, finds | next research, places, recipes | research queue by focus | the research line, found places |
| **Herold-Sprecher** | diplomacy, guild, peoples | offers, tribute, marriages | standing orders to peoples | the diplomacy and the secrets of treaties |

**[V]** The number of seats is a limit, not a goal: at most five seats plus
the heir and the steward. Several advisors per seat is not offered.

## 4. Characters and the rest of the court

**[V]** Heirs, governors, commanders and the leaders of peoples are persons
with the same record as advisors (traits, memories, opinion,
goals) - as already built in the study. What this concept adds:

* **A person is a rung.** A governor is the Rat rung of a sector; a
  commander ([Fleets and commanders](/features/v3-fleets-commanders.md)) is
  the Rat rung of a fleet. The same ladder, one level down.
* **Schemes show their chance.** An intrigue, a seduction, a bribe and a
  plot show a success chance with the breakdown (CK3): who helps, who is in
  the way, what the memories add. The result is rolled by the seeded
  generator of the round ([Determinism of the rules](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/architecture/determinism.md)).
* **Decisions have a budget.** Hiring, dismissing, imprisoning, marrying
  and passing laws draw from the decision budget of
  [V3 gaps](/features/v3-gaps.md), L1.
* **Every verdict leaves a fact** in the ledger
  ([The ledger](/features/v3-systemic-interplay.md)): a dismissed advisor
  with low loyalty is a witness; an executed one is a memory in his kin.

## 5. Advice and the Kommando

**[V]** The Kommando shows one next good step and at most two hints
([The first hours](/features/v3-first-hours.md)). With the Rat open, the
step is the top proposal of the seats, ranked by urgency (from the Lage
list) and by the player's career. Each proposal has the buttons „Tun“,
„Später“, „Nie wieder“ and „Warum?“; „Warum?“ opens the reason as a
nested tooltip to the Lexicanum article. An ignored proposal by the same
advisor three times lowers his loyalty by a small value, a followed
proposal that works raises it: this is the „give them something when they
propose something“ of the owner.

## 6. Open

* **[U]** The values of the margins and of loyalty; which traits exist.
* **[U]** Whether a player may have a real player in a seat (the owner:
  later, not now).
* **[U]** Whether the Rat of a modern round is offered in a classic round
  as a plain list (see [Classic and modern](/features/v3-mode-switch.md)).

## Abuse potential

* **Advice as unfair information.** An advisor shows only what the player
  could already see, summarised and ranked, plus what the seat's own trade
  reveals (Späher: reports of agents). He never shows what neither Auspex
  nor the Herold nor the guild shows. Test: a deterministic run where every
  proposal's data is a subset of the player's visible state.
* **Leaks as laundering.** An advisor who moves between two accounts of one
  person carries the secrets back and forth. Rule: an advisor who has left
  one player cannot enter the service of an account that shares a device or
  connection with the first (account-watch), and a leak expires after four
  weeks ([Account sharing](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/account-watch.md)).
* **Farming of characters.** Re-rolling traits by dismissing or executing
  advisors and heirs: every dismissal and execution costs decision budget and
  raises a tyranny or reputation fact; the pool of candidates is
  seeded per player and does not refill by the act. Test: a sequence of
  hire, fire, hire never returns a better candidate than the seeded list.
* **Offline policy used as 24-hour play.** The Rat spends only from the
  budget of the policy (see the concept page, abuse potential).
* **Combination with vassals:** a liege that sets the policy of a vassal's
  advisors is not offered (a vassal keeps his own Rat).
