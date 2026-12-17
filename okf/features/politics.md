---
type: Specification
title: Politics - mood, forms of rule, laws, council, sectors
description: How the game models the mood of each world, its form of rule, traits and memories, the seat of the ruler, and (in later steps) laws and their flood, the council of advisors, demands, uprisings and sectors (issue #115, build plan B4).
tags: [game, politics, mood, laws, council, sectors]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T15:00:00Z" }
sources:
  - { id: nova-polis-115, resource: "https://github.com/nova-imperium-game/nova-polis/issues/115" }
  - { id: nova-polis-144, resource: "https://github.com/nova-imperium-game/nova-polis/issues/144" }
---

# Decisions of the owner

* **[E]** Build the whole V3 study and everything worked out in the OKF;
  Claude decides the details and marks them [V] (owner, 2026-12-12, #115).
* **[E]** Everything that is enacted counts for the flood of laws, the
  administrative laws included (owner, 2026-12-12).
* The owner's ideas are in [Politics, peoples and vassals](/features/v3-politics.md),
  [Advisors and court](/features/v3-advisors-court.md) and sections 15, 26,
  47, 48, 54, 55, 85 to 88 of [Ideas of the study](/features/v3-study-ideas.md).

# Mood **[V]**

* `polis_core::politics` owns the mood. `World.politics` holds per world a
  `Polity` (form of rule, traits, memories) and per realm the seat of the
  ruler. A world not listed lives under a governor, without traits.
* The mood is a sum of visible reasons (`politics::reasons`), clamped to
  0..`politics.mood_max`: the base `politics.base_mood`; on the seat world
  `politics.seat_bonus` (§85), on every other world the fit of its form to
  the form of the seat world (`politics.fit_<world>_<seat>`, the table of
  §87 taken as absolute values); and every memory.
* A memory has a cause, a weight and a time. It weighs its weight times the
  traits of its holder (`politics.trait_<trait>` in ‰, multiplied, the
  factors of §87) and shrinks evenly to nothing over
  `politics.memory_fade_weeks` weeks. A week of politics is
  `politics.week_ms` of game time, one game day by default, so that the
  study's weeks become days of a round of 30 days.
* Other systems read with `politics::mood` and move a mood only with
  `politics::remember` (a new memory, never a set value), inside their own
  commands, so that it stays in the command log. Houses and influence (B5)
  use the causes `Heeded` and `Contested`.

# Laws and their flood **[V]**

* Nine laws (`politics::Law`): taxes, conscription, trade, rights of
  peoples, the republic (§91, see below), and four administrative laws (promethium to shipyards, wake on
  attack, build by focus, quiet salvage). Each has options; the first is
  in force at the start. A law's mood effect is
  `politics.law_<law>_mood` per step away from the start option, on every
  world of the realm.
* Every enactment counts, a repeal too (owner). The temper of the seat
  form (`politics.flood_<form>_*`: free laws, cost step, rise, window in
  weeks, repeal weight) gives the cost of the next law: the n-th law beyond
  the free ones costs `step + rise × i` summed. The cost lowers the
  loyalty of every advisor and, under an estates council, the mood of
  every estates world. Estates block a law that touches their rights while
  their mood is below `politics.estates_block_mood`.
* Not modelled yet: the people's form turning sour only above five laws in
  12 weeks, and a separate reaction of each world form to each law.

# Seat and form of rule **[V]**

* Moving the seat costs `politics.seat_cost_*` from the old seat world and
  locks it for `politics.seat_lock_weeks`. An occupied seat world gets the
  bonus negated.
* Changing the form of a world leaves a memory `politics.form_change_mood`.

# Republic and feast (§91) **[V]**

* **[E]** The republic is both a form of rule of one world and a law of the
  whole realm (owner, 2026-12-14, #144).
* `Form::Republic` („Republik“, code `rep`) is a fifth form beside the four.
  Its fit to the form of the seat is `politics.fit_republic_<seat>` and
  `politics.fit_<form>_republic`; under a republic seat the flood follows
  `politics.flood_republic_*` (two free laws, then 3, 4, 5, … in 10 weeks).
  Its load in a sector is that of an ordinary world.
* On a republic world the houses the realm met vote with their standing
  (`polis_core::republic`); the house with the most votes names the governor,
  on a tie the house met first. A brood without a court (Skarr) does not
  vote. Without a voting house the citizens elect with their mood. The
  election is read from the world as it stands, so it shows the votes of the
  moment, not a stored result.
* The law `Law::Republic` („Republik“: Erbfolge, Wahl der Häuser, code
  `republik`) guarded by the herald: when the ruler dies, the houses elect
  the heir instead of the will. Veyr and Thal vote for the merchant (nephew),
  Askar and Nekh-Amun for the general (daughter); on a tie the merchant
  follows. A will is refused while the law holds, and the succession is not
  open (no `houses.danger_open`). The law counts for the flood like every
  law; `politics.law_republic_mood` per step on every world.
* A feast (measure „Fest“, existing since B4) on a republic world gives
  `politics.republic_feast_share` ‰ of `politics.feast_mood`. The window
  Welten shows the running feast: „Fest: Stimmung +N, klingt ab in …“; it
  fades with every memory over `politics.memory_fade_weeks`.
* A republic world trades better: its routes pay
  `trade.republic_toll_permille` ‰ of the toll, a trading post in its
  market costs `trade.republic_post_cost_permille` ‰ (see
  [Trade](/features/trade-convoys-pirates.md); decided by Claude on the
  owner's word to decide on what exists, 2026-12-16).

# Council **[V]**

* Five seats (treasurer, marshal, spymaster, astronomer, herald), drawn at
  the founding with traits and `politics.loyalty_start`. Loyalty recovers
  `politics.loyalty_recovery` per week; following a proposal adds
  `loyalty_followed`, deferring takes `loyalty_ignored`, and after
  `ignored_limit` deferrals the advisor is offended.
* Loyalty below `loyalty_output` costs `output_malus` ‰ of the own area,
  below `loyalty_block` it blocks its laws (`sabotage_malus` ‰), below
  `loyalty_leave` the advisor leaves, or rebels when ambitious, proud or
  vain. Under tyranny advisors do not sabotage but may still leave.
* Proposals come from the state of the realm (cathedral, vault, feast,
  garrison, estates). Following a building proposal raises the facility
  through the economy (`Command::Raise`), the coupling to A1.
* `output_share` is computed, but the economy does not apply it yet.

# Demands and uprisings **[V]**

* Below `politics.demand_mood` a world raises a demand with a deadline of
  `demand_weeks`. Answers: allow a people's rule, set up estates, put down.
  An unanswered demand becomes an uprising when the mood is below
  `uprising_mood`, otherwise it is refused (memory) and the world calms
  down for a while.
* An uprising has a strength (`uprising_base` + `uprising_per_point` per
  point below the limit). At each deadline it loots `uprising_loot` ‰ of
  the stock, grows by `uprising_growth`, and its neighbour hears of it.
  Answers: put down (garrison against strength), ask the guild
  (`guild_fee`), alone.
* Measures per world: feast, tax gift (envy of the others), garrison.
* Deadlines are settled in `World::advance` (`orders::settle`), so a
  replay gives the same result.

# Sectors **[V]**

* A sector bundles worlds under a governor with a focus (mining, shipyard,
  research, trade, fortress) and an optional free hand: then the governor
  settles demands and reports only the outcome. Load per world
  (`load_world`, `load_people`, `load_tyranny`, `load_unruly`) against what
  the governor carries (`carry_person`, `carry_talent`); an overload costs
  `overload_malus` ‰ and `overload_mood`. `load_scale` units are one shown
  point.
* Hundreds of worlds (Kat/L-16, #19): giving a sector's governor a free hand
  settles at once the open demands of that sector's worlds only, as
  „Delegieren“ does (mood `governor_settle_mood`, then calm for
  `demand_weeks`); a demand that reaches its deadline in a free-hand sector is
  settled by the governor and becomes no uprising. Uprisings stay with the
  ruler.
* „Sektoren“ names at most `politics.bundle_names` worlds per sector and of
  the worlds without a sector, then „und N weitere“.

# Load **[V]**

* `World.politics` is shared between clones of a world (`politics::Shared`)
  and copied only when a command changes it, and the first council of a
  realm is drawn from its founding when first read (`Realm.undrawn`). The
  world is cloned for every read and every command and written as a
  snapshot under the round lock, so 2,000 idle realms must not cost time
  there ([Load and high availability](/architecture/ha.md)).

# Windows and seeds **[V]**

* Windows `politik` (tabs Lage, Gesetze, Welten, Berater, Sektoren; the
  tabs Thronfolge and Häuser belong to B5), `gz:<law>`, `gz:flut`, `rat`,
  `rat:<office>`, `reich`, `reich:meldungen`, `reich:sektoren`,
  `forderung:<world>`, `aufstand:<world>`, the sortable table `tabellen`.
* `tabellen` is sent one page at a time (#19): `a=seite:<n>[:<column>:auf|ab]`,
  n from 1, a page past the end shows the last one, a malformed argument or
  unknown column opens nothing; sorted on the server (ties by name); page size
  `politics.table_page_rows` (default 100); `page`, `pages`, `page_rows`,
  `total`, `sums` (sums and the whole-number mean over all worlds) and
  `sort`; a column „Sektor“. Seed `hunderte-welten`: 300 worlds, 6 free-hand
  sectors, four exceptions. KPIs `sim:sector-tick` (real time) and
  `sim:sector-exceptions`.
* Seeds in `server/seeds/politics.json` for the twelve scenarios of B4 and
  `fest` (§91); `republik-welt` and `republik-reich` are seeded with the
  houses of the study in `server/src/game/seeds/houses.rs`.
  `schieber-liste` and `schieber-handy` stay red: they need the fleet
  warning of B2.

# Simulation **[V]**

* Builder bots pass laws and hold feasts, diplomat bots follow or appoint
  the council; every bot answers a demand or uprising first.
* `sim:uprisings` counts uprisings that break out; met when the mean per
  round lies in `per_round_min..per_round_max` and at most
  `zero_rounds_max` ‰ of the rounds have none.

# Open **[U]**

* All numbers are first guesses; the simulation sets them.
* `sim:uprisings` stays red: bots hold only their seat world (seat bonus),
  so no demand arises. It needs more worlds per realm (colonies, fleets)
  and balance in phase C.
