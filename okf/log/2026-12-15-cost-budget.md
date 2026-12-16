---
type: log-entry
x-polis-date: 2026-12-15T16:00:00Z
x-polis-kind: Decision
x-polis-issues: [146, 127]
---

Claude adds the cost check `scripts/cost.ts` (issue #146): callgrind counts the instructions of game page and action of the load run, the same on every runner; their mix per second must stay within a budget derived from the tick limit on an EPYC 7763, where #127 sat at 101 ms: 8,283 M instructions per second (less 5 %). The load run stays as it is. See [HA](/architecture/ha.md).
