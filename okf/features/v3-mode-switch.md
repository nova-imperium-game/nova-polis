---
type: Specification
title: Classic and modern - two switches, rule set per round, interface per player
description: Proposal of how a player moves between the classic and the modern game from round to round - the rule set is per round, the interface is per player and changes any time, every modern feature has a list form, presets for the feature switches, and what carries over between rounds.
tags: [v3, design, rules, interface]
status: draft
generated: { by: "agent:claude", at: "2026-12-15T21:28:20Z" }
sources:
  - { id: nova-polis-141, resource: "https://github.com/nova-imperium-game/nova-polis/issues/141" }
---

# Classic and modern

**[E]** Owner, 2026-12-06: from round to round one must be able to switch
between the classic and the modern. Earlier decided [E] (O36): a round
runs with the classic or the modern rule set, the development is separated
per feature, only the core supports both ([v3](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/ops/v3.md)). Open there: which
features belong to „Modern“, and whether the interface V3 is also offered
with the classic rule set. This page answers both by recommendation.

**[E]** (owner, 2026-12-14, #141) Dropped for Nova Polis: the standalone
game has no switch between classic and modern from round to round; the
classic game goes on in nova-imperium. This page stays as history.

## 1. Two switches

**[V]** What „classic“ and „modern“ mean is two different questions that
were one so far:

| Switch | Decides | Set by | Changes |
|---|---|---|---|
| **Regelsatz** | which rules and systems exist (careers, court, ledger, trade routes, commanders, epochs) | the admin in „Neue Runde“ | per round, fixed during it |
| **Oberfläche** | how the game is shown: *Klassisch* (pages, tables, the known navigation) or *Modern* (map, cards, Kommando, Lage) | the player, in the options | any time, also during a round |

So a player can play a classic round with the modern interface (the map
as the front end of the classic rules - epoch 1 and 2 need nothing of the
later systems, [The long game](/features/v3-long-game.md), section 8) and a
modern round with the classic interface, because every modern feature has
a **list form**. The answer to the open question of O36: yes, the
interface V3 is offered with both rule sets.

## 2. The rule of the list form

**[V]** Every feature of the modern rule set ships with a plain form in the
classic interface: a table or page with the same data and the same actions.
Examples: the map card „Was kann ich hier tun?“ is the action list of the
object page; the Lage list is a page; the Rat is a page with a form per
seat; the Chronik is a list. The two forms read the same state and call
the same server actions. This is the property the architecture has to
carry; it also serves phones and screen readers (U5 of
[Open points](/open-points.md)).

## 3. Presets of the feature switches

**[V]** Every feature outside the core has a switch per round
([A switch for every feature](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/ops/feature-switches.md)), and with many
switches the combinations multiply (gap L12 of [V3 gaps](/features/v3-gaps.md)).
So the dialog „Neue Runde“ offers **presets**:

* **Klassisch**: the core and the classic features as today.
* **Modern**: the whole v3 as its stages allow.
* **Eigene Wahl**: single switches, with the dependencies checked
  (a feature that needs another is greyed with the reason, as already
  decided for test features), for experienced admins and test servers.

Every preset is a tested configuration (CI starts each and plays a smoke
sequence); a free choice is allowed but marked „nicht getestet“ when it is
not a preset.

## 4. What carries over between rounds

**[V]** Rounds are separate worlds. What the player brings:

* the **account, friends, the guild** and the options (including
  the interface and „Alles zeigen“), as today;
* the **depth settings and the learned systems**: a player who has
  opened the court in one modern round starts the next at Manage there
  (depth is per account, [Progressive disclosure](/features/v3-progressive-disclosure.md));
* the **chronicle and the careers' titles** as history, shown in the round
  archive with the **rule set named** ([Round archive](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/round-archive.md));
* **no rule-set advantages**: nothing of a modern round gives resources,
  items, ships or characters in another; the highscore and its categories
  are kept **per rule set** so that the lists compare like with like.

## 5. Switching the interface in the middle of a round

**[V]** The choice is stored per account and applied at the next page load
and by a switch in the header. State that only the modern interface holds
(map position, pinned worlds, open cards) is kept on the server per
account, so a switch back and forth loses nothing. Drafts in forms stay
([O27](/open-points.md) of the data exchange).

## 6. Open

* **[U]** Which features belong to „Modern“ by default (the concept
  proposes: everything of v3 except what the classic rounds already have).
* **[U]** The names „Klassisch“ and „Modern“ for both switches.
  **[V]** Use „Klassisch/Modern“ for the rule set and „Seiten/Karte“ for the
  interface, so nobody confuses them in the options.

## Abuse potential

* **Using the modern interface to see more than the rules give:** the
  interface shows only data the rule set has and the player may know;
  test: for a classic round every view of the modern interface is a
  function of the same visible state as the list form (a deterministic
  comparison of the two for a seeded round).
* **Two accounts, one per rule set, to feed rewards:** nothing carries
  between rule sets (section 4), so there is nothing to feed.
* **Switching the interface to bypass a limit** (an action limit or a
  confirmation only in one form): all checks are on the server; the two
  forms call the same actions ([Checks of the server actions](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/architecture/action-checks.md)).
* **Free choice of switches as a way to a combination that was never
  tested (dependencies broken):** dependencies are checked on the server;
  the combination is marked and logged in the audit log.
