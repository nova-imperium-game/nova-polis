---
type: Specification
title: Progressive disclosure - stage and focus decide what the player sees
description: How the functions of v3 are activated step by step so that nobody is overwhelmed - stage gates, focus-driven depth (Glance, Manage, Master), triggers, the concept budget per stage, the rule that nothing harmful is hidden, and how it works with the existing stage table.
tags: [v3, design, onboarding, interface]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T16:41:09Z" }
---

# Progressive disclosure

**[E]** Owner, 2026-12-05 and 2026-12-06: the systems open slowly, the
interface is slimmed down, an option shows everything greyed out with a
reason, and the functions are activated to match the focus a person sets,
so that nobody is overwhelmed while the interface stays intuitive and the
decisions stay powerful. This page extends the stage table of
[The first hours](/features/v3-first-hours.md).

## 1. Two axes, not one

**[V]** The first hours knew one axis: the **stage** (what research and
size have opened). That is not enough for a game with five careers, a
court and trade: a Händler and a Kriegsherr at the same stage need
different depth. So there are two axes:

* **Stage (what exists).** Set by research (Astronomie, communication),
  size and events. A system below its stage does not exist for the player:
  it has no menu, no map layer, no Lexicanum article (only a grey stub).
* **Depth (how much of it he handles).** Per system and per player:
  **Glance** (a single tile and a default that works), **Manage** (the
  normal controls), **Master** (every control, templates, doctrines).

Reference: Anno adds a population tier with new needs, not a new menu;
CK3 shows a number at first and the breakdown on a hover and the rule in
the encyclopedia - the same three layers.

## 2. How depth is offered

* **[V]** Every system starts at Glance when its stage opens. The player
  raises the depth himself; the game **offers** it, never forces it: after
  a system has been used several times in a short period (example: five
  hand actions in a week) the Kommando offers „Vertiefen?“ once, with what
  it adds, and remembers a no for a long time.
* **[V]** The careers steer the offers. What the player practices raises
  the weight of its offer: a player who runs convoys is offered the route
  planner at Manage early; the fleet formation editor can wait.
* **[V]** Depth can be lowered at any time without loss. The settings of a
  deeper level stay stored; at a lower depth they run as a policy
  (the delegation ladder of [Advisors and court](/features/v3-advisors-court.md)).
* **[V]** The option „Alles zeigen“ (decided, owner, 2026-12-05) shows every system at
  Master depth, greyed where its stage is missing, with a tooltip naming
  what opens it. It is a per-player option; the switch from one interface
  to the other (see [Classic and modern](/features/v3-mode-switch.md)) keeps it.

## 3. What opens a system

**[V]** Four triggers, always shown in the tooltip of the greyed form:

| Trigger | Example |
|---|---|
| Research | Astronomie 1 opens the coordinates; communication 2 the messages |
| Size | the fourth world opens the sector; the first vassal opens the realm laws |
| Event | the first unrest opens the court; the first attack opens the Lage list in full |
| Practice | the career Händler opens league and toll rules at Master |

A system may have more than one trigger (the first that fires opens it),
so a player who skips a research line is not locked out.

## 4. The concept budget

**[V]** A stage introduces **at most one new verb** (a thing the player can
do that he could not) and at most two new nouns (things he sees). Check:
the stage table lists the verb and the nouns per stage; a stage with more
fails the review of the requirements. Example for the table of the first
hours: stage 1 - verb „plan a route“, noun „Koordinaten“; stage 2 - verb
„build a ship“, noun „Orbit“; stage 3 - verb „write to others“, nouns
„Nachricht“, „Gilde“.

## 5. Nothing harmful is hidden

**[V]** Hiding is for decisions, never for consequences:

* a system that is not opened still shows a **risk alert** when its state
  turns bad (the unrest of a world before the court is open appears as a
  single line in the Lage list, with the button that opens the court);
* an effect of another player on a hidden system is announced in a form
  that needs no open system (see abuse potential);
* the Lexicanum stub of an unopened system says in one sentence that it
  exists and what opens it.

## 6. Defaults that work

**[V]** Every system has a default policy such that doing nothing never
ends a round: production runs, governors keep their focus, an advisor
answers a proposal after a time by the safe option. This is also what
makes an offline player safe. The vacation mode of
[Vacation mode](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/vacation-mode.md) stays the full pause.

## 7. Open

* **[U]** The number of hand actions that makes an offer; the stage verbs
  and nouns of the later stages 4 to 11.
* **[U]** Whether depth is remembered per account or per round.
  **[V]** Per account, because the player has learned it.

## Abuse potential

* A late joiner or a second account sees systems the player has not
  opened: nothing - depth is a view, the rules apply in full either way.
* **Hidden system attacked before the victim sees it** (intrigue against
  a court that is not open, a raid before the Lage list is open): rule -
  a player can use an effect against another only if the target player
  has the matching system open **or** is told by an alert at the moment
  of the act (the alert does not need the system). Test: a deterministic
  run where an unopened court is the target of an intrigue and the Lage
  list contains the alert in the same tick.
* Staged flight and newbie protection: a stage never lifts protection by
  itself; the protection rules of the round stay as they are.
* Multi-accounts opening stages to feed another: opening a stage gives
  nothing to transfer; no rule needed beyond the existing ones.
