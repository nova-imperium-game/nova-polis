---
type: Specification
title: Component Help mark
description: The help mark of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, atom]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Help mark

Level: atom ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Opens the matching help (lexicon entry or tooltip) for a word, value or window.

## In the study today (2026-12-09)

`button.hq` (88 on the desktop, 14 windows), round, 18 × 18 then raised to 24 × 24 by a later rule; `button.whelp` (?) in every window header (30 × 30).

## Anatomy

Round frame, a „?“ in the head font.

## Variants

inline (`hq`), header (`whelp`).

## States

default, hover, focus-visible.

## Tokens

`size.target.help-mark`, `color.text.accent`, `color.palette.ink-1`. See [tokens](/design/tokens.md).

## Accessibility

Name „Hilfe zu …“ with the subject; never the only way to learn a value.

## Rules and tests

D1, D2, D12, D17, D23. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

Two CSS rules set two sizes (18 and 24); one must go [V].
