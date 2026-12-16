---
type: Specification
title: Jump gates, Ordal and Richtquarz
description: The rules of the jump gates (inner gates, bridges, exits), their wear and upkeep, the guilds of navigators, drift and conjunctions, and Ordal with its Richtquarz, mining, unrest, uprising and trade with the guild (build plan B7).
tags: [game, gates, ordal, richtquarz, guild, drift]
status: draft
generated: { by: "agent:claude", at: "2026-12-13T07:22:46Z" }
sources:
  - { id: nova-polis-130, resource: "https://github.com/nova-imperium-game/nova-polis/issues/130" }
  - { id: nova-polis-83, resource: "https://github.com/nova-imperium-game/nova-polis/issues/83" }
---

# Decisions of the owner

* **[E]** Build the whole V3 study and everything worked out in the OKF;
  Claude decides the details and marks them [V] (owner, 2026-12-12, #130).
* **[E]** (owner, 2026-12-11, #83) The gate decisions hold as in
  [Ideas of the interface study V3](/features/v3-study-ideas.md) sections
  37, 38, 40 and 89 (issue #83): without Richtquarz the upkeep doubles every
  two weeks and drops again once Richtquarz is used; one Richtquarz gives
  +20 condition; hacking a lock costs −10 standing with the guild and a
  chronicle entry, a fight if a guild fleet guards the gate, no waiting
  time, no spy ship; no build crews; wear by freight and direction, each
  side on its own; a corridor exit costs half, wears double, and lies at
  most a fifth of the mean galaxy distance from the bridge; for the guild
  upkeep with dark matter costs half.

# Where it lives

* Rules: `polis_core::gates` (`mod.rs` founding and pulses, `orders.rs`,
  `travel.rs`, `drift.rs`, `guild.rs`, `chronicle.rs`, `purse.rs`) and
  `polis_core::ordal`. Commands `Command::Gates`, `Command::Ordal`; events
  `EventKind::Gates`, `EventKind::Ordal`; refusals with a German reason
  `Refusal::Forbidden`.
* Numbers: params.toml section „Jump gates, the guild of navigators, Ordal
  and Richtquarz“ (`gates.*`, `ordal.*`), all [V] guesses.
* Server: window `server/src/game/windows/gates.rs` (keys `tore`, `ord`,
  and the selection `auswahl` with `tor:<id>:<side>`), notices in the same
  file, seeds `server/src/game/seeds/gates.rs` with
  `server/seeds/gates.json`. Frontend `resources/js/windows/Tore.tsx`.
* Map: marks `sprungtor` (path `<gate>:<g>:<s>`, one per end in a known
  system) and `ordal` (once its system is known) from
  `polis_core::gates::marks` in `chart::MARKS`, and `strom` (path `<g>-<g>`)
  halfway between two galaxies; their part of the window
  `auswahl` is `windows::gates::selection_part` in `map::SELECTION_PARTS`
  (the lines with their notes, the buttons that can be pressed). The
  window of the gates opens its own richer selection `tor:<gate>:<g>:<s>`.
* Simulation: bots `polis-sim/src/gate_bots.rs`; KPIs
  `richtquarz-concentration` and `uprisings`.

# Rules **[V]**

* **Pulse.** Gates and Ordal change once per `gates.pulse_ms` (a game day)
  on a fixed grid from the round start, run from `World::advance` after the
  ticks; amounts are kept in thousandths (milli) so a pulse loses nothing.
* **Founding** with the universe: `gates.inner_links` inner gates per
  galaxy, `gates.bridges` bridges between neighbouring galaxies, one
  dark-matter stream (anomaly) per neighbouring pair, the Raumfahrergilde
  and the Freie Lotsen with their starting stock.
* **Wear** per side and pulse: idle wear plus freight / `freight_per_point`;
  an exit wears double; a conjunction halves the idle wear of a bridge.
  Below `slow_below` the charge is slower, below `visible_below` the wear is
  told in the chronicle, below `risky_below` a jump loses ships with
  `loss_chance`, at 0 the gate collapses to a wreck. A wreck can be rebuilt
  for the price of a new gate.
* **Upkeep.** Sides below `topup_below` are fed each pulse by their warden,
  else by the guild: bridges with Richtquarz (+`quartz_points`), inner
  gates with dark matter (+`matter_points`). A player warden pays dark
  matter with Adamant (`matter_price`). Others may help with Adamant or
  Psikristall (+`help_points`, at most once per side and week); the help
  price doubles every `help_doubling_weeks` without Richtquarz.
* **Toll** `gates.toll` of the cargo, from the capital; a quarter
  (`orderer_share`) to whoever ordered the gate, the rest to the warden or
  the guild. Toll goes to the warden's capital: there is no realm purse
  yet.
* **Commission.** Anyone with standing `standing_needed` orders a gate: an
  inner gate for `inner_price` Adamant and `anchor_matter` dark matter of
  the guild; a bridge for `bridge_price` plus `bridge_quartz` Richtquarz at
  the spot price (half the quartz during a conjunction), only to a galaxy
  the realm knows, one bridge of the main guild per pair. Building takes
  `build_ms`; without quartz at the guild the order waits.
* **Exit** of a corridor: half price, double wear, only within the limit
  (mean nearest-neighbour galaxy distance ÷ `exit_divisor`).
* **Lock and hack.** Guild members lock a gate; a hack costs
  `hack_standing` standing, writes the chronicle, slows the passage
  (`hack_slowdown`), and fails into a fight where the guild guards the gate.
  The fight itself waits for the fleets (B2).
* **Career.** Taking over the upkeep makes a realm a member of the guild;
  the career lapses after `career_lapse_ms` without a deed.
* **Drift and conjunctions (§90).** Distances between galaxies grow by
  `drift_per_week`. Every `conjunction_every_ms` two drawn galaxies come
  close for `conjunction_ms`: bridges between them wear less, need half the
  quartz, and the spot price of Richtquarz drops by
  `conjunction_price_cut`; the notice comes `conjunction_notice_ms` ahead.
* **Streams** of dark matter carry `stream_matter`, lose `stream_loss` per
  week and run dry to a trickle of `stream_trickle`: a dry stream
  carries no route (late-round scarcity of dark matter is intended).

# Ordal **[V]**

* Ordal lies in the middle galaxy in the system nearest its centre, on an
  orbit beyond the ordinary worlds. It is **not** an ordinary world of the
  universe (no stock, no facilities): its state is `World.ordal`.
* **Holder** free, a realm, or the Schürferbund after a won uprising.
  Occupying a free Ordal takes it; a held one is besieged for `siege_ms`
  (no fleets yet: the siege is a timer, B2 adds the battle).
* **Mining** gentle, usual or hard; cost per unit rises with the pace and
  with Raubbau, which hard mining builds up. Unrest rises with the pace,
  Raubbau and grudges; above `seethe` the miners seethe, above `rise` they
  rise; held above `calm_below` for `win_weeks` they win: Ordal goes to the
  Schürferbund and `ordal.uprisings` counts up. The wave of uprisings on
  every world with bad mood (owner [E], 2026-12-10, #83, §89) and the sixth house are not
  built: mood comes with B4, houses with B5; they read the won uprising
  from the chronicle (`What::Won`).
* **Calming**: garrison, share for the miners, council of elders (no hard
  mining), ringleaders (may fail and backfire), or a mission of the guild.
* **Trade.** The holder offers Richtquarz to the guild; the guild accepts
  up to `counter_at` of the fair price, counters up to `counter_up_to`,
  refuses above. A contract delivers each pulse. The Freie Lotsen buy at
  `lotsen_share` of the spot price; Kaltmark pays `kaltmark_price` and
  standing (its favour is only an event yet). Hoarded quartz decays by
  `hoard_decay` a week.
* **Interface to trade (B1):** `ordal::spot_price(world, settings,
  moment)` and `ordal::transfer(world, from, receiver, amount)` (milli).

# Scenarios and tests

* Seven scenarios of the study are green: tor-auftrag, tor-sprung,
  tor-wartung, tor-verschleiss, weg-zwischen-galaxien, ordal, ordal-preis;
  plus `e2e/gates.spec.ts`.
* In the seeds Lea's capital lies in galaxy 2, so the gates of tor-sprung
  and tor-wartung to 1:40 and 1:39 are bridges kept with Richtquarz; in the
  study they were inner gates. The scenarios ask only what both show.
* KPI `richtquarz-concentration` counts realms and the Schürferbund; the
  guilds count into the whole but are not judged, because they burn the
  quartz in their gates.

# Open [U]

See O67 in [Open points](/open-points.md).
