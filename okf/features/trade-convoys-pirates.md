---
type: Specification
title: Trade, convoys, pirates and supply
description: The Börse of the Hanse and the offers of players, fixed routes run by convoys, one-off flights, pirate areas with escort, detour and convoy insurance, tolls and the price memory of markets, the automatic supply by a minimum stock, the consumers of fuel cells, letters of credit and futures on Richtquarz, raiding a nest, regard between realms, trade corridors of influence and loops that do not pay (issues #116, #154, #220, #443, build plan B1).
tags: [game, trade, convoys, pirates, supply, boerse]
status: draft
generated: { by: "agent:claude", at: "2026-12-17T17:30:00Z" }
sources:
  - { id: nova-polis-116, resource: "https://github.com/nova-imperium-game/nova-polis/issues/116" }
  - { id: nova-polis-144, resource: "https://github.com/nova-imperium-game/nova-polis/issues/144" }
  - { id: nova-polis-220, resource: "https://github.com/nova-imperium-game/nova-polis/issues/220" }
  - { id: nova-polis-443, resource: "https://github.com/nova-imperium-game/nova-polis/issues/443" }
  - { id: nova-polis-797, resource: "https://github.com/nova-imperium-game/nova-polis/issues/797" }
---

# Decision of the owner

* **[E]** Build the whole V3 study and everything worked out in the OKF;
  Claude decides the details and marks them [V] (owner, 2026-12-12, #116).
* **[E]** Trade on fixed routes after „Silk & Silver“, with the guild of
  navigators (owner, 2026-12-05, [Ideas](/features/v3-study-ideas.md) §20);
  routes are clickable, the player does not know what moves on them (§36);
  convoys become visible on the map and can be intercepted (§58); no fixed
  number of convoy lines, what counts is how pirates rage and how lines are
  defended (§80); pirate areas are shown on the map (§84); convoy insurance
  and futures on Richtquarz (§90). See also
  [Economy and trade in v3](/features/v3-economy-hansa.md).

# How it is built **[V]**

`polis_core::trade` (state `World.trade`), commands `Command::Trade`,
events `EventKind::Trade`. Every number is in `params.toml`, section
`trade.*`.

* **Freighters and escorts.** A realm starts with
  `trade.start_freighters` Frachtläufer and `trade.start_escorts`
  Geleitschiffe; a freighter carries `trade.freighter_capacity` and costs
  `trade.freighter_cost_adamant`. Freighters are bound while a route or a
  flight uses them. Warships are build plan B2; escorts may later be backed
  by real ships.
* **Flight time** is the straight distance of the two stars times
  `trade.travel_ms_per_unit`, at least `trade.travel_min_ms`. Convoys stay
  in their galaxy; between galaxies only gates carry (B7).
* **Trips are no events.** Like the ticks of a world, a trip follows from
  the time: `World::advance` stops at every moment a convoy is due
  (`trade::next_due`) and settles it at the stock of the last full tick.
  A test holds many small steps equal to one jump.
* **Börse of the Hanse.** The three raw resources trade at a Kurs (‰ of
  their value `trade.value_*`); a trade moves the Kurs by
  `trade.kurs_impact_per_load` per freighter load (between
  `trade.kurs_min_permille` and `trade.kurs_max_permille`), and it drifts
  back by `trade.kurs_recovery_per_hour`. The fee
  `trade.exchange_fee_permille` vanishes. What is bought comes with the own
  freighters after `trade.exchange_trip_ms`.
* **Offers.** A player puts goods aside for a price in another good
  (`trade.offer_ms`); who takes it pays at once through the Hanse and
  fetches the goods with his freighters (there and back).
* **Routes.** A route runs from an own world to a target again and again
  until it is closed: load, fly, unload, fly home, load again. To an own
  world it is supply (the goods arrive); to a foreign world it is trade
  (the market buys them); to a consumer it feeds a fleet. A foreign market
  pays the value of the good less its memory (`trade.saturation_*`: each
  freighter load sates it, it recovers per hour), takes its toll (owner's
  choice up to `trade.toll_max_percent`, else `trade.toll_default_percent`)
  and the Hanse its fee `trade.route_fee_permille`; the proceeds fly home.
  The value of a made good is the value of its inputs times
  `trade.made_markup_permille`. For the goods the Börse trades the route
  price follows the Kurs, never above the worth: worth × min(Kurs of the
  good / Kurs of Adamant, 1); made goods keep their worth (#443).
* **Pirate areas.** Each galaxy gets `trade.pirate_areas_per_galaxy` areas
  drawn from the seed of the universe, with a radius and a pressure (the
  share of the cargo they take, ‰). A route whose straight way passes an
  area loses the pressure of the worst one on each trip. A realm can hold
  its hand over an area (a letter of marque, B2) and gets
  `trade.patron_share_permille` of the loot. Choices: an escort cuts the
  loss by `trade.escort_cut_permille`; a detour flies around every area at
  `trade.detour_permille` of the length; the Hanse insures a route for a
  premium of `trade.insurance_premium_permille` of the expected loss and
  pays `trade.insurance_payout_permille` of the lost value, never more than
  was lost.
* **Raiding a nest** (#220, Z05–Z07). „Nest ausheben“ in the selection
  window of a pirate area needs `trade.raid_fighters_low` fighters, or
  `trade.raid_fighters_high` when the pressure is at least
  `trade.raid_strong_permille`: Abfangjäger and Jagdkreuzer (by hull, own
  designs count) of own fleets that stand within `trade.raid_range` map
  units of the nest and are not tired: a fleet that raided rests for
  `trade.raid_cooldown_ms` (#797). The ships are not lost; the area
  disappears. The patron's regard of the raider falls by
  `trade.raid_patron_regard`, the raider's standing with the main guild of
  navigators rises by `trade.raid_guild_standing`.
* **Regard between realms.** A ledger 0–100 per pair of realms
  (`trade::regard`, start `trade.regard_start`), shown in the window
  `handel` („Ansehen bei <Reich>“) and in the selection window of an area
  with a patron. It has no further effect yet.
* **Loops do not pay** (#443, G14). The toll, the Hanse fee and the
  exchange fee of a pure round trip (Börse, own route, sale, buy back)
  exceed its gain, and each repetition pays less (the market memory decays
  by `trade.saturation_decay_per_hour`, slower than one loop takes). The
  same good through an own route costs at least the exchange fee; the price
  post of §91 is a paid investment and is left out of that rule.
* **One-off flights** („Versorgungsflug“) carry goods between own worlds
  and can be called back: the flight turns and needs as long as it has
  flown. Pirates hit routes only, because they know them [V].
* **Automatic supply.** A minimum stock per raw resource
  (`trade.minimum_low/mid/high`); every `trade.auto_check_ms` a world below
  it gets a flight from the own world with the largest surplus, and
  `trade.auto_loss_permille` shrinks on the way. The stock of the realm
  (§58, level 5 of Kogitator-Doktrin) is research, B8.
* **Consumers.** A fleet registers as a consumer of fuel cells
  (`trade::register`, place, need per tick); a route can feed it;
  `trade::supplied` tells B2 whether it is supplied. Unsupplied, fuel costs
  `trade.unsupplied_fuel_markup_percent` more (B2 applies it).
* **Bots.** The trader opens a route to the nearest foreign market and
  trades at the Börse, the warlord and trader escort or build freighters,
  the builder sets a minimum stock (`polis-sim/src/trade_bot.rs`).
  The miner does not trade: it keeps its Adamant for mining Ordal **[V]**
  (2026-12-13). With the trade bots in the run, `sim:richtquarz-concentration`
  turned out to swing with the seed alone (see
  [Testing](/architecture/testing.md)).

# Money of the Hanse **[V]** (#154)

`polis_core::trade::money`, numbers `trade.credit_*` and `trade.future_*`.

* **Letter of credit (Akkreditiv).** At most one per realm, up to
  `trade.credit_max` Adamant and only what the store of the world holds.
  It is paid back in `trade.credit_instalments` instalments every
  `trade.credit_period_ms`, taken by themselves from the store of that
  world: the part of the sum plus the interest on what is still owed. The
  interest is fixed when the letter is given: `trade.credit_interest_permille`,
  plus `trade.credit_missed_permille` for every instalment the realm missed
  before (its standing with the Hanse), plus `trade.credit_mood_permille`
  when the mean mood of its worlds is under `trade.credit_mood_low` (the
  mood of `houses::mood`, the same everywhere until politics B4 leads it).
  The Hanse lends, never a player, so accounts cannot lend to each other.
* **Missed instalment and embargo.** The Hanse takes what lies there; the
  rest is overdue plus `trade.credit_penalty_permille`. While anything is
  overdue the realm is under embargo: exchange, offers and taking offers
  at the Börse, futures and new routes to foreign markets are refused, and
  a running route to a foreign market sells nothing and carries its cargo
  home. „Tilgen“ pays the overdue part first; when it is paid the embargo
  ends. Instalments and deliveries are no events, like trips
  (`money::next_due`).
* **Futures on Richtquarz (Termingeschäft).** A seller offers units for
  delivery after `trade.future_term_ms` and sets
  `trade.future_margin_permille` of their value aside in Adamant; a buyer
  takes the offer at `ordal::spot_price` of that moment and pays at once
  (the Hanse holds it). At the delivery `ordal::transfer` moves all or
  nothing: delivered, the seller gets price and margin; not delivered, the
  buyer gets the price back and the margin goes to the Hanse, not to the
  buyer, so that no account moves Adamant to another by failing on
  purpose. An offer nobody takes runs out after `trade.offer_ms`.
* **Herold.** When the holder of Ordal is seller or buyer when the deal is
  made, the Herold names it to every player (a notice and the window)
  until it is delivered.
* Window `hanse` („Geld der Hanse“, menu „Handel und Gilde“,
  `server/src/game/windows/trade_money.rs`): the letter with its next
  instalment, a warning when the store will not cover it, the overdue part
  and the embargo; the price of the day, offers, own deals and what the
  Herold names. Notices: the embargo (urgent, with „Überfälliges zahlen“),
  a seller who lacks Richtquarz for a sold future, and the Herold.

# Markets, rights, posts and commissions after §91 **[V]**

`polis_core::trade::hanse` (state `World.trade.hanse`), commands
`TradeCommand::Hanse`, windows `server/src/game/windows/hanse.rs` (sections
of `handel`). Rules of complexity K1–K8 of
[Ideas](/features/v3-study-ideas.md) §91, owner's scope 2026-12-14 [E] (#144).

* **One market per system (K1).** Market memory, toll and saturation are
  keyed by the system. The market seat is the realm with the most worlds in
  the system (ties: the first world); only it sets and gets the toll.
* **Supply first (K3).** A profit route leaves the minimum stock of the
  realm in its world and waits while it would cut into it; `verwalt` shows
  „Versorgung geht vor Gewinn“. A realm with a Nachschub post in a system
  supplies its consumers there.
* **Competitiveness (K4).** One number per seller and good: expertise +
  post + standing. Sellers of one good in one market share it by that
  number; the price factor is share × sellers (at most 1), times the post
  price bonus (`trade.post_price_permille`). Standing is
  `trade.standing_base` less `trade.standing_breach` per broken commission
  plus `trade.post_standing` with an Ansehen post.
* **Expertise (K8).** Every `trade.expertise_per_units` sold of a good
  adds one point, at most `trade.expertise_max`; it stays with the realm,
  not with a person or route.
* **Exclusive rights (K6, K7).** The market seat grants one realm the sole
  right to sell a good in its market for `trade.right_ms`; cargo of others
  turns back unsold (`Trip.barred`, `Leg::Inbound.returned`). Rights in at
  least `trade.monopoly_markets` markets make a monopoly: every foreign
  world in those systems remembers `Cause::Monopoly` once per holder and
  good (mood −`trade.monopoly_unrest`).
* **Trading post (K5).** One per system and realm, costs
  `trade.post_cost_adamant`, one of three effects chosen when built:
  Preis, Ansehen or Nachschub (`trade.post_competitiveness` adds to the
  number in any case).
* **Republic (§91).** A route loading at a republic world pays
  `trade.republic_toll_permille` ‰ of the toll (`routes::republic_toll`);
  a trading post in a market whose seat world is a republic costs
  `trade.republic_post_cost_permille` ‰ (`hanse::post_cost`): the republic
  welcomes merchants. See [Politics](/features/politics.md).
* **Commission routes (K7).** A realm offers a commission (destination,
  good, cargo, `trade.commission_ms`); who takes it opens a route and gets
  `trade.commission_advance_permille` of the cargo value in advance from
  the issuer. A running commission pays no toll; closing it early is a
  breach and lowers standing. Ended commissions are tidied in `settle`.

* **League.** A guild with the doctrine Hanse is a league
  (`polis_core::trade::league`). Its cohesion follows from the state:
  `trade.league_cohesion_base` plus `trade.league_cohesion_per_right` per
  live exclusive right of a member, less `trade.league_cohesion_per_undercut`
  per market and good in which two members or more sell, between 0 and
  `trade.league_cohesion_max`. From `trade.league_share_cohesion` on, a
  member may sell under the exclusive right of another member. Shown in
  the window `gilde` (section LIGA).
* **Trading house (K5).** A realm founds one for `trade.firm_cost_adamant`
  and picks one of three bents (`polis_core::trade::firm`, window
  `handelshaus`); a change waits `trade.firm_lock_ms` and costs nothing.
  Frachtführer: a freighter of an own route carries
  `trade.firm_carrier_permille` of its load (flights and the Börse keep the
  normal load). Kreditgeber: the realm lends letters of credit instead of
  the Hanse, from its capital, at the same interest and terms; the
  instalments and payments go to its capital; the embargo of a missed
  instalment stays the Hanse's (window `hanse`, „Bei … leihen“). Kunsthandwerk: made goods earn `trade.firm_craft_permille` on
  own routes (owner's choice 2026-12-16 [E]).

# Windows and notices **[V]**

* `boerse` (Kurs, exchange with the Hanse, offers of others, own offers,
  stock and freighters), `handel` (own routes, new routes from the capital
  to the nearest markets with toll, good, expected Adamant per day and
  risk, tolls of own markets, freighters), `route:<n>` (from, to, last trip,
  who plunders, escort, detour, insurance, close), `nachschub:<key>` (a
  consumer and its supply route) and `verwalt` (what runs by itself, the
  minimum stock). Texts are made on the server
  (`server/src/game/windows/trade.rs`).
* Notices: a plundered route („<Route> wird geplündert“ with a patron,
  „Piraten plündern <Ware> nach <Ziel>“ without), a flight on its way (an
  info that opens in place with from, to, arrival, cargo and „Zurückrufen“)
  and a consumer that runs dry within `trade.supply_warn_ms`.
* Shell: a notice has `details` and `actions` that open in place; a button
  outside a window names its window with `data-w`; the title of a row opens
  its window; while the sheet is open the band line shows only „Lage“.

# On the map **[V]**

* Trade adds three kinds of marks with one line in `polis_core::chart::MARKS`
  (`polis_core::trade::marks`), each in the galaxy of its start, as deep as
  the systems: `piraten:piraten-<n>` for every pirate area (seen by all, a
  red glow over its radius; the nest to click sits half the radius east of
  the centre, so it is no system's double; own when the viewer is its
  patron), `konvoi:route-<n>` and `konvoi:flight-<n>` for the own convoys
  where they fly now (out, home, or turned back after „Zurückrufen“; a
  recalled flight keeps the destination it gave up in `abandoned`), and
  `strom:strom-<n>` for the flow of goods of an own route, halfway along
  it. Their size is `trade.mark_radius`.
* The window `auswahl` gets one part from trade
  (`server/src/game/windows/trade_map.rs`, one line in `SELECTION_PARTS`):
  a pirate area names its patron and pressure, every own route it
  threatens („Bedroht <Route>“ with the loss now), the escort with the loss
  before and after, the detour, the fighters it takes to clear the nest
  (`trade.raid_fighters_low`/`_high`, strong from
  `trade.raid_strong_permille`) and that influence does not help here; a
  convoy its cargo, way and time; a flow its load per trip and per day. The
  actions (`geleit`, `umlegen`, `zurueckrufen`) are answered by the windows
  of trade under the key `auswahl`; trade answers nothing else there.
* Kartenfilter (scenario kartenfilter): „Handelsrouten und Konvois“,
  „Rohstoffströme“ (off at first) and „Piratengebiete“, registered in
  `server/resources/js/windows/Handel.tsx` (`tradeFilters`); the preset
  „Handel“ shows all three, „Krieg“ and „Reich“ the pirate areas.

# Couplings and their tests

* Trade × worlds: routes and flights take from and put into the store of
  a world, capped by its store (`polis-core` tests, `server/tests/trade.rs`).
* Trade × fleets (B2): consumers and letters of marque (patron of an area).
* Trade × politics (§91): the form of rule of a world lowers the toll of
  its routes and the price of a post in its market (`trade/republic_tests.rs`,
  e2e „Eine Republik handelt besser“, scenario `republik-handel`).
* Trade × gates (B7): futures on Richtquarz use `ordal::spot_price` and
  `ordal::transfer` (`polis-core` tests in `trade/tests/money.rs`).
* Trade × houses and politics (B5, B4): the interest of a letter reads the
  mood through `houses::mood`.
* Trade × influence (#220, Z02, Z07): every own route to a world is a
  corridor of lane `Trade` between its two systems, derived from the routes
  (nothing stored); it is plundered while its way crosses a pirate area
  that takes a share and escorted while the route has an escort. An escort
  or a raided nest lifts the influence along the route. An escorted route
  shows no plunder notice (Z04); an escort changes no relation (Z03).
  e2e `zusammenspiel-handel.spec.ts` (Z01–Z07, scenario `geleit-und-nest`).
* Trade × simulation (#443, G14): KPI `trade-loop-sink` („Handelsschleifen
  zahlen sich nicht aus“) with a loop bot outside the normal strategies;
  polis-core tests `trade/tests/loops.rs`.

# Open **[U]**

* Not built yet: the right of salvage (the battles of B2 are in, the
  salvage ships are missing), customs and papers of §36.
* Whether a realm as Kreditgeber may set its own interest, and whether a
  missed instalment to a realm should start the embargo of the Hanse.
* The seizure of the next convoy after a missed instalment and the pause
  of a letter in the vacation mode: the game knows no online state yet,
  and gap L3 forbids taking an asset while a player is offline.
* The cut of the raids by own influence nearby; the window says influence
  does not help yet.
* Tiredness after a raid belongs to the fleet, not the ships: new ships
  delivered into a tired home fleet wait too (#820).
* Regard between realms has no effect beyond the windows; route sales do
  not move the Börse Kurs.
* Routes as lines on the map: the renderer draws only round marks; a route
  shows as its convoy and its flow halfway.
* Whether one-off flights may be intercepted too, and how pirate pressure
  grows with traffic.
* Every number is a first guess; the simulation sets them.
* The scenario zeitleiste (Gildenabgabe) goes to B6.
