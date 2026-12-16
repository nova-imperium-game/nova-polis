---
type: log-entry
x-polis-date: 2026-12-10T04:20:00Z
x-polis-kind: Fix
---

Phase 5, fix 3 (single places, [the evaluation](/design/evaluation.md) §4):

- Symbol buttons (D23, WCAG 4.1.2): a button with only a symbol and a tooltip gets the tooltip title as its name, for example „Zum Planeten“ and „Nachricht schreiben“ in Soziales (`jsP5namen.txt`). Buttons with visible text keep their text as name.
- Keyboard (D18, WCAG 2.1.1): elements with an action that are not buttons, such as the fields of the Bodenkrieg map, become buttons for keyboard and screen reader; neighbours with the same action are one stop in the tab order and the arrow keys move within them (roving tabindex, `jsP5tasten.txt`). The map is now a group instead of an image, because an image may not hold buttons (axe `nested-interactive`). `proben.js` counts a group member with tabindex -1 as reachable when a neighbour with the same action is in the tab order.
- Focus (D17, WCAG 2.4.7): input fields, selection lists and colour fields show the keyboard focus with a gold outline.
- Contrast (D15): the time in the chat of Soziales is 12 pixels and has its own colour instead of 11 pixels at 70 % opacity.
- The herald's breaking news list scrolls and can now be reached with the keyboard (axe `scrollable-region-focusable`).
- Fixed cases: D17 17 to 23 per device, D23 5, D14, D15, D18 one each.
- New cases (about 20 per device) are not new problems but newly visible ones: the Bodenkrieg map fields now count as buttons, so D2 (spacing 2 pixels between hexagons), D3, D5 (9 fields in a row) and D6 (75 buttons) measure them. **[U]** Whether these button rules apply to a map whose fields follow the hexagon grid is open.
- Open cases now: desktop 1,608, tablet 1,474, phone 1,651.
