---
type: Reference
title: Justified exceptions to the v3 design rules
description: Every place where a design rule of v3 does not apply, why, and how the measure skips it. Read before adding a data-ausnahme mark or a new exemption to a rule test.
tags: [v3, design, rules, exceptions]
status: draft
generated: { by: "agent:claude", at: "2026-12-11T02:00:24Z" }
---

# Justified exceptions to the v3 design rules

Part of the [design system of v3](/features/v3-design-system.md). Done
criterion: zero open cases on all devices, and every exception justified here
(owner, 2026-12-10). All exceptions below are proposals **[V]** until the
owner confirms them.

An element is exempt from rule Dn when it or an ancestor carries
`data-ausnahme="Dn"` (several rules separated by spaces). The rule tests in
`studie-v3/metrik/designregeln.js` and `proben.js` skip such elements. A new
mark needs a row in this table first.

## Marked exceptions

| Place | Rules | Reason **[V]** |
|---|---|---|
| App header `#top` | D5, D6 | Global navigation (home, settings, info, profile), always in the same place. D5 is about action groups in content. Hick's law applies to unfamiliar choices; a fixed, learned frame does not add decision time. The frame has its own limit, rule D27 (owner, 2026-12-10). An open menu inside the header is not frame and counts for D6. |
| Bottom navigation `#tabbar` (phone) | D5, D6 | Navigation bar with five destinations, the usual pattern for phones (3 to 5 destinations). Same reason as the header. |
| Situation band `#lage` | D5, D6 | Persistent toolbar: summary line, open, later, detach. Same place in every view. |
| Rails of the side docks `.p6rail` | D6 | Fixed frame of the main view, see header: one button to fold the dock, the minimised windows (from five as one button „n minimiert“), „Aufräumen“. World strip and lexicon tab are gone since 2026-12-10; the map toolbar `#tl` is no longer an exception and has its own limit in D27. |
| Title of the situation line on the phone `.lmain .x` | D24 | One-line summary in the band. The full text is in the accessible name of the line and in the sheet one tap away. Wrapping made the band three lines high and covered the map (tested 2026-12-10). |
| Workshop chips `.wsl` (Waren und Bedarf) | D5, D6 | One chip per good and slot: a palette, not an action row. A menu would hide which goods a world can make, which is the point of the view. |
| Fields at the rim of the globe in the build view `#sf-board` (touch) | D26 | The globe is drawn in perspective, so fields near the rim are foreshortened (28 to 42 px wide on touch). Dragging turns any field to the front, where it is at least 80 px. Making rim fields 44 px would need a flat map instead of the globe. |

## Clarified rule scope (no mark)

| Rule | Clarification **[V]** | Reason |
|---|---|---|
| D5 | Counts buttons only; a select box or a text field in the row does not count. A segmented control (`.seg`) counts as one control. | The rule text says „a row of buttons“; D5 itself names the segmented control as the remedy. |
| D6 | Counts buttons only, not check boxes or fields of a form; the frame of a window (`.ph`: help, maximise, pin, minimise, close) does not count. | A rights matrix is a form, not a list of actions. The window frame is the same in every window. |
| D11 | Links inside a sentence (`.pln`, `.lnk`, `.gc`, `a`) do not count as a stack. | They wrap with the text; D1 exempts them for the same reason. |
| D16 | Disabled controls are exempt. | WCAG 1.4.11 exempts inactive components. |
| D1 | The axe check target-size does not count for fields inside a map (`[data-karte]`). | Rule D26 replaces D1 for map fields (owner, 2026-12-10); D26 checks their size. |
| D24 | Text that is only for screen readers (`.sr`) is exempt. | It is hidden on purpose and not cut off. |
| D1 | A check box or radio button inside a label is measured with its label. | WCAG 2.5.8 counts the label as part of the target. |
