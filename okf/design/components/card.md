---
type: Specification
title: Component Card
description: The card of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, molecule]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Card

Level: molecule ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Groups facts about one thing (a fleet, a world, an achievement).

## In the study today (2026-12-09)

`div.card` (37 in 15 windows), `.ach.card`, `.card.rcur`.

## Anatomy

Frame, optional image, title, facts, actions.

## Variants

default, current (`rcur`), achieved (`ok`).

## States

not interactive itself.

## Tokens

`color.border.control`, `space.3`. See [tokens](/design/tokens.md).

## Accessibility

A heading inside; a card is not a button.

## Rules and tests

D2, D4, D9, D12. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

Card titles use a blue (#8fb4ff) that is not a token [V].
