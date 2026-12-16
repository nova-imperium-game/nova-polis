---
type: Specification
title: Component Filter chip
description: The filter chip of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, atom]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Filter chip

Level: atom ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Switches a filter on or off in a list.

## In the study today (2026-12-09)

`button.chip2` with `aria-pressed` (48, 2 windows).

## Anatomy

Label in a thin frame.

## Variants

off, on.

## States

default, hover, focus-visible, pressed.

## Tokens

`color.border.control`, `color.text.accent`. See [tokens](/design/tokens.md).

## Accessibility

`aria-pressed`; the pressed state differs by more than colour [V] (WCAG 1.4.1).

## Rules and tests

D2, D3, D16, D17, D22. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

Border #4a3a26 has 1.8:1 against the window, below 3:1 [V].
