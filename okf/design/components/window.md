---
type: Specification
title: Component Window
description: The window of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and what the study has today.
tags: [v3, design, component, organism]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T21:36:58Z" }
---

# Window

Level: organism ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

The frame for one subject; a decision opens its own detail window.

## In the study today (2026-12-09)

`.win` with `.panel`, header and body `.wb`; 40 window types in the menu, opened by `openWin`; full screen on the phone.

## Anatomy

Header, optional tab bar, body, optional footer with actions.

## Variants

floating (desktop), full screen (phone), detail window, dialog (`dialog.showModal`, 3 places).

## States

opening (280 ms pop), focused, minimised, pinned, full screen.

## Tokens

`color.surface.raised`, `duration.window`, `space.3`/`space.4`. See [tokens](/design/tokens.md).

## Accessibility

Focus moves into the window when it opens and back when it closes; a modal `dialog` traps focus (WCAG 2.4.3); the pop animation stops under reduced motion.

## Rules and tests

D4, D6, D9, D12, D14, D17, D19. Every rule names its test in the
[design system](/features/v3-design-system.md).

## Open

–
