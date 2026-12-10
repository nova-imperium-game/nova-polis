---
type: Specification
title: Component Window header
description: The window header of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, molecule]
status: draft
---

# Window header

Level: molecule ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Title of a window and its window buttons.

## In the study today (2026-12-09)

`.ph` with icon, `h2` and `.wbtns`: help (?), full screen, pin, minimise, close, all unclassed 30 × 30 buttons with a 2 px gap; on the phone 44 × 44. Since 2026-12-10 on the phone (up to 760 pixels): the title wraps to at most two lines, and pin and minimise sit in a menu „Weitere Fensteraktionen“ (⋯, `role=menu`, Escape closes) next to help and close (`studie-v3/quellen/jsP5kopf.txt`); proposal of 2026-12-10 **[V]**, decision of the owner open **[U]**.

## Anatomy

Icon, title (shortened with an ellipsis), button group.

## Variants

desktop, phone (no full screen).

## States

drag (desktop), focus-visible on each button, pressed (pin).

## Tokens

`size.target.min`/`touch`, `space.1`. See [tokens](/design/tokens.md).

## Accessibility

Each button has `aria-label`; close is reachable by keyboard and by Escape [V].

## Rules and tests

D1, D2, D5, D17, D23. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

Five buttons in one group break D5; group them [V].
