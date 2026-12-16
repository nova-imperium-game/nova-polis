---
type: Specification
title: Component Slider (range)
description: The slider (range) of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, atom]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Slider (range)

Level: atom ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Sets a value on a continuous scale.

## In the study today (2026-12-09)

`input[type=range]` twice: ship shape in the ship designer, time line of a battle.

## Anatomy

Track, thumb, value.

## Variants

–

## States

default, focus-visible, dragging.

## Tokens

`color.palette.gold`, `size.target.touch` for the thumb. See [tokens](/design/tokens.md).

## Accessibility

Native range input with `aria-label`; value text with unit (`aria-valuetext`) [V].

## Rules and tests

D1, D16, D17. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

No common style yet [V].
