---
type: log-entry
date: 2026-12-14T22:30
kind: Decision
issues: [141]
---

The owner wants the whole V3 study compared with the game and checkable in the CI Gate (issue #141). Claude adds the matrix `tests/study-trace.json` and `scripts/study-trace.ts` [V]: 367 requirements read from their sources, each with tests or a status with a reason; the open ones are a ratchet in `ratchets/study-open.txt` (254 at the start, 247 after the owner dropped classic and modern for Nova Polis). The gap report per section is in the job summary. See [Tests first](/architecture/testing.md).
