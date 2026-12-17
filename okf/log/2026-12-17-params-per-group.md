---
type: log-entry
x-polis-date: 2026-12-17T17:40:00Z
x-polis-kind: Docs
x-polis-issues: [173, 811]
---

The numbers of the game move from the one file params.toml (13 merge conflicts between parallel threads) into one file per group in crates/polis-config/params/; build.rs reads the folder, refuses a group in a file of another name and a left-over params.toml (issue #173, [Numbers](/architecture/config.md)). The values are unchanged. Specification follows code pull request #811.
