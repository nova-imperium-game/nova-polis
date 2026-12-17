---
type: Report
title: Nightly quality review 2026-12-17
description: Code-quality review of the PRs merged 2026-12-16 (cohesion, duplication, architecture fit), the interactions between them, and the issues and fixes it produced. Input for the weekly pattern analysis.
tags: [review, nacht-review, quality]
status: draft
generated: { by: "agent:claude", at: "2026-12-17T05:30:00Z" }
sources:
  - { id: nova-polis-767, resource: "https://github.com/nova-imperium-game/nova-polis/issues/767" }
---

Owner's standing order of 2026-12-16: each night, review every PR merged
to `main` in the last 24 h separately, then one pass over the
interactions between them; small clear fixes as an own PR with auto-merge,
larger findings as issues with the label `nacht-review`. First run, so the
window is 2026-12-16 00:00 UTC to 2026-12-17 04:00 UTC: 24 PRs, about
37,000 changed lines. Each PR was reviewed with the code-review skill
(medium); the interaction pass read only PR summaries and changed public
items (pub fns, events, window keys, action codes). Nothing was run except
the tests of the fixes. The security side of the same night is in the
sibling report of thread "Nacht-Review Sicherheit 17.12." (#740-#748).

## Per PR

| PR | Topic | Result |
|---|---|---|
| #156 | load run, snapshot without round lock | lock-order deadlock, newer snapshot labelled older → #769 |
| #135 | Dyson swarm on the map | path collides with system, covers the star → #776; window reads stored world → #775 |
| #152 | cost check | callgrind timing, redirect, no leader wait, copy counter gaps → #778 (zero cost: #373) |
| #151 | OKF v0.3 gate | `!` in text read as YAML tag → fixed in #768 |
| #133 | fleets part 1 | outcome order, ring losses reset, new ships, unreachable windows, sim ring loop → #772 (second attacker: #498) |
| #145 | study §91 | red e2e tests can never turn green → #781 |
| #161 | battle orders, allied defence | defence value ignores guests, guest reports, two battles per place → #772; pick rule → #776; window leak: #483 |
| #158 | houses mood (B5) | contested penalty, mood scale, reunion → #774; removed param → #770/#365 |
| #160 | trade after Silk & Silver | snapshot key change → #770; commissions, monopoly, bent, self-grant → #773 (#508, #511) |
| #159 | republic and feast | tie-break, sim heir order → #774 |
| #162 | Kunsthandwerk | no finding |
| #129 | ground war (B9) | fortress, side strength, cover cap, stance → #771 (empty army: #514) |
| #164 | storm in real rounds | onset not a rule, strength, stage, stored world → #775 |
| #163 | republic toll and post | no finding |
| #166 | swarm feeds, Soziales | share payment, relight → #773/#775 (friend reach: #497) |
| #155 | letters of credit, futures | embargo via old offers → #773 (unload #360, conquest #512, fixes #748) |
| #171 | Kreditgeber | covered by #740, #748 |
| #176 | admin surface | link hosts, dead /gm links, overview counts → #777 (security parts #748) |
| #178 | Renovate | group, limits, 0.0.x → #780 (auto-merge without review: #744) |
| #174 | way of working | Dependabot rule contradicts dependency-updates → #781 |
| #422 | requirements part 2 | no finding |
| #341 | next-work | gh state not lowercased → fixed in #768 |
| #270 | play-test rounds | median ≤ 0 outlier → fixed in #768; ties → #781 |
| #408 | requirements part 1 | cut texts, rejected entries open → #779 |

## Interactions

Filed as #782:

- **A world changing hands.** #129 is the first rule that changes owners
  in play; #160, #159, #164, #166, #171 and #158 added more readers that
  resolve the owner at creation or read it live without hearing of a
  change. Extends #512; direction is one "world changed hands" event.
- **Two battle engines.** Fleets (#133/#161) and ground (#129) each bring
  a battle loop, forecast, `Stance` enum, window keys and action-code
  prefix; both had the same bug classes the same day. Direction: a shared
  battle core.
- **Mood contract.** Houses moved onto the politics mood scale (#158)
  while their thresholds and the feast weight (#159) stayed on the old one.
- **Sim bots and new refusals.** #159 and #133 add refusals the bots keep
  hitting; the play-test report (#270) reads refusal counts.

## Patterns for the weekly analysis

- **Stored format without migration** happened twice in one day (#160
  snapshot keys, #158 removed param), after #365 had named it. #770 asks
  for a format version and a CI check.
- **`round.world` vs `round.world_now()`** in windows twice (#164, #135).
  An architecture test would catch it.
- **Derived state not settled at its moment** (#164 onset, #166 relight)
  is the #357 family again.
- **Buttons or links to windows and routes that do not exist** (#133
  Belagern and Werft tab, #176 /gm): a check that every `data-open` key
  and every admin link has a registered target.
- **Window tests miss port and host splits** because cookies on 127.0.0.1
  are shared across ports (#176).

## Fixes and issues

- Fix PR #768 (issue #767): play-test median ≤ 0, next-work gh state,
  okf-check tag regex.
- Issues: #769, #770 (hoch); #771-#779, #782 (mittel); #780, #781
  (niedrig). Duplicates of the legacy review (#347-#516) and of the
  security review (#740-#748) were not filed again.
