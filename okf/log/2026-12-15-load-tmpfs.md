---
type: log-entry
x-polis-date: 2026-12-15T08:30:00Z
x-polis-kind: Decision
x-polis-issues: [146]
---

Claude puts the data of Postgres in the load run on tmpfs (issue #146): the red load runs came from stalls of synced writes on the runner's disk (up to 156 ms, iowait 20 %) while every action commits under the lock of its round, not from the code or a slow processor (busy 35 to 57 %, no steal). Limits and load stay; the job names the runner's processor. See [HA](/architecture/ha.md).
