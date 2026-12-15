---
type: Specification
title: Component Segmented control
description: The segmented control of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, atom]
status: draft
generated: { by: "agent:claude", at: "2026-12-10T02:21:26Z" }
---

# Segmented control

Level: atom ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Chooses one of a few values of one setting; the segments touch.

## In the study today (2026-12-09)

`div.seg` (35) and `div.seg[role=group]` (37) in 10 windows, `div.nseg.seg`; buttons with `aria-pressed`. Since 2026-12-10 also the choice groups `.pof` with a chosen button (`.on`): `role=group` and `aria-pressed` added at run time (`jsP5wahl.txt`); before, the choice showed only by colour.

## Anatomy

Joint frame, segments without gaps, the chosen one filled.

## Variants

2 to 6 segments.

## States

default, hover, focus-visible, selected.

## Tokens

`color.border.control`, `font.size.xs`, `size.target.small`. See [tokens](/design/tokens.md).

## Accessibility

Group with a name (`role="group"` + `aria-label`) or radio semantics; exactly one `aria-pressed="true"`.

## Rules and tests

D2 (touching allowed), D5, D16, D17, D23. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

Radio group or pressed buttons [U].
