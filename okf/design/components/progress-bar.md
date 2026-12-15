---
type: Specification
title: Component Progress bar
description: The progress bar of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, atom]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Progress bar

Level: atom ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Shows a share or progress (build, research, mood).

## In the study today (2026-12-09)

`div.pbar` (7 px), `.pbar.pom` (6 px), `.pbar.danger`; `div.xpbar[role=progressbar]` once.

## Anatomy

Track and fill, moving sheen on the fill.

## Variants

default, danger, thin (`pom`).

## States

none.

## Tokens

`color.palette.gold-lo` → `gold-hi`, `color.status.danger`. See [tokens](/design/tokens.md).

## Accessibility

`role="progressbar"` with `aria-valuenow`/`min`/`max` and a label, or the value in text next to it; only one place has the role today.

## Rules and tests

D16, D19, D23. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

The sheen should stop under reduced motion [V].
