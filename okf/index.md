---
okf_version: "0.3"
title: Nova Polis
description: Decisions, architecture, features, design system and update log of the space strategy game Nova Polis and its V3 study. Use it for any question on how the game is built or why.
license: LicenseRef-UNLICENSED
---

# Overview

* [Overview and legend](/overview.md) - what nova-polis is, where it came from, legend of the markers (E/V/U)
* [Open points](/open-points.md) - what the owner still decides or checks
* [Working rules of nova-polis](/ops/working-rules.md) - How the study and the OKF are changed - language, markers, checks before a commit, publishing, tests per rule and coupling.
* [Acceptance of a requirement](/ops/acceptance.md) - When a requirement counts as done - an Opus reviewer accepts it as a whole against the study, in its GitHub issue, every night; tests alone do not close it.
* [How the work on Nova Polis is organised](/ops/way-of-working.md) - main task and new requirements, work loop, models, mutation run, conflict hotspots, nightly review, weekly pattern analysis, dependency updates, admin port, cost of permanent mechanics

# The game Nova Polis

* [System architecture](/architecture/system.md) - the crates, determinism, Laravel for Rust as the shell, Postgres, realtime, HA from 10 to 2,000 players, hosting
* [Two surfaces, two ports](/architecture/surfaces.md) - players' port and the administration's port (admin, game master) behind two subdomains; the admin panel with overview, Protokoll and accounts; setup behind NPM Plus
* [Every number in the admin panel](/architecture/config.md) - the registry of all numbers, live changes from now on, audit with before and after, no magic numbers
* [Round end, Runden-Rewind and game time](/architecture/round-and-clock.md) - what is taken over from nova-imperium
* [The first vertical slice](/architecture/first-slice.md) - game clock, home world with ore per tick, building a mine, numbers live, the log, Postgres and the websocket push
* [Trade, convoys, pirates and supply](/features/trade-convoys-pirates.md) - Börse, routes with tolls and price memory, flights, pirate areas, escort, detour, insurance, automatic supply, consumers
* [Scouting, espionage, star charts and traces](/features/intel.md) - probes, reports that age, Abwehr, star charts, the trace map
* [Jump gates, Ordal and Richtquarz](/features/gates-ordal.md) - inner gates, bridges and exits, wear and upkeep, guilds of navigators, drift and conjunctions; Ordal with mining, unrest, uprising and the Richtquarz trade with the guild
* [Universe and worlds](/features/universe-worlds.md) - galaxies, systems and worlds with owners, fog of the unknown; goods, store, facilities, workshops and energy per world; ticks in stretches
* [Ground war](/features/ground-war.md) - troops from a construction kit, landing, field of hexes, turns, tactics, battle in rounds, the fortress that takes a world
* [Politics](/features/politics.md) - mood of each world from base, seat of the ruler, fit of the form of rule and fading memories; laws, council, demands, uprisings and sectors
* [Missions and guilds](/features/missions-guilds.md) - missions with steps, waits and a free safe choice, the inventory, guilds with doctrine, rules, fee, calls for help
* [Research, Astronomie, the Dyson swarm and the stages](/features/research-astronomy.md) - the tree with goals, the levels of Astronomie and the fog, monuments, astrophages, stages, eras, star date, the next good step
* [Houses, succession and the split of a realm](/features/houses-succession.md) - five houses led by the game, envoys, the ruler who dies, will and regency, the danger of a dispute and the split
* [Influence along corridors](/features/influence.md) - influence flows along corridors, beacons, shares per system, control, say, contested, preview of every decision
* [The power from outside](/features/power-from-outside.md) - late in the round it rolls in from beyond the border of the known and grows with every fallen world; a target on the map
* [Fleets, battle and ship building](/features/fleets-battle.md) - designs and their development, shipyards, fleets with stance and commander, defence ring, flights, battles in rounds, forecast
* [Monuments on the map](/features/monuments.md) - a Dyson swarm is a target at its star and says who built it and where its energy goes; release to guild and friends, sale of shares
* [Friends](/features/friends.md) - two realms name each other in „Soziales“; friends can get the energy of a swarm
* [Prices of standing mechanics](/features/pricing.md) - base × inflation index × realm factor, never below the base; measurement, smoothing, bounds, game-master knobs, the admin page „Preise“
* [Multiple accounts](/features/account-watch.md) - switch, salted address hashes, contacts, hourly sweep, cases in „Mehrfachkonten“, no automatic suspension; scheduler, salt and proxy for the operator
* [The map](/architecture/map.md) - React and WebGL2: seamless zoom, hand camera, hit test, rule D26, handles for the tests, fog, registers for marks and the window auswahl
* [The shell of the game](/architecture/shell.md) - menu, windows, the band „Braucht dich“, the handles data-n/data-a and the registers a system joins with its own file
* [Building the whole V3 study](/architecture/build-plan.md) - which system builds which scenarios, in which phase and thread
* [Accounts, login and the second factor](/architecture/accounts.md) - email and password, invitations by mail, self sign-up behind a switch, reset, the second factor of admins and game masters, rate limits, audit
* [Realtime](/architecture/realtime.md) - Sockudo as the websocket server of production, checked and wired; Reverb for local development
* [Load and high availability](/architecture/ha.md) - command log, snapshots every N events, world leader with lease and failover, the load run with 2,000 players and its measured values
* [Requirements](/requirements/index.md) - every requirement of the study and every function discussed with the owner as one file, by system, with its issue; generated
* [Tests first](/architecture/testing.md) - e2e tests and simulation written red, the red list, the study scenarios as acceptance tests, the KPIs
* [Code checks of the game](/ops/code-checks.md) - clippy, mutation tests, coverage floor, cargo-deny, ratchets, architecture tests
* [Dependency updates](/ops/dependency-updates.md) - Renovate patch and minor updates merge by themselves through the merge queue, grouped once a week; majors by hand

# Concept and study of V3

* [The first hours](/features/v3-first-hours.md) - the owner's ideas on leading a player in: research opens coordinates, space flight, messages and the guild in turn, the interface grows; stages of the study [V]
* [Politics, peoples and vassals](/features/v3-politics.md) - the owner's ideas on succession, democratisation, tyranny, native species and vassals; collected, not yet designed
* [The long game](/features/v3-long-game.md) - proposal [V]: how the ideas of the study become one game - six epochs, four threads, careers, sectors, battles on the map, time scale
* [V3 overall concept](/features/v3-concept.md) - proposal [V] of 2026-12-06: one map, one court, one ledger; ten rules, the layers of the interface, the hand-over to the design study and the requirements
* [V3 guiding concepts](/features/v3-principles.md) - the short list of central concepts [V] of 2026-12-06: show, don't tell, zoom levels, and the other rules every feature is checked against.
* [Reference games for V3](/features/v3-reference-games.md) - research: what Homeworld, Stellaris, Heroes of Might and Magic, Crusader Kings 3, Silk & Silver, Dwarf Fortress, RimWorld, Civilization and others teach
* [Progressive disclosure](/features/v3-progressive-disclosure.md) - stage and focus: Glance, Manage, Master, triggers, the concept budget, nothing harmful hidden
* [Advisors and court](/features/v3-advisors-court.md) - the Rat with five seats, the delegation ladder, characters, schemes with a shown chance
* [The ledger](/features/v3-systemic-interplay.md) - one record of facts that all systems write and rules read, the event director, „Warum?“, the coupling matrix
* [Interplay matrix of v3](/features/v3-interplay-matrix.md) - which system acts on which on the study, each coupling with an integration test, the gaps and the conclusions
* [State of the v3 interface study](/features/v3-study-status.md) - hand-over of 2026-12-09: live version, where sources and tests are kept, last measured values, open findings, next steps
* [Design system of v3](/features/v3-design-system.md) - entry page: structure, sources, rules D1 to D25 each with a deterministic test, the places found on the study
* [Design tokens of v3](/design/tokens.md) - DTCG 2025.10 format, tiers, values and contrast, how they reach the code
* [Component inventory of v3](/design/inventory.md) - Atomic Design levels, one page per component, measured inventory of the study
* [Components of v3](/design/components/) - one page per component, by Atomic Design level
* [Justified exceptions to the v3 design rules](/design/exceptions.md) - Every place where a design rule of v3 does not apply, why, and how the measure skips it.
* [Evaluation of the v3 study against the design system](/design/evaluation.md) - tooling (automatable or manual), measured findings per rule on desktop, tablet and phone, findings from the screenshots, conclusions
* [Click paths of the v3 study](/design/click-paths.md) - how scenario clicks are counted, fixes of 2026-12-10, gaps left, questions to the owner
* [UX checks of the game](/design/ux-checks.md) - click limit, decision readiness, design rules, accessibility, overview questions, speed and zoom as e2e tests and ratchets
* [Economy and trade in v3](/features/v3-economy-hansa.md) - three depths of trade, price memory, convoys, couplings, the loops to close
* [Fleets and commanders](/features/v3-fleets-commanders.md) - three levels of command, the commander, supply
* [Classic and modern](/features/v3-mode-switch.md) - rule set per round, interface per player, list form, presets, what carries over
* [Lexicanum for V3](/features/v3-lexicanum-concept.md) - three layers, article types generated from data, stubs, coverage tests
* [V3 gaps](/features/v3-gaps.md) - missing concepts, holes in the logic and useful additions, each with a recommendation
* [Ideas of the interface study V3](/features/v3-study-ideas.md) - what the owner asked for on 2026-12-05: macropolis and pit, star types, black holes, Dyson sphere and astrophage, missions, inventory, experience; proposals of the study [V]
