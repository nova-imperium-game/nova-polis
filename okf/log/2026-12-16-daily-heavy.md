---
type: log-entry
x-polis-date: 2026-12-16T23:50:00Z
x-polis-kind: Decision and code
x-polis-issues: [173]
---

CodeQL and the load run (p95 and failover) leave the pull request and the merge queue; they run on main and in the daily complete run, which now calls the whole CI next to the complete mutation run (owner, 2026-12-16, issue #173). The cost check stays in every run. A release needs a green daily run on its commit ([Code checks](/ops/code-checks.md)).
