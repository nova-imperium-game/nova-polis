---
type: Specification
title: Design system of v3 - rules with a deterministic test each
description: Entry page of the v3 design system - structure (tokens, components, catalogue), sources, the rules D1 to D26 with their deterministic tests, and the result of the tests on the v3 study.
tags: [v3, design, interface, testing]
status: draft
generated: { by: "agent:claude", at: "2026-12-11T02:00:24Z" }
sources:
  - { id: nova-polis-88, resource: "https://github.com/nova-imperium-game/nova-polis/issues/88" }
---

# Design system of v3: every rule comes with a test

**[E]** (owner, 2026-12-09) A design system document is created for the
whole design: how buttons are to be arranged and so on. It is then
built into the v3 study.

**[E]** (owner, 2026-12-09) Deterministic tests are researched and named
in the document. Every rule comes with a test, and the tests are applied
to the v3 study to identify the places.

**[E]** (owner, 2026-12-09) Spacing, the arrangement of buttons and
their number are covered in particular.

**[E]** (owner, 2026-12-09) The same information must not stand twice in
one view; this is checked by a test of the scenarios and of the design
system.

**[E]** (owner, 2026-12-09) Lines on the star map scale their opacity
with the zoom: a slightly closer zoom must not show them at full
brightness at once. A deterministic test covers this.

**[E]** (owner, 2026-12-09) The design system follows established
practice in full: the gaps to WCAG 2.2 are closed with rules, design
tokens use the format of the W3C Design Tokens Community Group, every
component gets its own page, the components are ordered by Atomic
Design, and the study gets a clickable catalogue page of its components.

## 0. Structure

* [Tokens](/design/tokens.md): colours, type, spacing, sizes, durations
  in `design/tokens.tokens.json` (DTCG 2025.10).
* [Component inventory](/design/inventory.md): the components by Atomic
  Design level, one page each, and the measured inventory of the study.
* Catalogue: the window „Bauteilkatalog“ in the study shows every
  component in its variants and states (menu, all stages) **[V]**.
* Rules D1 to D26 below, each with its test.
* [Evaluation](/design/evaluation.md) of the study against the rules on
  2026-12-09, with the tooling.

All limits below are proposals **[V]** unless a source sets them. The
tests live with the study (project files, `v3-studie/metrik/`):
`designregeln.js` (the rules as one function that runs in the browser),
`designtest.js` (applies them to every window of the menu, the band and
the selection card, desktop and phone), `messen.js` (applies them at the
place of the decision of every scenario) and `zoomtest.js`. A test is
deterministic here when the same build gives the same list of places: no
clock, no random input, fixed viewport (1400 × 900 and 390 × 800), fixed
stage of the study.

## 1. Sources

* WCAG 2.2, success criterion 2.5.8 Target Size (Minimum), level AA: a
  pointer target is at least 24 by 24 CSS pixels; a smaller one passes
  only if a circle of 24 CSS pixels around its centre touches no other
  target or circle (spacing exception); links inside a sentence are
  exempt (inline exception).
  [Understanding 2.5.8](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum)
* WCAG 2.2, 2.5.5 Target Size (Enhanced), level AAA: 44 by 44 CSS
  pixels. Used here for the phone.
* axe-core rule `target-size` checks 2.5.8 automatically
  ([Deque](https://dequeuniversity.com/rules/axe/4.8/target-size)); it
  already runs in the scenario measure.
* Carbon Design System, button usage: one primary button per page; a
  group is for two or three actions, more go into a menu; buttons of a
  group have the same width; the primary button stands at the right in
  dialogs and at the left on full pages; a destructive action that is
  not the main step uses a low-emphasis danger style.
  [Carbon: button usage](https://carbondesignsystem.com/components/button/usage)
* WCAG 2.2 further success criteria used by D15 to D24: 1.4.3 Contrast
  (Minimum), 1.4.11 Non-text Contrast, 1.4.1 Use of Color, 2.1.1
  Keyboard, 2.4.3 Focus Order, 2.4.7 Focus Visible, 2.4.11 Focus Not
  Obscured (Minimum), 4.1.2 Name, Role, Value, 1.4.10 Reflow, 1.4.12
  Text Spacing, 1.4.13 Content on Hover or Focus, 2.3.3 Animation from
  Interactions (AAA). [WCAG 2.2](https://www.w3.org/TR/WCAG22/)
* WCAG 3 is a working draft
  ([March 2026](https://www.w3.org/WAI/news/2026-03-03/wcag3)) and is
  not used as a source.
* ARIA Authoring Practices, patterns „Tabs“ and „Dialog (Modal)“, for the
  roles of D23. [APG](https://www.w3.org/WAI/ARIA/apg/patterns/)
* Design Tokens Format Module 2025.10 (DTCG), Atomic Design (Frost),
  „Documenting Components“ (EightShapes): see
  [tokens](/design/tokens.md) and [inventory](/design/inventory.md).
* Nielsen Norman Group, „OK-Cancel or Cancel-OK?“: following one
  convention matters more than the order itself; a label says what the
  action does instead of „OK“; the most common choice is the default,
  except a dangerous one, which is never the default.
  [NN/g](https://www.nngroup.com/articles/ok-cancel-or-cancel-ok/)

## 2. The rules

| ID | Rule | Limit | Source | Test |
|---|---|---|---|---|
| D1 | Target size | every button at least 24 × 24 CSS pixels; on the phone at least 44 high; links inside a sentence exempt | WCAG 2.5.8, 2.5.5 | bounding box of every visible button |
| D2 | Spacing | neighbouring buttons touch (0, a segmented control) or stand at least 8 pixels apart, never 1 to 7 | WCAG 2.5.8 spacing; own grid **[V]** | gap between neighbours in a row and in a stack |
| D3 | Grid | gaps up to 48 pixels between buttons of a row are multiples of 4 pixels; larger gaps come from alignment, not from spacing | own grid **[V]** | gap modulo 4 |
| D4 | One main button | at most one highlighted main button in a view | Carbon | count of highlighted buttons in view |
| D5 | Number in a group | a row of buttons has at most 3; above that tabs, a segmented control or a menu | Carbon | buttons with the same parent on one line; tabs and segmented controls exempt; [exceptions](/design/exceptions.md) |
| D6 | Number of actions | an action list has at most 7 rows; a view shows at most 24 buttons | Hick's law, limit **[V]** | count of buttons outside the app and window frame; [exceptions](/design/exceptions.md) |
| D7 | Place of the main button | in a row the main button stands at an end, never in the middle; in an action list it is the first row | Carbon, NN/g | index in the row |
| D8 | Label | a button names the action; no bare „OK“, „Ja“, „Weiter“; at most 4 words | NN/g | text of the button |
| D9 | No duplicated information | no sequence of 4 or more words stands twice in one view (buttons, table heads and rows of the same list exempt; a list row is any repeated row component, such as rows of a table, a card list, a choice list or a lock list)  | owner | 4-word shingles over the visible text |
| D10 | Dangerous action | a destroying button is never the main button and stands at least 16 pixels from the next button | NN/g, Carbon | label list and distance |
| D11 | Same width in a stack | stacked buttons of one group share the left edge and the width | Carbon | boxes of the stack |
| D12 | Type | no text under 12 pixels; at most 6 type sizes in a view | own scale **[V]** | computed font size of every visible text |
| D13 | Opacity over zoom | no map layer changes its opacity by more than 0.2 in one zoom step (factor 1.1); it is 0 outside its range | owner | `zoomtest.js` over six layers |
| D14 | Accessibility | no serious or critical finding of WCAG 2.2 AA | WCAG | axe-core in the scenario measure |
| D15 | Text contrast | text at least 4.5:1 to its background, large text (24 px, or 18.7 px bold) 3:1 | WCAG 1.4.3 | computed colour against the effective background of every visible text **[V]** |
| D16 | Control contrast | the boundary of a control, its state marks and the focus ring at least 3:1 to the neighbouring colour | WCAG 1.4.11 | border colour of every control against its background; colour change between states **[V]** |
| D17 | Focus | every control shows a focus mark of at least 2 px and 3:1, and the focused control is not hidden by a window, the band or a bar | WCAG 2.4.7, 2.4.11 | press Tab through every view, compare the style before and after focus, check the box is in view and not covered (`elementFromPoint`) **[V]** |
| D18 | Keyboard | every action is reachable and usable by keyboard; no clickable element without a button role and `tabindex`; Escape closes the top window or dialog | WCAG 2.1.1, 2.4.3 | list elements with click handlers or `data-n` that are not focusable; Tab order follows the reading order **[V]** |
| D19 | Motion | with `prefers-reduced-motion: reduce` no sheen, pop or drift runs longer than 0.2 s | WCAG 2.3.3, own | emulate reduced motion, read `document.getAnimations()` **[V]** |
| D20 | Tokens only | every computed colour, font size, spacing and border width of a control is a token value; canvas and SVG of the map are exempt | DTCG, own **[V]** | inventory against `design/tokens.tokens.json` |
| D21 | Components only | every control belongs to a component of the inventory (class or role) | Atomic Design, own **[V]** | inventory: kinds not in the component list |
| D22 | States | every component shows default, hover, focus, active, disabled and, where it has one, selected; disabled and selected differ by more than colour | WCAG 1.4.1, Carbon | the catalogue page, one screenshot per state **[V]** |
| D23 | Name, role, value | every control has an accessible name; tabs use `tablist`/`tab`/`aria-selected`, toggles `aria-pressed`, dialogs `dialog` with a name | WCAG 4.1.2, APG | accessibility tree of every view; axe rules of 4.1.2 **[V]** |
| D24 | Reflow and spacing | at 320 CSS pixels width and with the text spacing of 1.4.12 no content is cut off and nothing scrolls sideways except the map | WCAG 1.4.10, 1.4.12 | viewport 320 × 640 and injected text spacing, look for `scrollWidth > clientWidth` and clipped text **[V]** |
| D25 | Hover content | a tooltip can be dismissed with Escape, stays while the pointer is on it and until it is dismissed | WCAG 1.4.13 | hover, move onto the tooltip, press Escape **[V]** |
| D26 | Map field | a field of a map (hex grid, research tree, trail map; `data-karte`) is at least 24 CSS pixels on its shorter side, 44 on touch devices; D1 to D7 and D11 do not apply to map fields, because the geometry of the map places them, not a button layout | owner, 2026-12-10 **[E]**; values as D1 **[V]** | bounding box of every field inside `[data-karte]` |
| D27 | Frame | the fixed frame of the app (header, bottom bar on the phone, situation band, rails of the side docks) has at most a limit of buttons per device; it does not count for D5 and D6, an open menu does. The map tools `#tl` are not frame: they count for D6 as content of the map and have their own limit | owner, 2026-12-10: own limit for the frame, slim frame with side docks, ratchet without buffer **[E]**; values **[V]**: frame desktop 18 (header 7, band 4, left rail 6, right rail 1), tablet 12, phone 13; map tools 7, 6, 7 (largest count the frame can reach) | count of visible buttons in `[data-ausnahme~=D6]` outside menus; buttons in `#tl` |
| D28 | Broken value | no visible text shows a program value instead of a statement: `NaN`, `undefined`, `Infinity`, `[object Object]` (`null` is left out, it is a German word) | own **[V]**, 2026-12-10 after a `NaN` in the highscore | text nodes of every view, visible and in view |
| D30 | Space before a section | a section heading (`.sec`) has at least 16 CSS pixels of space to the content above it; the first heading of a block is free | proximity (Gestalt); scale 16 **[V]**; owner, 2026-12-10: „buttons are very close to the heading, why is there no space?“ **[E]** | gap between a visible `.sec` and its previous visible sibling |
| D31 | Covered text | no visible text lies under another element, and no part of an open window lies under a bar or chip of the view behind it; intended overlays (menus, tooltips, dialogs, messages) and maps (`data-karte`) are exempt | owner, 2026-12-10: windows overlap on the phone and cannot be read ([#88](https://github.com/nova-imperium-game/nova-polis/issues/88)) **[E]**; test **[V]** | three points per text line and a 24 pixel grid over the open window; the top non-transparent element of `elementsFromPoint` must belong to the text or the window |

Scale **[V]**: spacing 4, 8, 12, 16, 24, 32; button heights 44 (main,
phone), 34 (small, desktop), 30 to 40 (icon buttons); type 12, 13, 14,
16, 18, 22.

Arrangement **[V]**: a view has one main action. In „Was kann ich hier
tun?“ it is the first row. In a row of buttons it stands at the right
end, the way out („Zurück“, „Später“) at the left. A list of several
items of the same kind (messages that each open) has no main button per
row; only the most urgent row is highlighted. A choice among more than
three values of one setting is a segmented control (touching, one
selected), not a row of loose buttons. A destroying action stands apart,
at the far end, in the low-emphasis danger style.

## 3. Result on the v3 study (2026-12-09)

43 views checked on the desktop and on the phone (all windows of the
menu, the window header once, the band closed and with four tabs, the
selection card, the map bar). Places per rule:

| Rule | Desktop: views, places | Phone: views, places | Worst places |
|---|---|---|---|
| D1 Target size | 21, 53 | 39, 543 | desktop: the „?“ help mark (18 × 18) and the admin window; phone: small buttons of 34 and 28 height in almost every window |
| D2 Spacing | 26, 171 | 26, 171 | tabs with a gap of 2 („Inventar“, „Gilde“), cards with 6 („Hof und Lagen“, „Börse“), value rows with 5 („Reichsverwaltung“), window header with 2 |
| D3 Grid | 13, 49 | 10, 46 | gaps of 10, 30 and 34 („Flottenbaukasten“, „Flotten“, „Forschung“) |
| D4 One main button | 6, 6 | 5, 5 | „Was dich braucht“ with seven highlighted „Öffnen“, „Missionen“ with five |
| D5 Number in a group | 10, 11 | 10, 10 | window header (5), tax and stock values (4 to 5), hull choice (5), research targets (4) |
| D6 Number of actions | 0 | 1 | „Profil und Logo“ on the phone (25 buttons) |
| D7 Place of the main button | 0 | 0 | |
| D8 Label | 1, 6 | 1, 6 | six study buttons „Zeitraffer: 4 Wochen nur …“ |
| D9 Duplicated information | 10, 18 | 10, 18 | „Reichsverwaltung“ (4), „Handel und Routen“ (3), „Chronik“ (3) |
| D10 Dangerous action | 4, 5 | 3, 3 | „Löschen“ next to „Duplizieren“, „Gilde auflösen“ next to „Leitung übergeben“, „Zerlegen“ next to „Lager“ |
| D11 Same width | 1, 1 | 8, 15 | „Börse“, „Reichsverwaltung“, „Mutterschiffe“ on the phone |
| D12 Type | 29, 39 | 19, 24 | 11 pixels for the help mark and the small headings; 7 to 8 sizes in „Reichsverwaltung“ and „Kommandozentrale“ |
| D13 Opacity over zoom | 0 of 6 layers | | found three jumps on the first run, fixed |
| D14 Accessibility | 1 critical rule | | `aria-required-children` in 17 views |

Two views had no finding: the guided round and the map bar. The
duplicate the owner pointed at („eskaliert aus einer Forderung“ twice in
the uprising window) was found by D9 in the scenario measure and is
removed.

Rules D15 to D25 (added 2026-12-09) have no test code yet; the tests are
written before the study is changed (owner, 2026-12-09, see the
[log](/log/2026-12-09-v3-design-system-standards.md)).

## 4. Open

* **[U]** The limits marked [V] (grid of 4, at most 3 in a group, 7
  rows, 24 buttons, 6 type sizes, 44 on the phone) are proposals.
* **[U]** The study is not rebuilt to the rules yet; the lists of places
  above are the work list. Order proposed: the components that repeat in
  every window first (window header, tabs, help mark, small button on
  the phone), then the windows with the most places.
* **[U]** Where the main button stands in a row (right end proposed).
* **[U]** D9 works on word sequences; the same fact in different words
  is not found.
* **[U]** The limits of D15 to D25 follow WCAG 2.2 AA; D19 goes beyond
  AA. The component tier of the tokens is not in the file yet.
* **[U]** For the game itself the same rules can run in the end-to-end
  gate of the CI; that is a deterministic test of the game code and
  belongs to the build of v3, not to the study.
