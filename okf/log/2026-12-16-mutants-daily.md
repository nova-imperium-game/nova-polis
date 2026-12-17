---
type: log-entry
x-polis-date: 2026-12-16T22:30:00Z
x-polis-kind: Decision
x-polis-issues: [173]
---

The complete mutation run is daily and on demand instead of in every pull request and every push to main (owner, 2026-12-16, issue #173): the pull request runs no mutants, the merge queue keeps the changed lines only, and a release needs a green complete run on its commit. The eight shards held a runner about 300 minutes per pull request run, everything else about 28. The runner minutes per CI run now have a budget that may only fall ([Code checks](/ops/code-checks.md)).
