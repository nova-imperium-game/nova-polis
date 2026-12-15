---
type: Specification
title: Component Text field
description: The text field of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, atom]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Text field

Level: atom ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Text input: names, search, chat.

## In the study today (2026-12-09)

`input` (102 in 11 windows), `textarea` (4).

## Anatomy

Label, field, help or error text.

## Variants

single line, multi line, search.

## States

default, focus (gold-hi border), invalid [U], disabled.

## Tokens

`color.palette.ink-0`, `color.border.control`, `font.size.m`. See [tokens](/design/tokens.md).

## Accessibility

Visible label, error text tied by `aria-describedby` (WCAG 3.3.1, 3.3.2); the field border #4a3a26 has 1.8:1 (WCAG 1.4.11 needs 3:1).

## Rules and tests

D12, D16, D17, D23. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

No error state in the study [U].
