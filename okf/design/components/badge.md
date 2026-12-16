---
type: Specification
title: Component Badge
description: The badge of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, atom]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Badge

Level: atom ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Marks a state or a count (new, off, number of messages).

## In the study today (2026-12-09)

`span.badge`, `.badge.off` (22 in 3 windows), counts on icon buttons and the tab bar.

## Anatomy

Small upper-case label or a number in a pill.

## Variants

state, off, count.

## States

none (not interactive).

## Tokens

`font.size` 10 px and 9 px today (below the scale), `color.palette.ember`, `color.palette.blood-hi`. See [tokens](/design/tokens.md).

## Accessibility

Must not be the only carrier of the information for screen readers.

## Rules and tests

D12, D15. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

10 px and 9 px break D12 [V].
