---
type: Specification
title: Component Tooltip
description: The tooltip of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, molecule]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Tooltip

Level: molecule ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Explains a control on hover or focus; says why an action is not possible.

## In the study today (2026-12-09)

`data-tip="Titel|Text"` on 16 places in the sources, shown by `showTip`; with `aria-disabled` it shows `data-why`.

## Anatomy

Title in bold, lines of text, [V] lines in italics.

## Variants

–

## States

shown on hover and focus, hidden on Escape [V].

## Tokens

`color.surface.raised-2`, `font.size.s`. See [tokens](/design/tokens.md).

## Accessibility

Dismissable, hoverable, persistent (WCAG 1.4.13); the text is also reachable by `aria-describedby` [V].

## Rules and tests

D17, D23, D25. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

–
