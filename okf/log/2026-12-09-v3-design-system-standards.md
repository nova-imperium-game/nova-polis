---
type: log-entry
x-polis-date: 2026-12-09T21:45:00Z
x-polis-kind: Decision and code
---

The owner (2026-12-09) chose to bring the design system of v3 to established practice in full, and to write generic tests per rule before the study is fixed.

* **[E]** (owner, 2026-12-09) WCAG 2.2 gaps as rules, design tokens in the DTCG format, one page per component, Atomic Design levels and a clickable catalogue page in the study.
* **[E]** (owner, 2026-12-09) Order of the work: design system, screenshots of every window, menu, tab and slider (desktop, tablet, phone; compressed, in Git without LFS), evaluation against the design system, generic tests, then fixes.
* **[V]** New pages: [tokens](/design/tokens.md), [component inventory](/design/inventory.md) and 24 component pages under `design/components/`; token file `design/tokens.tokens.json`; rules D15 to D25 in the [design system](/features/v3-design-system.md).
* **[V]** Measured inventory of the study (`studie-v3/metrik/inventar.js`): 107 views, 86 kinds of element, 13 font sizes; on the desktop 410 buttons without own class (unique per window), of which about 106 belong to no component.
* **[V]** Window „Bauteilkatalog“ in the study menu (`studie-v3/quellen/jsZ53.txt`), at every stage; the design test and the inventory leave it out.
