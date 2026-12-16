---
type: Specification
title: Missions and guilds
description: Missions with steps, waiting times and a free safe choice, the inventory of found items, and the guilds of players with doctrine, rules, consequences, fee, treasury, calls for help and the memory of the guild (issue #123, build plan B6).
tags: [game, missions, inventory, guilds]
status: draft
generated: { by: "agent:claude", at: "2026-12-15T03:13:52Z" }
sources:
  - { id: nova-polis-123, resource: "https://github.com/nova-imperium-game/nova-polis/issues/123" }
---

# Decision of the owner

* **[E]** Build the whole V3 study and everything worked out in the OKF;
  Claude decides the details and marks them [V] (owner, 2026-12-12, #123).
* Sources in the study: [Ideas of the interface study V3](/features/v3-study-ideas.md)
  sections 4 (inventory), 55 (missions), 68 to 70 (guilds, rules, fee) and
  90 (guild strike). Scenarios: mission, gilde-mission, gilde-regeln,
  gildenabgabe, zeitleiste (taken over from B1: the fee falling due).

# Missions **[V]**

* `polis_core::missions` holds a static catalog (`missions/catalog.rs`) and a
  journal per realm. A mission has steps; a step has choices; a choice says
  what it costs, what it gives (`Effect`: pay Adamant, set a flag, give an
  item, raise the standing in the own guild, wake another mission, write a
  mark into the journal) and what follows: the next step, a wait, or the end.
* **Every step has a free safe choice** (no cost, no condition) – a test of
  the catalog checks it. When the time to decide (`missions.decide_ms`)
  runs out, the speaker picks the first safe choice; the band says so
  beforehand („Sonst wählt dein Sprecher: …“).
* **Waits** (`missions.eis_probe_ms`, `eis_drill_ms`, `eis_listen_ms`,
  `lotse_quiet_ms`): the mission sits in „Folgen“ until the time is up.
* **Offers.** A mission is offered a set time after the realm joined
  (`missions.eis_offer_ms`, `lotse_offer_ms`) or when another mission wakes it
  („Die zweite Stimme“). Three missions for now: „Das Signal im Eis“, „Die
  zweite Stimme“, „Der Lotse ohne Gilde“; the texts follow the study.
* **Shared.** A mission marked shareable can be handed to the own guild
  (window „Gildenmission“); it then counts as a guild mission.
* **Inventory.** A choice can give an item (`Vorläufer-Kern`); the window
  „inventar“ lists them with their source. Equipment, experience, overdrive
  and recipes of section 4 are not built yet (see open).

# Guilds **[V]**

* `polis_core::guilds`: a guild has a name, a sigil (at most
  `guilds.tag_max_chars`), a doctrine, rules with consequences, a fee, a
  treasury, members with rank and standing, calls for help and a memory
  (the last `guilds.log_entries` entries).
* **Doctrines** as in the study: Hanse (fee on trades), Schwurbund (fee on
  income), Freie Sterne (no fee). The doctrine sets the default rules; the
  leader may switch each rule on or off and set its consequence (warning,
  fine, demotion, expulsion). Each change is written to the memory.
* **Fee.** Every `guilds.fee_period_ms` (not live: a change would move the
  periods under running dues) the fee is announced `guilds.fee_notice_ms`
  before it falls due and stays open `guilds.fee_window_ms`. Schwurbund: 
  `guilds.fee_income_permille` of the Adamant output of the capital in the
  period. Hanse counts trades, which come with B1; until then it owes
  nothing. The member pays all, half (`guilds.half_permille`) or nothing.
* **Suspicion.** Half raises the suspicion by `guilds.suspicion_half`, nothing
  or a missed window by `guilds.suspicion_nothing`. At
  `guilds.suspicion_threshold` the guild asks in the radio; the member
  answers (pay the rest, explain, stay silent – each changes the standing)
  and the leader decides the consequence or looks away. A fine is the
  shortfall times `guilds.fine_factor`, at least `guilds.fine_minimum`.
* **Calls for help.** A member asks the guild (title, text, request,
  reward, open `guilds.call_ms`); the others answer yes, for a price or no,
  and the standing of both sides moves by the `guilds.call_*` numbers. A no
  against the rule „Hilfe“ costs more.
* **Leaving.** The leader hands over to the member with the highest
  standing (ties: the first seat); an empty guild is dissolved.
* Every guild and mission command goes through `game::play` and lands in the
  game events; the windows describe each one in the log.

# Windows, notices and seeds **[V]**

* Windows: `missionen`, `missionen:<tab>`, `mis:<code>`, `inventar`,
  `gilde`, `gilde:<tab>` (politik, mis), `ruf:<id>`, `gabgabe`
  (server `game/windows/missions.rs`, `guilds.rs`; client
  `windows/Gilde.tsx`).
* Band: an open mission step (decision, with deadline), a due fee (decision),
  an announced fee (timeline, „fällig in HH:MM“), a question of the guild
  (urgent), flagged members for the leader, open calls, the memory.
* The title of a notice with a window is a button that opens it (`lgo`); the
  action `dtopen` opens a window from inside a window.
* Seeds (`seeds/guilds.rs`, `seeds/missions.rs`, `server/seeds/guilds.json`):
  Lea leads the Eisenbund [EIS] (Schwurbund) with Gorrim, Torvik and Ostara.
* Simulation: the bots of the traders and diplomats play missions and guilds
  (`polis-sim/src/guilds.rs`).

# Open **[U]**

1. The Hanse fee on trades needs the trade of B1.
2. Items of fleets (equipment, experience, overdrive, recipes, section 4)
   and the scenario „gegenstand“ need the fleets of B2.
3. The guild strike (section 90) needs the guilds of the Ordal (B7).
4. Founding a guild and a call for help need text input in the window;
   today only commands, seeds and the bots do it.
5. All numbers are guesses until the simulation measures them.
