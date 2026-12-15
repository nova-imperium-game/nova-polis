---
type: Specification
title: Component Tab bar
description: The tab bar of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, molecule]
status: draft
generated: { by: "agent:claude", at: "2026-12-10T02:51:50Z" }
---

# Tab bar

Level: molecule ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Switches between parts of one window or of the band.

## In the study today (2026-12-09)

Window tabs: buttons with `data-wtab` and `aria-current` (in 14 source files, mostly inside `div.tabsw`); band tabs: `div.ltabs[role=tablist]`; question tabs of „Überblick nach Frage“: `div.ubq[role=tablist]` with filter chips.

## Anatomy

Row of labels, the current one marked by a line or fill.

## Variants

window tabs, band tabs.

## States

default, hover, focus-visible, current.

## Tokens

`font.size.xs`, `color.palette.ember`, `size.target.*`. See [tokens](/design/tokens.md).

## Accessibility

Pattern „Tabs“ of the ARIA Authoring Practices. Since 2026-12-10 `studie-v3/quellen/jsP5reiter.txt` gives every tab bar (`.tabsw`, `.ltabs`, `.ubq`) the roles `tablist` and `tab` with `aria-selected`, keeps only the selected tab in the tab order and switches with the arrow keys, Home and End, keeping the focus when the window redraws. `aria-current` stays for the styling; `aria-pressed` becomes `aria-selected`. When a tab bar runs over the edge (phone), a fade at the edge shows that there is more (`data-mehr`), and the selected tab is scrolled into view (finding S1). Open: `tabpanel` with `aria-controls`, the window body has no single panel element yet **[U]**.

## Rules and tests

D2, D5, D16, D17, D23. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

Gap of 2 px between window tabs (D2).
