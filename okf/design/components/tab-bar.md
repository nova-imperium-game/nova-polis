---
type: Specification
title: Component Tab bar
description: The tab bar of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, molecule]
status: draft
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

Pattern „Tabs“ of the ARIA Authoring Practices: `tablist`, `tab` with `aria-selected`, `tabpanel`, arrow keys; the window tabs have no roles; `ltabs` and `ubq` have `tablist` but their buttons have no `role="tab"`, which is what the axe rule `aria-required-children` reports (17 views).

## Rules and tests

D2, D5, D16, D17, D23. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

Gap of 2 px between window tabs (D2).
