---
type: Specification
title: Economy and trade in v3 - three depths for routes, markets and leagues
description: How the trade of section 20 of the study (markets, fixed routes, tolls, monopolies, leagues after Silk & Silver and the Hanseatic simulations) is made operable - Glance, Manage and Master for trade, automatic convoys, price memory, couplings to politics, and the loops that must be closed.
tags: [v3, design, economy, trade]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T16:41:09Z" }
---

# Economy and trade in v3

**[E]** Owner, 2026-12-05: trade on fixed routes with the guild of
navigators, after the Crusader Kings III expansion „Silk & Silver“, in
connection with politics
([Ideas of the interface study V3](/features/v3-study-ideas.md), section
20). The markets, routes, tolls, monopolies and leagues are researched
there. This page adds how the player operates them and how they act on
the other systems.

## 1. Three depths of trade

**[V]** The trade system is a worked example of Glance, Manage and Master
([Progressive disclosure](/features/v3-progressive-disclosure.md)).

| Depth | What the player does | What the game does | Opens by |
|---|---|---|---|
| **Glance** | looks at the Börse as today: exchange at ratios | prices move as now ([Marketplace](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/marketplace.md)) | classic, always |
| **Manage** | draws a **route** between two own or friendly markets, picks a good, a size and a rhythm; sets a **toll** on own markets | a convoy runs the route again and again; the Kämmerer re-orders when stock runs out; the route is on the map, shows profit, risk and the last result | first colony beyond the home system; the guild of navigators |
| **Master** | commission routes for others, monopolies on a category, trading posts on foreign worlds, a league with its rules | the league's cohesion, the tolls of leagues, the war of trade | career Händler, a league, or a republic form of rule |

The Kämmerer ([Advisors and court](/features/v3-advisors-court.md)) is the
Rat rung of all three: at Glance he suggests the exchange, at Manage he
runs convoys by policy („halte Vorrat über X“), at Master he negotiates
within the league's rules.

## 2. What the Hanseatic simulations add to „Silk & Silver“

* **[V]** **Price memory.** Beside the prosperity of a market (the CK3
  model of the study) a market keeps a smoothed price per good that moves
  with stock and consumption, so a route that always sells the same good
  into the same market earns less each day until others fill the gap.
  The prosperity decides the level, the memory decides the change. This
  answers the open question „prosperity or supply and demand“ of section
  20 with both, which keeps the first hours simple (Glance shows only the
  ratio) and gives Master something to play.
* **[V]** **Convoys with automatic round trips**: Patrician and Port Royale
  make the route the unit of play, not the single trip. The route has a
  state (running, waiting for goods, raided, blockaded), shown on the map,
  and an entry in the Lage list when it needs the player.
* **[V]** **Standing in a market** (the league's cohesion at player level):
  a trader who keeps contracts and pays tolls has a standing that lowers
  tolls and raises the share when traders meet; one who raids a route or
  breaks a commission has a fact against him
  ([The ledger](/features/v3-systemic-interplay.md)).

## 3. Couplings

* **Politics.** A form of rule decides the rights in trade (free world:
  toll by vote; tyranny: forced monopoly; republic: posts abroad); a
  monopoly is a fact that every other trader in the category holds against
  its owner; a toll that is too high is a demand of the worlds that pay it.
* **Fleets.** A route is protected, raided or blockaded by fleets; supply
  of a fleet is a route too (gap G15 of [V3 gaps](/features/v3-gaps.md)).
* **Energy.** Output of the macropolis and pit is the first trade good of
  the round; pollution travels with the goods as a fact on the market.
* **Knowledge.** Maps and recipes are goods; their price follows their
  rarity and falls when the Herold spreads them.
* **Missions.** A commission route is a mission with a fixed good and term.

## 4. The loops that must be closed

**[V]** Trade is the place where money-making loops live. Before it goes in:

1. **Round trips for profit** (buy at A, sell at B, rebuy at A): prices
   move with stock, so a loop pays less each time; a daily limit per pair
   exists already ([Marketplace](https://github.com/nova-imperium-game/nova-imperium/blob/main/okf/features/marketplace.md)).
2. **Wash trading with a second account:** two accounts trade at a price
   the first sets to push value; see abuse potential.
3. **Fees and tolls as a sink:** every trip pays a toll to the market's
   owner and a fee that disappears; the sum must exceed the gain of a pure
   loop by design. **[U]** The fee levels need the headless simulation of
   G12.
4. **Monopolies:** capped by category and time, and a league's cohesion
   falls when members undercut each other (section 20 of the study);
   a monopoly of more than a share of a category raises the unrest of the
   worlds it touches.

## 5. Open

* **[U]** How many goods beyond the three resources; **[V]** start with
  the three plus five derived ones and grow per epoch.
* **[U]** How raiding a route stays fair for players who are offline;
  **[V]** a raid on a route needs the route to be known (Auspex or scout),
  takes at most the cargo of one convoy and leaves a debris field like any
  battle; a blockade has a time limit and a warning to the owner.

## Abuse potential

* **Wash trading between accounts or buddies:** prices of the route move
  with total stock, trade between accounts that share a device or are in
  the same guild does not count towards standing and pays double toll;
  test: a sequence of trades between two linked accounts yields less than
  the sum of the tolls and fees.
* **Hiding resources in routes:** goods on a running convoy stay on the
  map and can be seen by Auspex and raided; a convoy cannot be parked
  beyond reach (the early-game pattern of the abuse review).
* **Monopoly as a protection:** a monopoly gives no protection from
  attack and does not stop espionage; only trade.
* **Combination Börse × routes:** the exchange fee applies on both ends, so
  a player cannot route around the fee by trading through his own
  market. Test: the same good through the exchange and through an own
  route costs at least the exchange fee.
