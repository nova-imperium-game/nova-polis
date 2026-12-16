---
type: log-entry
x-polis-date: 2026-12-14T23:30:00Z
x-polis-kind: Decision
x-polis-issues: [146]
---

Claude makes the mutation shards faster without testing fewer mutants (issue #146): incremental builds without debug info cut the build per mutant from 8.6 s to 2.4 s with the same outcome (28 mutants of `ordal.rs`, 164 s to 71 s) [V]; a shard takes over the outcome of an earlier run on identical inputs; a shard cut off midway fails. Random subsets and `--in-diff` in the pull request were dropped, as a surviving mutant could pass. See [Code checks](/ops/code-checks.md).
