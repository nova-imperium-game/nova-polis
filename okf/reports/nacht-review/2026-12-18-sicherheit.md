---
type: Report
title: Nightly security review of 2026-12-18
description: Security review of the 56 PRs merged to main from 2026-12-17 04:00 to 2026-12-18 02:30 UTC, each PR on its own plus one pass on their interactions; findings, issues and fixes.
tags: [security, review, nacht-review]
status: stable
generated: { by: "agent:claude", at: "2026-12-18T03:00:00Z" }
sources:
  - { id: nova-polis-846, resource: "https://github.com/nova-imperium-game/nova-polis/issues/846" }
x-polis-findings-new: 9
x-polis-issues-filed: [846, 853, 854, 855, 856, 857, 858]
x-polis-fix-prs: [847]
---

# Scope

56 PRs were merged to `main` between 2026-12-17 04:00 and 2026-12-18 02:30 UTC. 36 of them change code. The 20 okf-only PRs were skipped: #425, #477, #686, #761, #763, #764, #783, #785, #786, #792, #795, #799, #809, #812, #814, #822, #823, #824, #825 and #834. Each code PR was reviewed on its own squash diff. The interaction pass saw only the PR summaries and the changed interfaces. The run was interrupted from 2026-12-18 02:50 to 2026-12-21 11:00 UTC. `main` had not moved in that time, so the findings still hold. The next run starts its window at 2026-12-18 02:30 UTC.

The `security-review` skill would not start in a detached clone, because its first step needs `origin/HEAD`. The reviewers applied its method by hand to `git diff <sha>^ <sha>`.

# Per PR

| PR | System | New findings | Already filed |
|---|---|---|---|
| #181 | Login, second factor | 6-digit code only limited per minute (fixed in #847); confirm link works on a plain GET (#855); login numbers of the newest round apply to all rounds (#854) | #487, #745 |
| #800 | Multiple accounts | `POLIS_TRUST_PROXY` trusts every peer, app-wide (#853); guild and swarm transfers are not contacts (#858) | #510 |
| #813 | Scholars' network | automatic research pays from a lost capital (fixed in #847) | #512 |
| #757 | Last night's fixes | futures pay the conqueror, the sibling of the credit fix (fixed in #847) | #512 |
| #798 | Trade couplings | one trade route contests a rival's home system (#856) | #482, #497, #506 |
| #793 | Star kinds, belts | belt yields forever after the salvage ship leaves (#857) | #482 |
| #828 | Einstieg part 2 | none | #483 (comment) |
| #180, #796 | CI | a move into okf/ counts as okf-only (fixed in #847) | #491, #493 |
| #308, #801 | Ordal, strike | none | #483, #497, #499, #512 (comment) |
| #766 | Politik | none | #482, #511 |
| #784 | Renovate age | none | #744 |
| #815, #837 | Tests, lists | none | #489, #373 |
| #157, #561, #757, #768, #787, #788, #802, #803, #805, #807, #810, #811, #817, #819, #821, #826, #827, #829, #830, #832, #836, #839 | various | none | none |

Notes, not filed:
* #561: the stage gate exists only in the UI. `/fenster/{key}` and `/handeln` do not check the stage. This looks intended (progressive disclosure), because the rules keep their own preconditions.
* #801: the holder alone sets the guild price, so the holder can trigger a strike that shuts the main guild's gates for everyone. This is an owner question on design, not a security issue.
* #811: all 863 numbers are the same before and after the split (range, default, live).

# Interactions

* **Spoofed client address** (#800 + #181, mittel). Behind `POLIS_TRUST_PROXY` a client that reaches the players' port directly picks its address. That bypasses the per-IP login and mail limits and lets a player steer the account watch. Filed as #853 (owner question on the production proxy setup).
* **Admin second factor** (#181 + #800, mittel). The code limit was the only brake once a password leaks, and with #853 the password step costs nothing. The hourly cap is fixed in #847. That one round's admin can loosen the limits for every round is #854.
* **Stale capital pointer** (#813 + #757 + #828, mittel). `Universe::grant` resets `first_world` but not `players.capital`. Research, futures and the lender's share all paid with a conqueror's stock. Fixed for those three paths in #847; the general fix stays in #512.
* **Remote griefing through influence** (#798 + #766, mittel). An unasked trade route makes a rival's home contested, and since #766 contested lowers output and court loyalty. Filed as #856.
* **Seeding reach** (#181 + #800 + #561 + #180, mittel if seeding is on). `may_seed` now also guards permanent login links and seeded admins with the second factor marked as set up. Comment on #489.
* **CI gate** (#180 + #796 + #832, niedrig). Rename trick fixed in #847. `owner-review` still lifts all ratchets; comment on #493.
* **Account watch blind spots** (#800 + #181 + #510, niedrig). Free sign-up plus uncounted guild transfers. Filed as #858.
* Checked, no finding: mail links use the configured `APP_URL`/`POLIS_ADMIN_URL`, not the request host, so reset links cannot be poisoned. GM routes do not exist yet, and login already forces the second factor on game masters.

# Issues and fixes

* Fix PR #847 (issue #846), auto-merge on green: hourly cap on second-factor codes (`account.code_failures_per_hour`, default 20); research, futures and lender payouts only on worlds the payee owns; `--no-renames` in the okf-only check and pr-shape.
* Issues: #853 (trusted proxies, mittel, frage-owner), #854 (login numbers per round, niedrig, frage-owner), #855 (GET confirm, niedrig), #856 (trade-route influence, mittel, frage-owner), #857 (belt yield, niedrig), #858 (account watch, niedrig, frage-owner).
* Comments: #483, #489, #493, #512.

# Patterns for the weekly analysis

* Global switches whose reach is wider than the feature they are documented for (`POLIS_TRUST_PROXY`, `may_seed`, round-scoped `account.*`).
* The owner change of a world is still not passed on (#512). This batch adds four new cases: research, futures, the lender's share and the Ordal state.
* Influence or reach derived without consent or fog (#497, #506, now #856).
* New event types go to the public round feed by default (#482: #766, #798, #793).
* Fixes that close only one sibling path (#757 covered credits but not futures).
* CI checks that skip or fail open on unusual input (#373 family); #839 is a good fail-closed example.
