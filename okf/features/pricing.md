---
type: Specification
title: Prices of standing mechanics scale with the economy
description: Base × inflation index × realm factor, never below the base, for the mechanics paid with Adamant the whole round; measurement, smoothing, bounds, game-master knobs, the admin tab „Preise“ (issue #167).
tags: [game, economy, prices, admin, balance]
status: draft
generated: { by: "agent:claude", at: "2026-12-21T12:00:00Z" }
sources:
  - { id: nova-polis-167, resource: "https://github.com/nova-imperium-game/nova-polis/issues/167" }
---

# Decisions of the owner

* **[E]** Fixed Adamant prices of standing mechanics lose their weight
  („3k Adamant sind zu Anfang teuer, aber schnell nicht mehr viel wert“);
  they scale (owner, 2026-12-16, #167).
* **[E]** Price = base × inflation index (money in the game, the same for
  all) × realm factor (income of the realm) (owner, 2026-12-16, #167).
* **[E]** Only for standing mechanics available the whole game, not for
  every fixed price (owner, 2026-12-16, #167).
* **[E]** The base is the lower bound; the realm factor has an upper bound
  (×5) (owner, 2026-12-16, #167).
* **[E]** Every knob is in the admin panel, finely tunable during a
  running round, as game-master tooling to react quickly to problems of the
  players (owner, 2026-12-16, #167).

# Rules **[V]**

* `polis_core::pricing`, `World.pricing`. Every `pricing.sample_ms` of game
  time, at its moment wherever time passes (`World::produce`), so how often the world is
  advanced does not change a price) the world measures:
  * the money of the median realm: the Adamant in its stores (worlds of a
    split realm that are lost do not count);
  * the Adamant each realm mines per tick.
* Both are smoothed: a new measurement weighs `pricing.smoothing_permille`
  (default 100 ‰ every 6 h, so one day without income moves a realm factor
  by about a third and the realm still pays most of it; dropping the income
  on purpose costs more than it saves).
* Index = smoothed money of the median realm ÷ the same at the first
  measurement, at least 1 (deflation makes nothing cheaper), at most
  `pricing.index_max_permille`. The median, not the mean: a few hoarders
  neither drive the prices of all nor can use them; with the mean the
  simulation's Abwehr rose to 1,878 ‰ of its first-day weight, with the
  median 1,242 ‰ (10 rounds, 2026-12-16); over 100 rounds 1,333 ‰ (2026-12-21).
* Realm factor = smoothed income of the realm ÷ mean of all realms, between
  `pricing.realm_min_permille` (250 ‰) and `pricing.realm_max_permille`
  (×5). A small realm pays less, but never below the base.
* Knobs `pricing.index_weight_permille` and `pricing.realm_weight_permille`
  pull a factor towards 1 (0 = off, 1000 = full, up to 2000). Every
  `pricing.*` number is `live`.
* Price = max(base, base × index × realm factor). A price a mechanic already
  lowered (a trading post in a republic's market) is scaled from that base.
* Before the first measurement every price is its base.

# What scales **[V]**

Standing mechanics (`pricing::SCALED`): trading post, probe (Spähschädel),
Abwehr, tax gift, strengthening a garrison, moving the seat, relay,
navigators' house, surveying a warp route, taking lost worlds back with the
fleet, help with Adamant at a gate, the commission of a gate (in a galaxy and
the Adamant base of a bridge; the Richtquarz has its own price). Letter of
marque and free captains join once PR #165 is merged.

Not scaled: one-off costs (founding a trading house, the mission „Das
Signal im Eis“), events (Ordal), payments between players (tribute, fines),
things with their own cost curves (ships, troops, buildings) and Dyson
shares (already per level).

# Where it lives

* Admin page „Preise“ (group „Runde“) (`/admin/preise`, `server/src/http/handlers/admin/prices.rs`):
  index, realm factor per realm, base and price of every scaled mechanic
  per realm. The knobs are in „Zahlen“, system `pricing`.
* Windows show the scaled price (`Round::price`).
* Tests: unit tests in `pricing.rs` (bounds, knobs during the round, a dip
  of income, determinism against how often the world advances); an
  architecture test forbids reading a scaled base with `value(Param::…)`
  outside `pricing.rs`; `e2e/preise.spec.ts` (seed `szenario-preise-skaliert`);
  KPI `sim:standing-prices` (the Abwehr keeps 75 % to 150 % of its weight
  against the Adamant in store from the first to the last day).
