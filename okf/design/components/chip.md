---
type: Specification
title: Component Value chip
description: The value chip of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, atom]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Value chip

Level: atom ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Shows a resource or value compactly, usually with an icon.

## In the study today (2026-12-09)

`span.chip` (42, 8 windows), `.chip.cg`; `button.chip` when it opens something (3).

## Anatomy

Icon (20 px), number with tabular figures.

## Variants

static, clickable, coloured by resource (`cg`).

## States

default, hover (clickable only), focus-visible (clickable).

## Tokens

`color.palette.res-*`, `color.border.subtle`, `font.size.l` (15 px today, not on the scale). See [tokens](/design/tokens.md).

## Accessibility

The icon needs a text alternative or the value a label; colour alone may not tell the resource (WCAG 1.4.1).

## Rules and tests

D12, D15, D16, D20. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

15 px is off the type scale [V].
