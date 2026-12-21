---
type: requirement
title: "Punkte je Reich in den Regeln"
description: "Funktion des fertigen Spiels (Runde und Ende): Punkte je Reich in den Regeln"
status: draft
generated: { by: "agent:claude", at: "2026-12-21T11:40:00Z" }
x-polis-id: "Sys/Punkte je Reich in den Regeln"
x-polis-system: "Runde und Ende"
x-polis-issue: 863
x-polis-source: "Bot-Testrunden #731 und #843 (wöchentliche Auswertung, Regel #182): Regeln kennen keine Punkte"
---

# Punkte je Reich in den Regeln

System: Runde und Ende. Found by the weekly bot play-tests #731 and #843 (#182): `World::score` always answers `None`, so winners, balance between strategies, outliers and stagnation cannot be measured (KPIs `sim:catch-up`, `sim:no-dead-strategy`, `sim:no-runaway`).

1. The rules compute a score for every realm at any moment, deterministically from the state of the world.
2. Every weight is an admin number.
3. What the score is made of is open: the owner decides or the study gives it; it is the base of Highscore, Erfolge (#672).

Built in pull request #794 (part of #453, Gap G8: score from built resources, research and ships); no second build.
