---
type: requirement
title: "Pipeline-Gesundheit wöchentlich messen"
description: "Funktion des fertigen Spiels (Betrieb und Verwaltung): Pipeline-Gesundheit wöchentlich messen"
status: draft
generated: { by: "agent:claude", at: "2026-12-17T21:55:00Z" }
x-polis-id: "Sys/Pipeline-Gesundheit wöchentlich messen"
x-polis-system: "Betrieb und Verwaltung"
x-polis-issue: 789
x-polis-source: "Peter 2026-12-17 (#789, Folge von #173): Projekt-Chat"
---

# Pipeline-Gesundheit wöchentlich messen

System: Betrieb und Verwaltung. Requested by the owner in the project chat (owner, 2026-12-17, #789), follow-up of #173.

1. A weekly CI job „Pipeline-Gesundheit“ measures by script, deterministically: the files with the most merge conflicts (merge commits of pull request branches, `git show --remerge-diff`), how long pull requests wait in the merge queue (added to dequeued or merged), and how long CI runs take (runner minutes per run, wait for a runner, per job). Above a threshold per measure it opens or updates an issue.
2. As many checks as possible are deterministic scripts that an AI can also run locally.
3. The assistant uses these numbers regularly to decide how to cut run times, without loss of quality where possible.
