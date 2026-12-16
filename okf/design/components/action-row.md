---
type: Specification
title: Component Action row
description: The action row of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, molecule]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Action row

Level: molecule ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

One possible action in the list „Was kann ich hier tun?“: icon, title, consequence, arrow.

## In the study today (2026-12-09)

`button.arow` (45 in 5 windows), `.arow.pri` for the main action.

## Anatomy

Icon (18 px), title in head font, small consequence text, arrow.

## Variants

default, main (`pri`).

## States

default, hover, focus-visible, disabled (with reason).

## Tokens

`color.palette.ink-0`, `color.border.subtle`/`control`, `font.size.s`. See [tokens](/design/tokens.md).

## Accessibility

One button with the whole row as its name; the consequence is part of the description.

## Rules and tests

D4, D6, D7, D16, D17. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

Frame #4a3a26 below 3:1 [V].
