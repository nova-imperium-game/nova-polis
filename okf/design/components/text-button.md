---
type: Specification
title: Component Text button (inline link)
description: The text button (inline link) of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, atom]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Text button (inline link)

Level: atom ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

An action or a jump inside running text, for example a name that opens its detail window.

## In the study today (2026-12-09)

`button.pln` (256 on the desktop, 23 windows) and `button.lnk` (11): no frame, dotted underline, gold-hi.

## Anatomy

Label with dotted underline.

## Variants

`pln` (in a sentence), `lnk` (small, 12 px).

## States

default, hover (white), focus-visible.

## Tokens

`color.text.accent`, `font.size.*` inherited. See [tokens](/design/tokens.md).

## Accessibility

Exempt from the target size inside a sentence (WCAG 2.5.8 inline exception); the colour difference to text alone is not enough, the underline carries it (WCAG 1.4.1).

## Rules and tests

D1 (exempt), D15, D17. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

Whether `lnk` is still needed next to `pln` [U].
