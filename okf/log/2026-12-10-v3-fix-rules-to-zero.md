---
type: log-entry
x-polis-date: 2026-12-10T10:50:00Z
x-polis-kind: Fix
---

Phase 5, all rules to zero, fourth block: D5, D6, D8, D10, D11, D16, D24. Every rule except D9 has no open case on any device; D9 has 3 per device **[U]**.

* D16: fields, select boxes, the round chips of the command bar, the choice rows of the dialogs and the workshop chips get a border with 3:1 contrast; segmented buttons have no own fill, the group carries the border. Disabled controls are exempt (WCAG 1.4.11).
* D24: window titles and message previews wrap; buttons in action rows are as wide as their text; guild calls and laws in the overview rows no longer sit in the narrow icon column. Text only for screen readers is exempt.
* D8: about ten labels shortened to at most 4 words (for example „Studie: Konvoi abfangen“, „Als Vorlage nehmen“, „Abgeben ab 120 %“, „Gilde verwalten“); „Senden“ is now „Nachricht senden“.
* D10: a destroying button keeps 16 pixels to its neighbour in the same row.
* D11: on the phone, buttons of a wrapping row fill the line, so stacked buttons share edge and width; the stock market limits are equal columns.
* D5: a row with more than 3 action buttons keeps the first two and moves the rest into a menu „Weitere“ (advisors, succession); the arrows of the rank order are one group; the hull choice is a segmented control.
* D6 and D5: the app frame (header, bottom navigation, situation band, world strip, map toolbar) and the window frame count separately **[V]**.
* Justified exceptions and clarified rule scopes are listed in [exceptions](/design/exceptions.md); the measure skips elements marked `data-ausnahme`.
* Result: open cases desktop 162 → 3, tablet 158 → 3, phone 249 → 3. 27 regression tests and the click limit green.
