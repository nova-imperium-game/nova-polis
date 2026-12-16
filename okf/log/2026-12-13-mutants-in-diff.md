---
type: log-entry
x-polis-date: 2026-12-13T17:50:00Z
x-polis-kind: Decision
x-polis-issues: [137]
---

The merge queue mutates only the lines that differ from the base of the merge group (issue #137): the full mutation run took 53 min per shard with trade and runners waited up to 50 min, past the hour of the queue. The pull request still mutates every line; in the queue the ratchet reports only rises. See „mutation tests“ in [Code checks](/ops/code-checks.md).
