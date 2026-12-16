---
type: Specification
title: Component Icon button
description: The icon button of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, atom]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Icon button

Level: atom ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

An action shown only by an icon, in bars and window headers.

## In the study today (2026-12-09)

`button.iconbtn` (38 × 38, cut corners), `aria-pressed` for toggles; the window header uses its own unclassed buttons (30 × 30, see [window header](/design/components/window-header.md)).

## Anatomy

Square frame, one icon (`svg`, 16–20 px), optional `.badge` with a count.

## Variants

plain, toggle (`aria-pressed`), with badge.

## States

default, hover, focus-visible, pressed, disabled.

## Tokens

`color.palette.ink-1`, `color.border.subtle`, `color.palette.gold`, `size.target.*`. See [tokens](/design/tokens.md).

## Accessibility

Needs `aria-label`; the tooltip (`data-tip`) is not a name. The badge count must be part of the name.

## Rules and tests

D1, D2, D16, D17, D23. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

The header buttons and `.iconbtn` should be one component [V].
