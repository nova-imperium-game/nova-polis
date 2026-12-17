---
type: Report
title: Nightly security review of 2026-12-17
description: Security review of the 24 PRs merged to main from 2026-12-16 00:00 to 2026-12-17 04:00 UTC, each PR on its own plus one pass on their interactions; findings, issues and fixes.
tags: [security, review, nacht-review]
status: stable
generated: { by: "agent:claude", at: "2026-12-17T05:00:00Z" }
sources:
  - { id: nova-polis-748, resource: "https://github.com/nova-imperium-game/nova-polis/issues/748" }
x-polis-findings-new: 9
x-polis-issues-filed: [740, 741, 743, 744, 745, 748]
x-polis-fix-prs: [757]
---

# Scope

Merged to `main` between 2026-12-16 00:00 and 2026-12-17 04:00 UTC: 24 PRs, 21 with code. The okf-only PRs #174, #408 and #422 were skipped. 18 of the 21 PRs merged before the legacy review commit 337056c, so most findings there are already filed as `altbestand-review` issues. Each PR was reviewed on its own diff. The interaction pass saw only the PR summaries and the changed interfaces.

# Per PR

| PR | System | New findings | Already filed |
|---|---|---|---|
| #129 | Ground war | none | #483, #514, #511, #512, #361, #482, #489 |
| #133 | Fleets | none | #497, #483, #498, #512, #482, #511, #359 |
| #135 | Monuments | none (note 1) | none |
| #145 | Study §91 | none | none |
| #151 | OKF v0.3 CI | none | none |
| #152 | Cost check CI | none | #373 |
| #155 | Credits, futures | overdue debt never collected (#740) | #512, #360, #511, #482 |
| #156 | Snapshots without lock | none | #489 |
| #158 | Houses and mood | none | #506, #504, #365 |
| #159 | Republic, feast | none | none |
| #160 | Hanse trade | stock leak through refusal texts (#741); BuildPost probe (comment on #497) | #508, #511, #515, #510, #360, #507, #512, #489 |
| #161 | Battle orders | none | #483, #482 |
| #162 | Craft bent | none | none |
| #163 | Republic toll | none | #489 |
| #164 | Storm in real rounds | strength counts worlds behind the fog (#743) | none |
| #166 | Friends, swarm shares | none | #510, #497, #482 |
| #171 | Kreditgeber | forced loans from a lender (#740); lender stock shown (#741) | #360, #512, #485 |
| #176 | Admin panel, own port | admin port bound to the players' host, export filter logged unencoded, CSV TAB/CR, compose names `serve` (fixed in #757); export is a GET with an audit side effect (#745) | none |
| #178 | Renovate auto-merge | lock-file maintenance, action digests, laravel-rust patches auto-merge (#744, owner decision) | none |
| #270 | Play-test rounds | none | none |
| #341 | next-work script | none | none |

Note 1: on current main the swarm's map part shows which realms it feeds, which tells guild, friend and buyer ties to anyone who knows the system. The owner's spec says the map shows to whom it is released, so this is probably intended. Not filed.

# Interactions

* **Theft through a lost credit world** (#171 + #155 + conquest, mittel, confirmed in code). A realm borrows from a lender it picked on a front world, lets it fall, then repays from the conqueror's stock to its lender. Fixed in #757: a lost world pays nothing. The general owner change stays in #512.
* **Free swarm energy through a guild join** (#166 + guilds, niedrig). Joining needs no consent, so any realm in the system gets released energy without buying a share. Comment on #510.

# Issues and fixes

* Issues: #740 (credits, mittel), #741 (stock leak, niedrig), #743 (storm, niedrig), #744 (Renovate, mittel, frage-owner), #745 (export GET, niedrig).
* Comments: #497, #510, #512.
* Fix PR #757 (issue #748), auto-merge on green.
* The operator note on `POLIS_ADMIN_HOST` is added to [Two surfaces, two ports](/architecture/surfaces.md).

# Patterns for the weekly analysis

* Fog of war is still checked per window, not centrally (#483, #497 and #743 are new instances).
* The owner change of a world is not propagated, and each new system adds state that depends on it (#512: credits since #171).
* Player-to-player payments without the payee's consent appear again (#740 after #510).
