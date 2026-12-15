---
type: Specification
title: Component Stepper
description: The stepper of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, atom]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Stepper

Level: atom ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Changes a number by steps.

## In the study today (2026-12-09)

`.stepper` with two 34 × 34 buttons and an `output`.

## Anatomy

Minus, value, plus.

## Variants

–

## States

default, hover, focus-visible, disabled at the limit.

## Tokens

`size.target.small`, `color.border.control`. See [tokens](/design/tokens.md).

## Accessibility

Buttons named „weniger“/„mehr“ with the subject; the value is announced (`output` or `aria-live`).

## Rules and tests

D1, D2, D17, D23. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

34 px is below 44 on the phone [V].
