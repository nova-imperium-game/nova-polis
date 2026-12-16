---
type: log-entry
x-polis-date: 2026-12-13T13:50:00Z
x-polis-kind: Decision
x-polis-issues: [117]
---

Claude splits the mutation tests into eight shards with 60 s test time per mutant [V], so that a run fits the hour of the merge queue (issue #117, PR of build plan B3). One test of the round log played a whole busy round (68 s per mutant of `polis-sim`); it now plays the small round. See [Code checks](/ops/code-checks.md).
