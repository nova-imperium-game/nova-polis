---
type: Specification
title: Houses, succession and the split of a realm
description: The five houses led by the game, stance and standing per realm, envoys and their pleas, the ruler who ages and dies, the will and the regency, the danger of a dispute and the split of a realm, and the ways back (ideas §76, §90; build plan B5).
tags: [game, houses, succession, politics]
status: draft
generated: { by: "agent:claude", at: "2026-12-13T00:40:37Z" }
sources:
  - { id: nova-polis-97, resource: "https://github.com/nova-imperium-game/nova-polis/issues/97" }
---

# Decisions of the owner

* **[E]** Other houses play along as vassals and opponents, few enough that
  the player meets a new one now and then; disputes over the succession can
  split the realm if the citizens are ignored (owner, 2026-12-07, ideas §76).
* **[E]** The succession is taken as an extension of what exists: a will and
  a regency (owner, 2026-12-12, ideas §90, #97).
* **[E]** Build the whole study; Claude decides the details as [V] (owner,
  2026-12-12).

# Houses **[V]**

* `polis_core::houses`. Five houses as in the study: Haus Veyr (trading
  house, rival), Glutsippe Askar (Glutgeborene, vassal, claim), Hain von
  Thal (tree people, neutral), Dynastie Nekh-Amun (Eternal, rival, claim),
  Brutmutter Skarr (brood, rival).
* Each realm meets them one after another by game time since its founding
  (`houses.meet_first_ms`, `houses.meet_every_ms`), not by stage: stages do
  not exist yet. A house with a claim claims the newest world of the realm
  other than the capital at that moment.
* Per realm and house: greeted or not, stance (vassal, ally, neutral,
  rival), standing 0 to `houses.standing_max`, claim, waiting envoys, seat in
  the council, raised levy.
* The first envoys: receive, hear coolly, or leave at the gate (the others
  learn of it). After that the deals by stance: rival (fief, marriage,
  tribute, grant), vassal (seat in the council, raise the levy, release),
  neutral (pact, grant, fief); a fief and a marriage-alliance need a
  minimum standing. Every effect is a number in `[houses.*]`.
* A greeted house sends envoys on its own every `houses.plea_every_ms`; they
  wait `houses.plea_deadline_ms` (band „Braucht dich“ with the deadline) and
  leave offended without an answer. The text follows the stance (study
  jsZ35).
* Vassals pay `houses.tribute_adamant` to the capital every
  `houses.tribute_every_ms`, raised by `houses.levy_permille` after a levy.
* Time-driven facts (a house shows itself, envoys come and go, tribute, the
  death of a ruler, the end of a regency) are settled closed-form from the
  game time: views see them at once, and the next accepted command writes
  them as events, so a replay of the command log gives the same events.

# Succession **[V]**

* The ruler ages by `houses.year_ms` per year from
  `houses.ruler_years_start` and dies at `houses.lifespan_years`. Candidates
  per realm: daughter (general), nephew (merchant), the council; names are
  drawn from fixed lists by seat and generation (seat 1: Ilse and Corvin
  Vael, as in the study).
* Naming the heir is the will (§90): houses with a claim that are not allied
  lose `houses.will_passed_loss`. The council choice gives no dispute over
  the crown; the eldest candidate (the nephew) takes the throne.
* An heir younger than `houses.majority_years` rules under a regency for
  `houses.regency_ms` (§90). The court deciding more by itself waits for
  the court of B4.
* Under the law „Republik“ of politics (§91, `polis_core::republic`) the
  houses elect the heir with their standing, a will is refused and the
  succession does not count as open; the throne window shows the votes
  („Nachfolge: Wahl der Häuser“, „Vorn liegt … mit … Stimmen“). See
  [Politics](/features/politics.md).
* Danger of a dispute: open succession, every world below
  `houses.mood_loyal` (the mood of B4), every house with a claim below
  `houses.claim_below`, every doubting vassal; capped; 25 people talk, 50 a
  dispute threatens (band notice „Erbstreit droht“ with the time of death as
  deadline, window `erbstreit`).
* If the ruler dies at a danger of `houses.danger_split` or more, every
  discontented world other than the capital splits off; it follows the
  claiming house if that house claims it or its mood is below
  `houses.mood_follow_claimant`, else an own lord. A seceded world keeps its
  owner (gap L3: nothing offline removes an asset) but delivers nothing.
* The mood the houses read is the mood of the politics (`politics::mood`,
  B4).
* Ways back: a say for the citizens (the worlds return; each remembers it
  with `politics::Cause::Heeded` and `houses.voice_weight`), a contract of inheritance (the claimant becomes an
  ally), or force (`houses.force_adamant`, every house loses standing).

# Windows **[V]**

`politik:thron`, `politik:haeuser`, `politik:haus:<id>` (tabs of the
politics window of B4, which opens them with `data-n="open"`), `erbstreit`.
Every option names its effect before it is taken.

# Open **[U]**

* Whether a player can inherit a house, and how a game-led house behaves
  over a whole round beyond its envoys (study §76 [U]).
* Stress and traits of the ruler shorten his life (§77, B2/B4).
* All numbers are guesses until the simulation measures them.
