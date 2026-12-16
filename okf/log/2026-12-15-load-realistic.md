---
type: log-entry
x-polis-date: 2026-12-15T23:30:00Z
x-polis-kind: Decision
x-polis-issues: [123]
---

Claude makes the load run realistic (B6 follow-up, issue #123): every player has a mission open from the start and half of them are in guilds of 20. The run was red (tick p95 1,947 ms); the mission journals are now shared between world copies (copy on write), and the world leader writes its snapshot into its own table without holding the round, so actions no longer queue behind a 2 MB write. Locally green again (tick 34 ms, actions 31 ms). Limits unchanged. See [HA](/architecture/ha.md).
