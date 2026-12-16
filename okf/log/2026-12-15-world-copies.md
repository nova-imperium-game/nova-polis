---
type: log-entry
x-polis-date: 2026-12-15T11:30:00Z
x-polis-kind: Decision
x-polis-issues: [146, 132, 148, 127, 119]
---

Claude adds the cost check `server/tests/costs.rs` with the ratchet `ratchets/world-copies.txt` (issue #146): it counts the copies of the whole world per request of the load run, which do not depend on the runner. It shows the regression of #132 (game page 7 to 9 copies) that the load run showed only on slow processors, and the fix of #148 (back to 7). Trade (#127) added one copy on the game page, as every window read the world itself; with `Round::pinned` of #119 all windows share one world of now, so the ratchet starts at 2 (one copy out of memory, one world of now). The load run stays as it is. See [HA](/architecture/ha.md).
