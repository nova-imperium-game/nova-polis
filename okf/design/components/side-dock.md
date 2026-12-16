---
type: Specification
title: Component Side dock
description: The side docks of the v3 interface - purpose, anatomy, variants, states, accessibility, rules and what the study has today.
tags: [v3, design, component, organism]
status: draft
generated: { by: "agent:claude", at: "2026-12-10T15:40:24Z" }
---

# Side dock

Level: organism ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

The owner wants a slim frame, only top and bottom, and a free map. Windows
the player uses often can be docked left or right, several stacked like the
side panels of Obsidian, so they need no clicks through the menu
(owner, 2026-12-10 **[E]** (#80)).

## In the study today (2026-12-10)

`jsP6dock.txt`: `#p6dockL`, `#p6dockR`, each with a rail `.p6rail`, a panel
`.p6panel` and a width handle `.p6edge`. A docked window is a normal window
(`.win.p6d`) moved into the panel. The world strip `#strip`, the lexicon tab
`#lex` and the row of minimised windows `#minrow` are hidden.

## Anatomy

* Rail (frame, 46 px): one button to fold or unfold the dock (only when it
  holds windows); on the left rail also the minimised windows and
  „Aufräumen“ **[E]** (owner chose the left rail, 2026-12-10).
* Panel: up to three windows stacked **[E]** (#80), between them a separator that
  sets the share of the height **[V]**.
* Width handle: 240 to 560 px, start 320 px **[V]**.

## Variants

* Desktop: both docks may be open; the map stays full width under them, but
  its centre moves into the middle of the free area (folding shifts the
  camera by half the change; flights aim at the free middle) **[V]**.
* Tablet (up to 1120 px): one dock at a time, over the map, folded at the
  first start **[V]**.
* Phone: no dock **[E]** (#80). The bottom bar shows Karte, up to three docked
  windows and „Mehr“; free places take Kommando and Berichte. There is no
  fixed Welten tab any more (owner, 2026-12-10 **[E]** (#80)); a docked world list
  uses the phone tab „Welten“. Minimised windows are listed under „Mehr“
  **[E]** (#80).
* First start: on computer and tablet the world list lies docked left,
  folded (owner, 2026-12-10 **[E]** (#80)); on the phone no dock is filled.
* The world list is also a window of the menu („Weltenliste“, next to the
  Kommandozentrale), so it can be fetched again after closing **[V]**.

## States

open, folded, empty (rail hidden), full (three windows; a fourth is refused
with a message), drag target (edge of the window area lights up).

## Behaviour

* Dock: the pin in the [window header](/design/components/window-header.md)
  offers „Links andocken“, „Rechts andocken“; or drag the window header to
  the left or right edge. Undock: the pin („Lösen“). Close works in the dock.
* Docked windows stay after login (`localStorage` `nova-v3m-dock`) and when
  the scenario stage changes **[E]** (#80).
* Docked windows do not count for the limit of three open windows **[E]** (#80).
* Five or more minimised windows show as one button „n minimiert“ with a
  list **[E]** (#80).

## Accessibility

Rail `role=toolbar`; fold button with `aria-expanded`; separators
`role=separator` with arrow keys (height: up and down; width: left and
right), so dragging is never the only way (WCAG 2.5.7) **[V]**.

## Rules and tests

D1, D2, D23, D27 (the rails are frame). The lexicon is a normal window
(`lexikon`) from the menu and from every help mark; it can be docked,
undocked and closed (owner, 2026-12-10 **[E]** (#80)).

## Click paths

Docks and the world list are shortcuts. Click paths of the scenarios ignore
them and go through the menu; if a path is too long without them, the menu
path has to get shorter (owner, 2026-12-10 **[E]** (#80)). For worlds the menu has a column „Welten“ with „Bauen“, „Schiffsbau“ and the alert of the world, see the [log](/log/2026-12-10-v3-slim-frame-side-docks.md).

## Open

* **[U]** Measures count docked windows together with the map when no
  floating window is open; a separate evaluation per docked window is not
  built yet.
* **[U]** Not tested on a real tablet: whether one dock over the map is
  enough.
