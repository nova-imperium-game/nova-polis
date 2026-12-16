---
type: Specification
title: Component inventory of v3 - Atomic Design levels and what the study uses
description: The components of the v3 interface ordered by Atomic Design (tokens, atoms, molecules, organisms, templates, pages), with the measured inventory of the study on desktop, tablet and phone.
tags: [v3, design, component, inventory]
status: draft
generated: { by: "agent:claude", at: "2026-12-10T15:40:24Z" }
---

# Component inventory of v3

Part of the [design system of v3](/features/v3-design-system.md).

**[E]** (owner, 2026-12-09) The design system follows established
practice in full: design tokens in the format of the W3C Design Tokens
Community Group, one page per component, an Atomic Design structure and
a clickable catalogue page in the study.

## Levels

The levels follow Brad Frost, [Atomic Design](https://atomicdesign.bradfrost.com/chapter-2/):
atoms are the smallest controls, molecules combine a few atoms for one
job, organisms are distinct parts of the interface, templates place
organisms on a screen, pages are templates filled with real content.
Tokens are the level below atoms ([tokens](/design/tokens.md)).

Each component page follows the structure of
[EightShapes, „Documenting Components“](https://medium.com/eightshapes-llc/9fe59b80c015):
purpose, examples (variants and states), design reference, accessibility,
code; here extended by the tokens used, the rules that apply and what the
study has today.

| Level | Components |
|---|---|
| Atoms | [Button](/design/components/button.md), [Icon button](/design/components/icon-button.md), [Text button](/design/components/text-button.md), [Help mark](/design/components/help-mark.md), [Value chip](/design/components/chip.md), [Filter chip](/design/components/filter-chip.md), [Badge](/design/components/badge.md), [Progress bar](/design/components/progress-bar.md), [Segmented control](/design/components/segmented-control.md), [Stepper](/design/components/stepper.md), [Slider](/design/components/slider.md), [Select](/design/components/select.md), [Text field](/design/components/text-field.md), [Section heading](/design/components/section-heading.md), [Note](/design/components/note.md) |
| Molecules | [Action row](/design/components/action-row.md), [Card](/design/components/card.md), [Tab bar](/design/components/tab-bar.md), [Window header](/design/components/window-header.md), [Tooltip](/design/components/tooltip.md) |
| Organisms | [Window](/design/components/window.md), [Data table](/design/components/data-table.md), [Band](/design/components/band.md), [Selection card](/design/components/selection-card.md), [Top bar and map bar](/design/components/top-bar.md), [Side dock](/design/components/side-dock.md) |
| Templates | desktop (1400 × 900), tablet (820 × 1180), phone (390 × 800) **[V]** |
| Pages | the 40 windows of the menu and their detail windows |

## Measured inventory of the study (2026-12-09)

`studie-v3/metrik/inventar.js` opens every window of the menu with each
of its tabs, the band with its tabs, the top bar and the map bar, and
records every visible control and text element with its class, role and
computed style. Results in `studie-v3/metrik/stand-inventar-{d,t,m}.json`.

Each view is counted on its own: a window with tabs is walked once per
tab, so its header and its other unchanged parts count again for every
tab. „Unique“ counts each element once per window. Hidden elements
(`display: none`, `visibility: hidden`, zero size) are not counted;
elements scrolled out of the window body are (167 of the 1,403 buttons
below on the desktop). The map is canvas and has no buttons.

| | Desktop | Tablet | Phone |
|---|---|---|---|
| Views | 107 | 107 | 107 |
| Elements, per view / unique | 4,565 / 2,072 | 4,558 / 2,065 | 4,454 / 2,027 |
| Kinds (tag + class + role) | 86 | 86 | 85 |
| Buttons without own class or role, per view / unique | 1,403 / 410 | 1,397 / 404 | 1,299 / 372 |
| Font sizes | 13 | 14 | 13 |
| Text colours / backgrounds / border colours | 19 / 34 / 28 | 19 / 34 / 28 | 19 / 34 / 28 |
| Corner radii | 0, 50 % | 0, 50 % | 0, 50 % |

The 410 unique buttons without own class on the desktop, by their
parent:

| Parent | Unique | Belongs to |
|---|---|---|
| `.wbtns` | 136 | [window header](/design/components/window-header.md) (4 buttons in 34 windows) |
| `.seg` | 84 | [segmented control](/design/components/segmented-control.md) |
| `.tabsw` | 60 | [tab bar](/design/components/tab-bar.md), window tabs |
| `.ltabs` | 24 | [tab bar](/design/components/tab-bar.md), band tabs |
| `.pof` | 76 | no component until 2026-12-10; since then `studie-v3/quellen/jsP5wahl.txt` makes a group with a chosen button (`.on`) a segmented control (`role=group`, `aria-pressed`) and the other groups small buttons (`.btn.small`); gap 8 pixels |
| `.wsl`, `.pflooks`, `.qg`, `.hofurg`, `.grp`, `.crumbs` | 30 | no component: local button groups |

Findings:

* 304 of the 410 belong to a component only through their parent's
  CSS; about 106 belong to none. `.pof` is a second small button with
  its own look **[V]**: it should become `btn small` or a segmented
  control.
* The type scale of D12 has six sizes; the study uses 13 to 14,
  including 9, 10, 11, 13.3, 14.5 and 17 px.
* The map, planets and effects are drawn on canvas and SVG with many
  more colours; they are illustration, not controls, and are outside
  the token rule D20 **[V]**.
* Detail windows opened from a window are not walked yet **[U]**.
