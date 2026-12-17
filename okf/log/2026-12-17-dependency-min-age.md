---
type: log-entry
x-polis-date: 2026-12-17T13:45:00Z
x-polis-kind: Decision
x-polis-issues: [744]
---

Lock file maintenance, action digests and laravel-rust patches keep merging by themselves, but every automatic update must be at least 3 days old (issue #744): Renovate holds branches until the age is reached and passes the age to npm and Cargo for lock file maintenance ([Dependency updates](/ops/dependency-updates.md)).
