---
type: Specification
title: Component Button
description: The button of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, atom]
status: draft
generated: { by: "agent:claude", at: "2026-12-10T01:54:44Z" }
---

# Button

Level: atom ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Starts one action. The label names the action.

## In the study today (2026-12-09)

`button.btn` with `.primary`, `.small`, `.ready-on`, `.go`; on the desktop 322 small, 111 small main, 32 normal and 17 normal main buttons in 27 of 40 windows. About 106 further buttons (unique per window) belong to no component, 76 of them option buttons in `.pof` (see [inventory](/design/inventory.md)).

## Anatomy

Frame (1 px border, cut corners), optional icon, label in the head font, upper case, letter spacing .14 em.

## Variants

`primary` (main action, blood-red fill with a moving sheen), secondary (default), `small` (34 px high on the desktop), `danger` [V] (low emphasis, red label, not yet in the study), `ready-on` (green, a confirmed state).

## States

default, hover (lighter fill, glow), focus-visible (2 px gold-hi outline), active (1 px down), disabled (`disabled` 45 % opacity, or `aria-disabled="true"` 50 % and grey, with a tooltip why), busy [U].

## Tokens

`color.action.primary`, `color.action.secondary`, `color.text.accent`, `font.family.head`, `font.size.s`/`xs`, `size.target.small`/`touch`, `space.2`/`space.3`. See [tokens](/design/tokens.md).

## Accessibility

A `<button>` with a visible label or `aria-label`; disabled actions stay focusable with `aria-disabled` so the reason can be read (WCAG 4.1.2); the sheen stops under reduced motion (D19). On touch devices (`pointer: coarse`) every button, select and text field is at least 44 pixels high (D1, WCAG 2.5.5), since 2026-12-10 in `newcss.txt`; names inside a sentence (`.pln`) are exempt like links. One main button per view (D4): since 2026-12-10 `studie-v3/quellen/jsP5haupt.txt` keeps the main form (`.btn.primary`, `.arow.pri`) only on the first button in an urgent row (`.red`), else on the first of the window or band; the others become normal buttons (marked `data-p5neben`).

## Rules and tests

D1, D2, D4, D5, D7, D8, D10, D11, D16, D17, D19, D21, D22. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

Whether the sheen on the main button stays [U]; a danger style is missing [V].
