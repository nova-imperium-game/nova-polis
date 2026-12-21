---
type: Specification
title: Design tokens of v3 - format, tiers, values and how they reach the code
description: The design tokens of the v3 interface in the DTCG format 2025.10, the three tiers, the values taken from the study and the proposed scales.
tags: [v3, design, tokens]
status: draft
generated: { by: "agent:claude", at: "2026-12-10T09:13:24Z" }
---

# Design tokens of v3

Part of the [design system of v3](/features/v3-design-system.md). The
file is `design/tokens.tokens.json` in this repository.

## Format

* [Design Tokens Format Module 2025.10](https://www.w3.org/community/reports/design-tokens/CG-FINAL-format-20251028/)
  of the W3C Design Tokens Community Group, its first stable version
  (28 October 2025). It is a final report of a community group, not a
  W3C Recommendation.
* JSON, extension `.tokens.json`, media type
  `application/design-tokens+json`. A token has `$value` and may have
  `$type`, `$description`, `$deprecated` and `$extensions`; a group
  without `$value` can set `$type` for its tokens. An alias is written
  `{group.token}`.
* Colours use the colour module: `colorSpace` `srgb`, `components` and a
  `hex` fallback.

## Tiers **[V]**

1. Primitive (`color.palette.*`, `font.*`, `space.*`, `size.*`,
   `duration.*`): raw values, named by what they are.
2. Semantic (`color.surface.*`, `color.text.*`, `color.border.*`,
   `color.status.*`, `color.action.*`, `color.focus.*`): aliases named by
   their job. Components use only this tier.
3. Component: named on the component pages (for example the main button
   uses `color.action.primary`); not in the file until the study is
   built from tokens.

## The colours of the map **[V]**

The group `color.map` holds the tones of the map canvas: `galaxy`, `star`,
`planet`, `own`, `orbit`, `selected`, `focus`, `fog`, `mark` and the label
tones `label` and `label-own`. `server/resources/css/app.css` carries the
same values as `--map-*`; the renderer and the names of the map read those
variables, so the canvas has no colour of its own (requirement #28). A test
(`scripts/map-zoom.test.ts`) holds the file and the CSS equal.

## Values

The 19 colours of the `:root` custom properties of the study, the two
font families and the two font settings are taken over unchanged. The
scales are proposals **[V]**: spacing 0, 4, 8, 12, 16, 24, 32; type 12,
14, 17 (body), 20, 26, 34 (changed on 2026-12-10 from 12, 13, 14, 16, 18,
22, so that the body text keeps its 17 pixels; the build of the study maps
every fixed size onto this scale); targets 24 (minimum), 34 (small on the desktop), 44
(touch).

Contrast on `color.surface.base` (#0d0a08), computed with the WCAG
formula:

| Token | Ratio | WCAG |
|---|---|---|
| `text.default` | 14.9 | text ok |
| `text.muted` | 7.1 | text ok |
| `text.accent` | 13.4 | text ok |
| `status.danger` | 7.0 | text ok |
| `palette.blood-hi` as text | 3.8 | below 4.5, large text only |
| `border.control` | 3.2 | non-text ok (1.4.11) |
| `border.subtle` | 1.5 | not enough as the only boundary of a control |
| #4a3a26 (frame of chips, rows, fields; no token) | 1.8 | not enough |

## How they reach the code **[V]**

The study does not read the file yet. When it is rebuilt to the rules,
a build step turns the file into CSS custom properties (for example
with Style Dictionary, Tokens Studio or Terrazzo, the reference
implementations named in the
[announcement of 2025.10](https://w3.org/community/design-tokens/2025/10/28/design-tokens-specification-reaches-first-stable-version/)), and rule D20 checks that every computed value of a control
is a token value.

## Open

* **[U]** Whether the [V] scales hold. Since 2026-12-10 the study uses
  the six type sizes of the scale; spacing between buttons follows 0, 8,
  12, 16.
* **[U]** Round marks use 50 %, which is not a dimension token.
* **[U]** A light theme is not planned; the study has one dark theme.
