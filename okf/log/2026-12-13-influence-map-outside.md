---
type: log-entry
x-polis-date: 2026-12-13T02:30:00Z
x-polis-kind: Decision
x-polis-issues: [124]
---

Influence and the power from outside are on the map (issue #124, build plan B5): a picked system shows its shares and decisions in the window `auswahl` ([Influence along corridors](/features/influence.md)), and [The power from outside](/features/power-from-outside.md) is a target with strength, arrival and the way to the missions. All details are Claude's [V].

The mutation tests run in four shards, taken unchanged from the B6 pull request, because a full run takes about two hours and the merge queue waits one.

The cache of the houses now keeps one moment per realm, so a view walks only the realms with something due; one global moment let the load run swing between 27 and 475 ms (p95) with the random universe.
