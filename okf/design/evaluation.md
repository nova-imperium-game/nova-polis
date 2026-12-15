---
type: Report
title: Evaluation of the v3 study against the design system (2026-12-09)
description: Which tools check which rule, what is automatable and what stays manual, the measured findings per rule on desktop, tablet and phone, the findings from looking at the screenshots, and the conclusions for the tests.
tags: [v3, design, testing, accessibility]
status: draft
generated: { by: "agent:claude", at: "2026-12-11T02:00:24Z" }
sources:
  - { id: nova-polis-88, resource: "https://github.com/nova-imperium-game/nova-polis/issues/88" }
---

# Evaluation of the v3 study against the design system

Part of the [design system of v3](/features/v3-design-system.md). Basis:
the 470 screenshots in `studie-v3/screenshots/` and the same views
opened again by their click paths. Script `studie-v3/metrik/bewertung.js`,
results in `studie-v3/metrik/stand-bewertung-{d,t,m}.json`.

**[E]** (owner, 2026-12-09) Go through the images, evaluate them
against the design system, research the tooling for it, and take the
conclusions into the OKF; then write generic tests, and only then fix.

## 1. Tooling

| Tool | What it checks | Rules | Use here |
|---|---|---|---|
| [axe-core](https://github.com/dequelabs/axe-core) 4.14.1, injected with Playwright | WCAG 2.0 to 2.2 A and AA rules: contrast, names, roles, ARIA structure, target size | D1, D14, D15, D23 | in use, devDependency since 2026-12-09 |
| `designregeln.js` (own) | geometry and labels of buttons, type sizes, duplicated word sequences | D1 to D12 | in use |
| `proben.js` (own) | control boundary contrast, focus change, actions without keyboard access, running animations, cut-off text | D16, D17, D18, D19, D24 | new, partial (see limits) |
| `zoomtest.js` (own) | opacity of map layers over zoom | D13 | in use, last result without findings |
| `inventar.js` (own) | components, font sizes, colours | D20, D21 | in use |
| Playwright `toHaveScreenshot` | pixel changes against a stored image | none directly; catches regressions after fixes | later **[V]**; the star map must be masked |
| Stylelint with `stylelint-declaration-strict-value` or a token rule like Mozilla's [use-design-tokens](https://firefox-source-docs.mozilla.org/code-quality/lint/linters/stylelint-plugin-mozilla/rules/use-design-tokens.html) | raw values in CSS instead of tokens | D20 in the sources | possible once the CSS reads the tokens **[V]** |
| [Storybook 9](https://storybook.js.org/docs/9/writing-tests/accessibility-testing.md) with the a11y addon, Vitest and visual tests | each component in isolation, every state | D20 to D23 per component | not for the study (no component code); the catalogue window takes its place **[V]**; for the game code |
| Figma design lint | design files | – | not applicable, there are no design files |

Limits of automation: Deque reports that its automated rules found 57 %
of the issues by volume in its own audits
([Deque, 2021](https://www.deque.com/blog/automated-testing-study-identifies-57-percent-of-digital-accessibility-issues));
by success criteria the commonly cited share is 20 to 30 %. A manual
review by Adrian Roselli found about 7.5 times as many issues as the best
tool ([2025](https://adrianroselli.com/2025/04/automated-wcag-testing-is-grrreat.html)).

| Automatable | Partly | Manual |
|---|---|---|
| D1, D2, D3, D4, D5, D6, D8 (word list), D11, D12, D13, D15, D18, D19, D20, D21, D24 | D9 (same words only, not the same fact), D10 (label list), D14, D16 (not on gradients), D17 (change on focus, not whether it is visible enough), D22 (states can be shot, judging needs a person), D23 | D7 in context, D25, focus order against reading order, screen reader use, whether a view is overloaded, whether the main decision is visible without scrolling |

## 2. Measured findings (views with findings / different places)

Views: desktop 153, tablet 147, phone 152 (the catalogue left out).
The tablet is checked as a touch device, so D1 uses 44 pixels there.

| Rule | Desktop | Tablet | Phone | Worst places |
|---|---|---|---|---|
| D1 Target size | 39 / 16 | 132 / 546 | 133 / 524 | „Das Reich – Sektoren“, „Admin“, „Gilde – Ränge & Rechte“ |
| D2 Spacing | 122 / 299 | 123 / 321 | 125 / 346 | „Das Reich – Sektoren“, „Waren und Bedarf – Werkstätten“, „Hof und Politik – Gesetze“ |
| D3 Grid | 50 / 50 | 53 / 50 | 57 / 49 | „Flottenbaukasten“ |
| D4 One main button | 19 / 17 | 19 / 17 | 15 / 13 | „Was dich braucht“, „Missionen“, „Verbandsangriff“ |
| D5 Number in a group | 31 / 17 | 25 / 17 | 35 / 7 | „Das Reich – Sektoren“, „Hof und Politik – Welten“ |
| D6 Number of actions | 13 / 10 | 7 / 7 | 6 / 3 | menus of the top bar |
| D8 Label | 4 / 9 | 4 / 9 | 4 / 9 | „Was dich braucht“ |
| D9 Duplicated information | 25 / 33 | 27 / 62 | 29 / 49 | map and top bar (the band repeats the most urgent entry) |
| D10 Dangerous action | 18 / 9 | 17 / 9 | 17 / 8 | „Hof und Politik – Berater“, „Gilde – Ränge & Rechte“, „Duplizieren“ next to „Löschen“ |
| D11 Same width | 2 / 2 | 3 / 3 | 29 / 23 | „Börse“, „Reichsverwaltung“ on the phone |
| D12 Type | 72 / 38 | 52 / 34 | 53 / 37 | „Hof und Lagen“ |
| D14 Accessibility (other) | 1 / 1 | 0 | 1 / 1 | `scrollable-region-focusable` in the herald |
| D15 Text contrast | 1 / 2 | 1 / 2 | 1 / 2 | two buttons in „Gilde – Chat“ |
| D16 Control contrast | 5 / 26 | 7 / 40 | 7 / 27 | value chips and rows with frames of 1.5:1 and 1.8:1 |
| D17 Focus | 11 / 9 | 6 / 9 | 12 / 9 | colour swatches of „Profil und Logo“, a text field |
| D18 Keyboard | 1 / 1 | 1 / 1 | 1 / 1 | an SVG group in „Bodenkrieg“ |
| D19 Motion | 0 | 0 | 0 | |
| D23 Name, role, value | 18 / 14 | 13 / 14 | 18 / 9 | `aria-required-children` (6 views), `button-name` (10 buttons without a name), `label-content-name-mismatch` |
| D24 Cut-off text | 13 / 5 | 9 / 8 | 93 / 49 | phone: window titles, button labels in „Admin“, the band line |

D7 had no findings; D13 is checked by `zoomtest.js` (no findings at its last run). D20 and D21 are measured by the
[inventory](/design/inventory.md). D22 and D25 are not measured.

## 3. Findings from the screenshots

Seen by looking at the images, not by a script:

* **S1** Phone: window tab bars run off the screen without a hint
  („Einstellungen und Konto“, „Bodenkrieg“, „Admin“, „Hof und Politik“);
  tabs are cut at both edges.
* **S2** Phone: window titles are cut to about twelve characters
  („Flottenbau…“, „Vorlage: Ge…“) because the header holds four or five
  buttons; in a detail window the title is the decision.
* **S3** Desktop: „Hof und Politik“ has eleven tabs in two rows.
* **S4** Phone: the band line is cut in every view; top bar, band and
  tab bar take a large part of the 800 pixels.
* **S5** Phone: map labels are cut at the screen edge; the first view
  shows a tip bubble over the map, against the rule „no overlays on the
  map“.
* **S6** Phone: button labels are cut inside their buttons („Admin“,
  „Einstellungen und Konto“).
* **S7** Lists where every row has a red main button „Öffnen“ („Was dich
  braucht“, „Missionen“, „Häuser“): the most urgent one does not stand
  out (D4).
* **S8** The detail windows „Vorlage: …“ all start with the same council
  picture and mood bar; on the phone the decision is below the fold.
* **S9** The screenshots of the sliders in „Flottenbaukasten“ on the
  phone do not show the slider, it is scrolled out of view (gap of the
  screenshot script).

## 4. Conclusions **[V]**

1. The components that repeat everywhere first: window header (S2, D5,
   D2), tab bar (S1, S3, D23 `aria-required-children`, D16), button
   (`.pof` into a component, D1 on touch, D24), list rows with one main
   action (S7, D4).
2. Then the phone layout: header height, band line, tab overflow (S1,
   S4, D24).
3. Then single places: names for the ten unnamed buttons, the two
   contrast places, the SVG action without keyboard access, the focus of
   the colour swatches.
4. The tests of phase 5 are generic per rule and run on every view of
   the manifest; each finding above becomes a failing case before it is
   fixed.

## 5. Open

* **[U]** D16 does not check controls with a gradient fill or on a
  gradient, which most buttons of the study are.
* **[U]** D17 checks that the style changes on focus, not that the
  change is visible enough (2.4.11, 2.4.13).
* **[U]** Whether 44 pixels (D1) applies to the tablet.
* **[E]** (owner, 2026-12-09) Whether the click paths are optimal is
  checked later, as a step of its own after the fixes. **[U]** Note: the
  `steps` of the screenshot manifests are technical shortcuts (they call
  `openWin` and `dtopen` directly); the paths a player clicks are those
  of the scenarios (`metrik/szenarien.js`, clicks counted by
  `messen.js`), and that check should start from them. Done on 2026-12-10, see
  [click paths](/design/click-paths.md).

## 6. Walk-through on the slim frame (2026-12-10)

After the slim frame with side docks: new screenshots of every view
(desktop 168, tablet 162, phone 169), each looked at on contact sheets,
places that stood out looked at in full size. Measured: all rules 0 open
cases on all devices; `zoomtest.js` (D13) green. Hover content (D25)
checked by a script on the header and map tools.

Fixed in this pass:

* **W1** Desktop, tablet: the open main menu ran under the situation
  band; its height now ends above the band.
* **W2** Tablet: the rail of the left dock lay over „Mein Menü“ while
  the menu was open; a header with an open menu now lies above the
  docks.
* **W3** „Imperialer Herold“: „Durchstechen“ lay over the report text
  (tablet, desktop); it now stands below the text.
* **W4** „Handel und Routen“: the transit toll box stood above the depth
  bar and the tabs, in both tabs; it now stands under the tabs, only in
  „Routen“.
* **W5** „Admin“: the block „Rasse ansehen“ stood in every tab above the
  tab's own content; it now shows only in „Universum“.
* **W6** „Gilde“, tab „Politik“: the doctrine cards put the title beside
  the text (narrow column of text, subtitle hidden); now stacked.
  Checkboxes and radio buttons without an own colour showed the browser
  blue; they now use the gold accent.
* **W7** „Highscore“: points showed `NaN` and the note `undefined`. Cause:
  the highscore and the houses both used the state `NV.hs`. The
  highscore state is now `NV.hsc`. New rule D28 finds such values.
* **W8** D25: the tooltip vanished when the pointer moved onto it, and
  Escape did not always close it (an open menu showed it again). It now
  stays while the pointer is on it and Escape closes it until the
  pointer leaves the control.

Open **[U]**, not fixed in this pass:

* **W9** Tablet: windows use about 630 of 1,180 pixels height; below
  them the map is empty while the content of the window scrolls. Option
  **[V]**: on the tablet a window takes the free height.
* **W10** Phone, map: the map tools cover the top labels of the map in
  the first view (the map can be moved).
* **W11** S9 is still open and holds on all devices: the screenshots of
  the sliders in „Flottenbaukasten“ show the top of the window, not the
  slider or the model.
* **W12** Not checked by a person: D7 in context, D22 states one by one,
  focus order against reading order, screen reader use.

Found by the owner after the walk-through (2026-12-10) and fixed:

* **W13** World window, „Vorräte“: the rate „+…/h“ wrapped to its own
  line when the column was narrow, so the bars stood at different
  heights. Now name and stock on top, bar with the rate beside it below.
* **W14** Section headings stuck to the button above them („Flotte
  senden“ in the world window, the study buttons in „Reichsverwaltung“).
  New rule D30; every `.sec` after other content gets 16 pixels above.
* **W15** A maximised window lay under the rail of the left dock; it now
  starts right of the docks.

Why the walk-through missed W13 and W14: the measured rules looked at
buttons only, not at text rows and headings, and on contact sheets a
gap of a few pixels is not visible.

Found by the owner on the phone (2026-12-10, [#88](https://github.com/nova-imperium-game/nova-polis/issues/88)) and fixed:

* **W16** The build view (surface of a world) was neither in the
  screenshots nor in the measure. Its resource bar lies fixed at the
  bottom over everything and covered an open window on the phone. It
  now stays off while it would cover an open window. The build view is
  now shot and measured three times per device: alone, with the world
  window, with the command centre. The surface board is a map
  (`data-karte`). New rule D31 finds covered text and covered windows.

