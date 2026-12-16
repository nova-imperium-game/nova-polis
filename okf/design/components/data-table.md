---
type: Specification
title: Component Data table
description: The data table of the v3 interface - purpose, anatomy, variants, states, tokens, accessibility, rules and where the study uses it.
tags: [v3, design, component, organism]
status: draft
generated: { by: "agent:claude", at: "2026-12-09T23:20:57Z" }
---

# Data table

Level: organism ([Atomic Design](/design/inventory.md)). Part of the
[design system of v3](/features/v3-design-system.md).

## Purpose

Compares many objects of one kind by their numbers: sort, filter,
choose columns, read the sum. For advanced players; a dense table is
the purpose of the window and not an overload
([ideas, section 86](/features/v3-study-ideas.md)).

## In the study today (2026-12-09)

`table.rtab` in the window „Reichsübersicht“ (five tabs). Older tables
(`.ntab`, `.dtt`, `.vwt`, `.rep`) are plain lists without sorting and
are not this component **[V]**.

## Anatomy

Tool row (filter field, count „n von m“, button „Spalten“), column
choice (filter chips, hidden until opened), head with one sort button
per column, body rows, sum row.

## Variants

Default; phone (at most four columns by default, targets of 44 pixels)
**[V]**.

## States

Column head: default, hover, focus-visible, sorted ascending, sorted
descending (arrow and `aria-sort`). Row: default, hover. Cell: default,
critical (red and bold). Empty: one row „Keine Zeile passt zum Filter.“

## Tokens

`color.text.default`, `color.text.muted` (column heads),
`color.text.accent` (name, sorted head), `color.status.danger`
(critical), `color.border.control` (head and sum rule, column choice),
`color.border.subtle` (row rule), `color.surface.raised-2` (row hover).
Type 12 (head) and 14 (cells), tabular figures; spacing 2, 6 and 8
**[V]**. See [tokens](/design/tokens.md).

## Accessibility

A real `table` with `caption`, `th scope="col"`, `aria-sort` on the
sorted column; sort and name are buttons; the count is a polite live
region; filtering keeps the focus in the field; critical values differ
by weight as well as colour (WCAG 1.4.1).

## Rules and tests

D1, D2, D9 (heads and rows of one list exempt), D12, D15, D16, D17,
D18, D23, D24. `studie-v3/tests/rt.js` checks the behaviour on desktop
and phone; `metrik/designtest.js` walks the window. Every rule names its
test in the [design system](/features/v3-design-system.md).

## Open

**[U]** Whether the older tables move to this component.
