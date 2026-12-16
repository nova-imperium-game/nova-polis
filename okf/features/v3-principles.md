---
type: Specification
title: V3 guiding concepts - show, do not tell, zoom levels and the other rules every feature follows
description: The short list of central concepts of v3 in one place - show do not tell, semantic zoom levels, one map one court one ledger, actions on every thing, three depths, the delegation ladder, explainable numbers, form follows function, two switches, one design language - each with its source and the page that works it out.
tags: [v3, design, concept, principles, proposal]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T16:41:09Z" }
---

# V3 guiding concepts

**[E]** (owner, 2026-12-06) The rule shall be „show, don't tell“:
everything that can be read somewhere should be visible on the map at the
zoom level it belongs to. An OKF page shall name the central concepts such
as show don't tell and the zoom levels.

**[V]** This page is the short list. It decides nothing new: every line
points to the page that works the concept out. A new feature is checked
against this list before it is designed in detail. All numbers are example
values.

## 1. The concepts at a glance

| # | Concept | In one sentence | Worked out in |
|---|---|---|---|
| 1 | **Show, don't tell** | What can be read is visible as a thing, in the zoom level it belongs to; text only names | section 2 and 3 below |
| 2 | **Zoom levels** | Each level has its own things and hides the others; zooming is the navigation | section 3 below |
| 3 | **The game zooms out** | The round grows from one world to galaxies, and the view grows with it | [The long game](/features/v3-long-game.md) |
| 4 | **One map, one court, one ledger** | Things live on the map, decisions with persons, causes in one record | [V3 overall concept](/features/v3-concept.md) |
| 5 | **„Was kann ich hier tun?“** | Every thing answers a click with its actions; unavailable ones stay visible with the reason | [Ideas of the study](/features/v3-study-ideas.md), section 27 |
| 6 | **Three depths: Blick, Lenken, Meistern** | Every system works with one tile, with the usual switches, or with all of them | [Progressive disclosure](/features/v3-progressive-disclosure.md) |
| 7 | **The delegation ladder: Rat, Politik, Hand** | Let an advisor do it, set a policy, or do it by hand, without loss when switching | [Advisors and court](/features/v3-advisors-court.md) |
| 8 | **Nothing that hurts is hidden** | What is not opened is summarised, and what can do harm always reaches the player | [V3 overall concept](/features/v3-concept.md), rule 4 |
| 9 | **Every number answers „Warum?“** | A value opens into the facts it is made of | [The ledger](/features/v3-systemic-interplay.md) |
| 10 | **Rules, not scripts** | Systems act on each other through shared facts and shared means, so content can be generated | [The ledger](/features/v3-systemic-interplay.md), [Politics](/features/v3-politics.md), section 6 |
| 11 | **A short list of what needs you** | At most seven lines, ranked by urgency and career; the rest is led by the council | [V3 gaps](/features/v3-gaps.md), G1 and G5 |
| 12 | **The interface grows with the player** | Stages open things when the player meets them; careers grow from what he does | [The first hours](/features/v3-first-hours.md), [The long game](/features/v3-long-game.md), section 4 |
| 13 | **Form follows function** | A thing looks like what it can do: the design of a ship is its model and its behaviour | [Ideas of the study](/features/v3-study-ideas.md), section 29 |
| 14 | **Two switches** | The ruleset (classic or modern) is chosen per round, the interface per player | [Classic and modern](/features/v3-mode-switch.md) |
| 15 | **Phone first for every action** | A tap must do what a click does; every modern feature has a list form | [Classic and modern](/features/v3-mode-switch.md), section 2 |
| 16 | **One design language** | One set of colours, shapes and words; words are part of the design | [Ideas of the study](/features/v3-study-ideas.md), section 25; [V3 gaps](/features/v3-gaps.md), G13 |
| 17 | **Knowledge has an age** | What the player knows about others gets old and shows it | [Ideas of the study](/features/v3-study-ideas.md) |
| 18 | **The world builds, not a menu** | Large shared things come from institutions of the world, such as the guild of navigators | [Ideas of the study](/features/v3-study-ideas.md), section 30 |
| 19 | **Zooming ends at the thing itself** | Zooming in on a thing leads into a close view of it in three dimensions and from there into its window | [Ideas of the study](/features/v3-study-ideas.md), section 32 |
| 20 | **One scale** | The sizes of ships, stations and worlds follow one table in every view | [Ideas of the study](/features/v3-study-ideas.md), section 33 |
| 21 | **The border of the known is the border of the map** | Nothing is drawn beyond the border; research and time push it outwards | [Ideas of the study](/features/v3-study-ideas.md), section 34 |
| 22 | **Travel has a tempo** | Slow inside a system, fast between gates, never instant | [Ideas of the study](/features/v3-study-ideas.md), section 35 |
| 23 | **Knowledge is earned through systems** | What the player knows about foreign traffic follows from his customs policy, his auspex and his patrols, and each has a price | [Ideas of the study](/features/v3-study-ideas.md), section 36 |
| 24 | **What nobody maintains decays** | Shared structures such as gates need upkeep, fall apart without it and remain as wrecks | [Ideas of the study](/features/v3-study-ideas.md), section 37 |
| 25 | **Gates are rare** | A jump gate is expensive and stands only where no anomaly carries the way; between galaxies the stream, a wormhole or a black hole carries | [Ideas of the study](/features/v3-study-ideas.md), section 38 |
| 26 | **A jump costs time** | Charging, a fast passage and cooling down look the same on the map and in the close view | [Ideas of the study](/features/v3-study-ideas.md), section 39 |
| 27 | **Careers are done, not chosen** | Activities bring the player into a career, the guild of navigators included; what he no longer looks after is neglected and decays | [Ideas of the study](/features/v3-study-ideas.md), section 40 |
| 28 | **A base pattern, freely changed** | Things the player designs start from a pattern and can be changed in form and layout; the layout has effects | [Ideas of the study](/features/v3-study-ideas.md), section 44 |
| 29 | **Decisions say what is done** | Every decision names its occasion, the action and the expectation; consequences may surprise, the action never; expensive ones are confirmed in a modal window | [Ideas of the study](/features/v3-study-ideas.md), section 47 |
| 30 | **Delegation has a limit** | The player cuts his realm into sectors himself; a person carries only so much, more with the right traits, and a large sector makes its governor powerful | [Ideas of the study](/features/v3-study-ideas.md), section 48 |
| 31 | **Everything on the map is a thing** | Every element can be clicked, has a card with its actions and opens in the close 3D view, from the card or by scrolling in | [Ideas of the study](/features/v3-study-ideas.md), section 49 |
| 32 | **Staying with a line pays** | The standard is free; a change is developed and gives experience in its line; the player may switch, the old line fades | [Ideas of the study](/features/v3-study-ideas.md), section 50 |
| 33 | **Events unfold, windows do not jump** | What happens in the universe stands in the sheet with cause and consequences; a window opens only when the player asks | [Ideas of the study](/features/v3-study-ideas.md), section 51 |
| 34 | **One number in every place** | A value that one system changes shows the changed value everywhere it is shown, and each place can say what it is made of | [Ideas of the study](/features/v3-study-ideas.md), section 53 |
| 35 | **Persons and situations** | Politics and missions are read as who counts (persons with an attitude made of reasons) and what develops (situations with a course, persons and a stance) | [Ideas of the study](/features/v3-study-ideas.md), section 55 |
| 36 | **Research takes the clicking away** | The larger the realm, the fewer single worlds the player must click; each level of two researches removes one kind of handling, and automation never fails silently | [Ideas of the study](/features/v3-study-ideas.md), section 57 |
| 37 | **What the realm moves is seen on the map** | Tribute, supply and regular deliveries fly as convoys that can be clicked, escorted and intercepted | [Ideas of the study](/features/v3-study-ideas.md), section 58 |
| 38 | **Fixed places, nothing floats over the map** | The sheet at the lower edge says what happens and what needs the player; the dashboard says where the round stands; decisions are taken in the window a line opens | [Ideas of the study](/features/v3-study-ideas.md), section 59 |
| 39 | **One message at a time** | The band at the lower edge shows a single message over the whole width: urgent ones first and alone, otherwise information passes through; the player acknowledges and the next one follows | [Ideas of the study](/features/v3-study-ideas.md), section 60 |
| 40 | **Texts speak from inside the game** | A text gives context and tells the player what they will see or what will happen; notes about the design and labels the action already shows are left out | [Ideas of the study](/features/v3-study-ideas.md), section 62 |
| 41 | **The map is filtered, not crowded** | Every kind of element on the star map can be hidden; the filter folds in and out and explains each switch | [Ideas of the study](/features/v3-study-ideas.md), section 63 |
| 42 | **The map ends where knowledge ends** | Zooming and panning stop at the border of the known | [Ideas of the study](/features/v3-study-ideas.md), section 66 |
| 43 | **Social rules are shown, technical rules are enforced** | A guild sets rules and consequences itself; the game only shows what the guild can see, and members can follow or cheat | [Ideas of the study](/features/v3-study-ideas.md), section 68 |
| 44 | **A system shows up where the player already looks** | What a system wants from the player arrives in the band and is decided at the thing it concerns; a system's own window is for those who set its policy | [Ideas of the study](/features/v3-study-ideas.md), section 69 |

Sources of the owner behind single lines:

* **[E]** (owner, 2026-12-06) Line 5: a click on a system must offer by
  context what can happen; right click for quick actions; the left click
  must work as on a phone.
* **[E]** (owner, 2026-12-05) Line 10: missions and events on planets and
  the court influence each other; a system is wanted that can be
  generated.
* **[E]** (owner, 2026-12-06) Line 13: the assembly of a ship sets its
  properties, and that must be visible in battles.
* **[E]** (owner, 2026-12-06) Line 14: one must be able to switch between
  classic and modern from round to round.
* **[E]** (owner, 2026-12-06) Line 16: everything shall follow one design
  language.
* **[E]** (owner, 2026-12-06) Line 18: new jump gates are built by the
  guild of navigators.

* **[E]** (owner, 2026-12-06) Line 19: one should be able to zoom
  everywhere down into the „windows“; zooming in on a ship shall lead to a
  view like a fleet battle, freely turnable and with a director.
* **[E]** (owner, 2026-12-06) Line 20: the proportions must fit; fighters
  are small compared with capital ships, and a supply fleet is not larger
  than a planet.
* **[E]** (owner, 2026-12-06) Line 21: the border of the known must match
  what is shown; no galaxy is shown beyond it, and it grows with time.
* **[E]** (owner, 2026-12-06) Line 22: slow in the system, fast between
  the jump gates (not instant), then slow again, instead of one
  interpolated speed.
* **[E]** (owner, 2026-12-06) Line 23: systems interlock; a customs policy
  gives more information about the universe and annoys the others or
  raises their costs, no customs is good for the reputation and shows
  less; the rest must be found out by auspex or by military controls.
* **[E]** (owner, 2026-12-06) Line 24: gates need maintenance by the
  guilds that agreed to it, break without it, stand broken in space, and
  their resources may be salvaged.

The other lines are proposals **[V]** of the pages they point to.

## 2. Show, don't tell

**[V]** The rule in four parts:

1. **A state has a shape.** If a window can say it (a route is raided, a
   world is restless, a gate is under construction, a fleet lacks supply),
   the map shows it as a thing, a motion or a colour.
2. **At the level it belongs to.** A state appears where its thing is
   large enough to be recognised, and gives way to a simpler sign further
   out. Nothing is shown at a level where it would only be noise.
3. **Text names, it does not report.** A label carries the name of the
   thing. Numbers and sentences belong on the card of the thing, one
   click away.
4. **The picture and the rules agree.** What is drawn is computed from
   the same state the rules use; a model that shows twenty guns has
   twenty guns.

**[V]** What the study shows by this rule (sections 29 to 31 of the
[ideas](/features/v3-study-ideas.md)): ships and the mother ship as models
generated from their design; markets and posts as stations with freighters
around them; trade routes as convoys that run, stand still or are chased;
jump gates as rings, half built or barred; fleets in the orbit of a world;
landing craft at a siege; fires on a restless world and dark ships over an
occupied one; outposts, posts and guards in far systems.

**[U]** Still told and not shown in the study: the level of a toll (only
the customs guard at the gates and the tags of the convoys are shown), the
standing in a market, the loyalty of a commander, the stance of a fleet,
the shares of energy („+40 % Energie“, „im Schatten“), the age of
knowledge (colour only), the mood of a world between calm and revolt,
pollution.

## 3. Zoom levels

**[V]** The map has seven levels. Each thing has a home level, a simpler
sign one level further out, and disappears beyond that.

| Level | Scale in the study | At home here | Shown as a sign from the level below |
|---|---|---|---|
| **Universum** | below 0.04 | sectors, ownership of galaxies, the power from outside | alerts of galaxies as a pulse |
| **Galaxien** | 0.04 to 0.9 | galaxies, expedition sites, mother ships, the wanderer with its station | battles and sieges as a mark |
| **Galaxie** | 0.9 to 10 | systems, the net of gates, trade routes with convoys, fleets under way | markets and ownership as colour of the system |
| **System** | 10 to 150 | planets, gates as rings, market stations, fleets as formations, supply range, monuments | defence rings and docks as an outline |
| **Welt** | above 150 | fleets in orbit, defence ring with towers, dock, moon, mood, garrison, landing craft | fields of the surface as texture |
| **Oberfläche und Schlacht** | own views | fields and buildings; ships, towers and shields in three dimensions | none |
| **Nahansicht** | own view, entered by zooming in on a thing | one mother ship, fleet, convoy, market, gate, wormhole or black hole with everything around it, in three dimensions | none |

Rules that follow:

* **[V]** Zooming is the main navigation; the breadcrumb says where the
  view is, and every card offers the jump to the next level.
* **[V]** A click reaches only things of the current level and their
  signs; what is too small to see cannot be hit.
* **[V]** The list form (line 15) is the same content without the map:
  one list per level.
* **[V]** Far galaxies have the size of the first three, so that systems,
  numbers and planets appear at the same scale everywhere.
* **[U]** The exact thresholds, and whether a player may shift them.

## 4. How to use the list

**[V]** Before a feature is specified, answer per line: where is its thing
on the map and at which level (1, 2); who at court can run it (7); what is
its tile at Blick (6); which facts does it write (9, 10); when does it need
the player (8, 11); how does it look in the list form (15); which words
does it add (16). A feature that cannot answer line 1 is a menu and needs
another idea.

## Abuse potential

**[V]** The list itself opens no abuse. Two lines need care when they are
built: „show, don't tell“ must never show what the fog of war hides (a
model on the map is information; it follows the same visibility rules as
the text it replaces), and „form follows function“ lets an opponent read a
design from its silhouette, which is wanted, but the server must compute
both picture and values from the stored design so that a client cannot
show one ship and fly another.
