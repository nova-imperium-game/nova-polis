---
type: Specification
title: Fleets, battle and ship building
description: What is built of the fleets (build plan B2) - designs and their development, the shipyard of a world, fleets with stance, priority and commander, supply, the defence ring, flights, battles in rounds, plunder, reports and the forecast; windows, notices, seeds and bots (issue #114).
tags: [game, fleets, battle, shipyard, designs, defence]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T15:20:00Z" }
---

# Decision of the owner

* **[E]** Build the whole V3 study and everything worked out in the OKF;
  Claude decides the details and marks them [V] (owner, 2026-12-12, #114).
  The ideas are sections 8, 9, 14, 17, 18, 29, 33, 44, 50, 65, 77 and 90 of
  [Ideas of the interface study V3](/features/v3-study-ideas.md) and
  [Fleets and commanders](/features/v3-fleets-commanders.md).

# Designs and the shipyard **[V]**

* Five hulls after the study (Abfangjäger, Fregatte, Jagdkreuzer,
  Kathedralschiff, Mutterschiff), each with a size, a structure, a price,
  slots, a speed and a build time; eight parts (Blaster, Lichtlanze,
  Raketenwerfer, Flak, Schildgenerator, Panzerplatte, Triebwerk, Flügel).
  A part's damage, shield, armour and price grow with the size of the hull.
  Engines and wings add speed in ‰, every part beyond the slots costs
  speed, never below a floor. All numbers: section `fleets` of
  `params.toml` (`polis_core::fleets::design`).
* The standard design of every hull is free and always buildable
  (section 50). A changed design starts as a draft from the standard,
  changes part by part, and is developed for a price and a time that grow
  with every changed part; until then the yards build the old one. A
  design without an engine is refused. Experience lines of section 50 and
  the free placement of parts of section 44 are not modelled **[U]**.
* The yard of a world is an order of template and number (section 65), not
  the kit: the tab „Schiffsbau“ of a world (`world:<handle>:werft`). Orders
  of a world run one after the other; finished ships join the idle home
  fleet of that world („Heimatflotte <Welt>“), made when there is none.

# Fleets **[V]**

* A fleet has a stance (Halten, Geleit, Raubzug, Belagern; the first two
  defend the world they stand at), a target priority (Jäger, Große, Türme
  zuerst), an optional commander and a task (idle, flight, battle).
* The commander (section 77, [Fleets and commanders](/features/v3-fleets-commanders.md))
  has a doctrine (vorsichtig: retreat at 30 % losses; ausgewogen: 50 %;
  kühn: only on order), a character, a level, renown (+ per battle fought
  to its end) and a ledger of facts; loyalty is the base plus the weighted
  facts, 0 to 100. Without a commander the Marschall leads by the balanced
  doctrine. Skills at a level-up, death and plots are open **[U]**.
* Supply: a fleet is supplied within `fleets.supply_range` of an own world
  (the one it stands at first). B1 builds the register of supply in
  `polis_core::trade`; the fleets then register there **[U]**. What the lack
  of supply costs is shown, not yet charged **[U]**.

# Flights and battles **[V]**

* A whole fleet flies; the time is the distance of the systems over the
  speed of its slowest ship (never below `fleets.flight_min_ms`), the fuel
  is Promethium per size and distance, paid at the start from the world it
  stands at, else its home. An attack can be recalled: it flies back as long
  as it flew.
* Ships, rings and arrivals follow from the time like production: when the
  world is advanced, the yards deliver and rings grow up to each moment, then
  the next arrival or battle round happens, in order of time. Advancing at
  once or in steps gives the same world (a test).
* A battle begins when an attack arrives; the owner's holding and escorting
  fleets and the ring defend. Both sides fire at once each round
  (`fleets.battle_round_ms`): shields take the first hits, the structure
  the rest, damage below a whole ship stays as wear. The priority sends the
  fire to its class first with a bonus (`fleets.focus_bonus`). After a round
  an attacking fleet whose losses reach its doctrine retreats. The battle
  ends when the attackers are gone (held), the defence is broken (won: the
  attacker takes `fleets.plunder` of the raw stock home) or after
  `fleets.battle_rounds` rounds (undecided). A second fleet of the same
  attacker joins a running battle.
* Lost lances stay lost until the next level of the ring is built.
* Both sides get a report (kept up to `fleets.reports_kept`), the attacker a
  sighting of what defended. The attack window plays the battle against the
  last sighting as a forecast.
* Every idle holding or escorting fleet at the place defends it, whoever
  owns it: the owner's and those of its guests. A fleet that is sent to
  station where a battle runs joins its defence (reinforcement). All
  players of the defence get the report.

# Orders per round **[V]**

* A player with a fleet in a battle gives one order sheet
  (`FleetCommand::OrderBattle`); it holds from the coming round until a new
  sheet comes, as in the study („Befehle je Runde“). The sheet has:
  * the rule: retreat by the doctrine, or „auf Gedeih und Verderb“ (no
    retreat);
  * the position: in the line, forward (`fleets.order_forward_damage` more
    damage, `fleets.order_forward_exposure` more hits taken) or back
    (`fleets.order_back_damage` less damage, `fleets.order_back_cover`
    fewer hits taken);
  * the priority (jäger, großkampfschiffe, türme zuerst);
  * the energy: balanced, on the weapons (`fleets.order_weapons_damage`
    more damage, shields at `fleets.order_weapons_shield`) or on the
    shields (`fleets.order_shields_damage` less damage, shields at
    `fleets.order_shields_shield`).
* Hits taken are modelled as weaker shields and structure of the group.
* The priority of a side is the sheet of its leader (the attacker, the owner
  of the world), else of any player of the side, else the priority of the
  leader's fleets, else of the first fleet of the side.
* The cutting beam is shown, but needs an item on board (with B6) **[U]**.
  Squadron traits, sides of approach and the 3D view stay open **[U]**.

# Map and battle window **[V]**

* Marks (`polis_core::fleets::marks`, register `chart::MARKS`): the ring
  of every own world (`dring:<g:s:p>`, beside its world on the orbit,
  `fleets.ring_mark_turn`) and every battle in a known system
  (`battle:<g:s:p>`, at every level, `fleets.battle_mark_offset` beside its
  star).
* Parts of the window `auswahl` (`server/src/game/windows/battle.rs`,
  register `SELECTION_PARTS`): the ring with level, defence, lances, the
  price of the next level and „Verteidigung ausbauen“; the battle with
  place, round, sides („Kaltmark greift an. Gorrim und du verteidigen.“),
  state and „Schlacht ansehen“.
* The window `schlacht:<id>` with the tabs „Lage“ (sides, fleets, next
  round) and „Befehl“ (`schlacht:<id>:befehl`: from which round, what the
  enemy does now, the consequence, the order sheet and „Befehl geben“).

# Windows, notices, seeds, bots **[V]**

* Windows (`server/src/game/windows/fleets.rs`): `werft` and `werft:<id>`
  (the kit: changes against the standard, consequences, parts, development),
  `flotten`, `ziele` (known foreign worlds with „Angreifen“ `z45att` and
  „Belagern“ `zlbel`), `angriff:<g:s:p>` (own fleets with ships, flight
  time, fuel and forecast; what the last report says), `abwehr:<handle>`
  (the attack, the defence today, ring and ships with build time against the
  arrival: „rechtzeitig“ or „zu spät“).
* Band: „Feindflotte greift <Welt> an“ as an urgent decision until the
  arrival; reports of battles and developed designs under „Berichte“.
* Seeds (`server/seeds/fleets.json`): the realm of the study with
  Heimatflotte Aurelia (Ysolde Karn) and Wachgeschwader Kestrel (Varek
  Sunde), the draft Stachelschwein, Haus Kaltmark on 1:29:7 with ring and
  guard and a report three hours old; for angriff-abwehren and tagesbeginn
  a fleet of Kaltmark five hours before Nox.
* Seeds of the battle: Gorrim's world Brennstein at 1:31:5 in round 20 of
  a battle against Kaltmark, with the Staffel Aurelia of the realm in the
  defence; Nox is moved to the place of the study, 1:27:9.
* Bots (`crates/polis-sim/src/fleets.rs`): give an order sheet (on the
  weapons) in every battle they fight without one, raise the ring of a world under
  attack, send an idle fleet against a neighbour it outguns, else order one
  ship of a random hull.

# Joint attack **[V]**

* A player opens a joint attack („Verband“) from the window of an attack
  with „Im Verband“ and leads it; the name is „Sturm auf <world>“. Others
  join with idle fleets in the window `verband` („Verbände durchstöbern“);
  the owner of the target cannot join. At most `fleets.union_players_max`
  players and `fleets.union_fleets_max` fleets.
* Each player reports ready; a new fleet takes the ready back. Only the
  leader starts, and only when all are ready. Every fleet pays its own
  Promethium; if one tank does not reach, no fleet leaves.
* All fleets arrive together, at the moment of the slowest, and fight as one
  side: the battle runs under the leader's name with the others as allies
  (`Battle.allies`); each player's orders and doctrine still count for its
  own fleets. The loot of a won battle is split by the ships each player
  brought into it; each part flies home with the player's first fleet. The joint attack ends when its last fleet arrives; the
  leader leaving ends it before.
* A fleet in a joint attack cannot fly alone or go on board.
* The window shows who sends what with attack and share, the own strength,
  the total, the arrival, the target as last seen and a forecast of all
  fleets as one.

# Mother ships **[V]**

* A shipyard that finishes a ship of the hull Mutterschiff puts a mother
  ship into the orbit of its world, with `fleets.mother_salvage` salvage
  ships and `fleets.mother_freighters` freighters.
* Sites: the orbit (waits), the asteroid belt (Adamant), the stream of dark
  matter (Psikristall, from Astronomie `fleets.mother_astronomy_strom`), the
  Aschenkrone (Adamant) and the Schlund (Promethium, both from Astronomie
  `fleets.mother_astronomy_deep`). Every move takes
  `fleets.mother_travel_ms`.
* At a site it delivers every `fleets.mother_delivery_ms` to its world what
  the salvage ships mine (`fleets.mother_rate_<site>` each), as far as the
  freighters carry (`fleets.mother_freighter_load` each). A world that is
  lost gets nothing.
* It builds freighters for `fleets.mother_freighter_price` Adamant of its
  world, nothing else. Idle fleets of its world go on board in the orbit and
  leave there; on board they do not fight.
* The window `mutter` shows each mother ship with place, yield per day,
  hold and one button per site with what it would bring there.

# Letters of marque **[V]**

* A realm issues a letter against one named rival in one pirate area of the
  trade (B1). The letter costs `fleets.marque_price` Adamant of the capital
  and runs `fleets.marque_term_ms`; it can be taken back earlier. A realm
  holds at most `fleets.marque_letters_max` letters at once, one per area
  and rival.
* Only in an area that no other realm holds its hand over (the patron of
  B1), and only against a realm that holds at least
  `fleets.marque_min_size_permille` of the issuer's worlds: the same kind
  of protection a small realm needs against an attack.
* Effect: a route of the rival whose worst area is the letter's area loses,
  after the pirates' share, `fleets.marque_raid_permille` of what is left.
  An escort cuts that by `trade.escort_cut_permille`, a detour avoids it,
  the insurance does not pay for it. The loot goes to the issuer's capital.
* It counts as an act of the issuer, not of the captains: the rival's trip
  names the issuer, and the window `kaperbriefe` shows the rival every
  letter against it with its loot. There is no state of war yet, so the
  act has no further consequence.
* The window `kaperbriefe` lists per pirate area the rival realms whose
  routes lose cargo there, each with a button to issue a letter.

# Free captains **[V]**

* A pool of `fleets.captains_pool` named captains offers itself, each with
  `fleets.captain_frigates` frigates and `fleets.captain_hunters` hunters.
* A realm hires a free captain for one term (`fleets.captain_term_ms`) for
  `fleets.captain_wage` Adamant of its capital. The captain's ships become a
  fleet of the realm at the capital, led by the captain.
* Another realm bids for the next term: each bid lies
  `fleets.captain_bid_step` above the best wage so far. The employer keeps
  the captain by renewing at the best bid; then the bid is gone.
* At the end of the term, and only when the fleet is idle (never in a
  battle, on the way, on board or in a joint attack), the captain goes to
  the bidder, who pays then, and the fleet changes owner where it stands.
  Without a bid, or when the bidder cannot pay, the captain leaves with
  what is left of the ships and offers itself again. A captain whose fleet
  fell has nothing left to offer.
* Cap per realm: `fleets.captains_max` contracts and bids together, so that
  money alone does not decide a war (section 91).
* The window `flotten` shows the cap, one button to hire the next free
  captain, the own captains with their term and a rival's bid, and the
  captains of other realms to bid for.

# Open **[U]**

* Still to build in B2: the siege (with B9), items for fleets and the
  cutting beam (with B6).
* Letters of marque: a state of war that a letter triggers, letters by
  guilds, letters at gate bridges (section 89), standing with the guild.
  Free captains: traits and commanders of captains, houses, the nomads,
  bots that hire them.
* Joint attack: invitations and private lobbies, the limit of delay by late
  fleets, a chat. Mother ships: interceptors on board, the risk at the
  stream, support of a siege, the nomads, salvage of wrecks, bots that use
  them.
* All numbers are first guesses; the simulation sets them.
