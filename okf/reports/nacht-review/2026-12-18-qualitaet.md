---
type: Report
title: Nightly quality review 2026-12-18
description: Code-quality review of the 56 PRs merged 2026-12-17 (cohesion, duplication, architecture fit), the interactions between them, and the issues and fixes it produced. Input for the weekly pattern analysis.
tags: [review, nacht-review, quality]
status: draft
generated: { by: "agent:claude", at: "2026-12-21T12:00:00Z" }
sources:
  - { id: nova-polis-861, resource: "https://github.com/nova-imperium-game/nova-polis/issues/861" }
---

Owner's standing order of 2026-12-16: each night, review every PR merged
to `main` since the last review separately, then one pass over the
interactions between them; small clear fixes as an own PR with auto-merge,
larger findings as issues with the label `nacht-review`. Window: 2026-12-17
04:00 UTC to 2026-12-18 02:30 UTC, 56 PRs (37 with code, 19 okf-only),
main at ba28e55. The run was interrupted after the reviews and finished on
2026-12-21; main had not moved in between. Each code PR was reviewed on its
own (code-review skill or the same review by hand from the diff), each
finding checked against main; the okf-only PRs were reviewed for
contradictions with the code, stale paths and duplicates. The interaction
pass read only PR summaries and changed interfaces. The security side of
the same night is in the sibling report (#846-#858); its findings were not
filed again.

## Per PR

| PR | Topic | Result |
|---|---|---|
| #181 | login, 2FA | admin/GM locked out when setup fails after the link is used → #866 (round of numbers: #854) |
| #800 | multiple accounts | watch numbers from the highest round id → #874; two clock reads → fixed in #862 |
| #561 | stages, menu | dead guild path, split stage tables, guide step → #867 |
| #828 | chart in own system, first world | front marks leak names, conquered workshops, map vs menu stage → #867 |
| #807 | Kommunikation gates | fleet windows offer refused actions, gate in live rounds → #867 |
| #766 | Gesetzesflut, Hofwirkung | old departures unreadable → fixed in #862; output share by hand, long flood, marshal pace, Kaltmark → #868 |
| #817 | hundreds of worlds | wall-clock KPI at its limit, O(worlds × sectors) → #868 |
| #793 | star kinds, belts | claim rule four times, button before opening, salvage rule in window, sim bot → #869 (yield after leaving: #857) |
| #827 | galaxy kinds, void | "next galaxy" twice → #869 |
| #308 | Ordal couplings | Bund for late realms, window wear formula, passage rule, texts, seeds → #870 |
| #801 | strike of the guild | end checked only in the pulse → #870; quorum text → fixed in #862 |
| #813 | Sternennetz | frozen shortfall, go_on copies start, silent stop, stored text → #871 |
| #830 | astrophages spread | old blights replay after deploy → #871; feature page → fixed in this PR |
| #836 | antidote shield | window not shield-aware, rule three times, cure on owner change → #871 |
| #798 | trade couplings | two models of trade corridors, regard recomputed → #872 |
| #821 | raid range, cooldown | `raid::fighters` left unused → #872 |
| #810 | route price, loops | G14 only at the defaults → #872; loop seats → test in #862 |
| #757 | security fixes 12-17 | lost credit world = embargo for good → #872 |
| #815, #826, #829 | e2e flakes | stale view during refetch, copied fast-forward, seed coupling → #873 |
| #157 | UX checks | wrong viewport → #873; write could lower the ratchet → fixed in #862 |
| #832 | requirements scripts | label lookup only for the study ratchet, three parsers → #874 |
| #837, #839 | test lists, study base | duplicate `readList`, hidden base error → fixed in #862; stale paths → fixed in this PR |
| #180 | CI restructure | ci-time counts okf-only runs, shard names → fixed in #862 |
| #796 | okf or code, code log | `okf-log page` duplicates → #874 |
| #768 | quality fixes 12-17 | outlier check skips median ≤ 0 → #874 |
| #819 | stars comparison | compile output in the summary → fixed in #862 |
| #802, #803, #787 | design rules, map card, prominence | `.seg` hides D5, action cap, main row, detail table, tokens → #875 |
| #788, #784, #805, #811 | | no finding |
| okf-only (#425, #477, #761, #763, #785, #786, #792, #799) | requirement files | twin E requirements, stale state in Sys bodies → #876; cut texts → #779 |
| okf-only (#686, #764, #783, #809, #834) | ops and requirement pages | stale paths and astrophage page → fixed in this PR; `.gitignore` → #862; Renovate regex, rejected candidates → #874 |
| okf-only (#795, #812, #814, #822, #823, #824, #825) | | no finding |

## Interactions

Filed as #877:

- **Server-wide numbers have no single home.** `account.*` from the newest
  running round (#181), `watch.*` from the highest round id (#800), the
  admin tabs write the admin's own round (#561 stage floor). Extends #854.
- **One concept, several call sites.** The stage (menu, map, floor, core
  gates), the political output share (#766 vs belts and guild fees),
  "next galaxy", trade corridors, the antidote shield: each new PR added
  another consumer instead of using one helper.
- **Owner change still wired per feature.** `first_world` workshops (#828),
  the cure of a blight (#836), credits (#757). Extends #782 and #850.
- **Test shortcuts skip the real paths.** `research::teach`, `StageFloor =
  LAST` in test rounds and direct guild inserts hid the dead guild path and
  the missing side effects. Same family as #849.

## Patterns for the weekly analysis

- **Rules copied into windows and sims** again (belt claim, salvage yard,
  wear, passage, regard preview, stage): the #849 pattern, now also in the
  simulation bots.
- **Stored formats without a default or migration** (#766 event payload,
  #830 old blights): #770 covers snapshots only; the event log has the same
  risk.
- **Numbers whose meaning depends on other numbers** (#810 loop boundary,
  #787 `reveal_full_px`): the admin panel accepts values that silently do
  nothing or reopen an exploit.
- **Wall-clock KPIs in a gate** (#817): flaky by construction on shared
  runners.
- **Docs follow folder moves late** (#837, #832): paths in testing.md,
  acceptance.md and way-of-working.md lagged by a day.

## Fixes and issues

- Fix PR #862 (issue #861), code: serde default for `Deed::Left.defected`,
  one clock reading per account mark, strike quorum text, loop-run seat
  test, `ux-score write` never lowers, study-trace base error and duplicate
  `readList`, ci-time okf-only runs and shard names, `!/okf/reports/` in
  `.gitignore`, quiet cargo in the daily stars job.
- This PR, docs: red-list and inventory folders in testing.md and
  acceptance.md, astrophage spread and shield in research-astronomy.md.
- Left for the owner: way-of-working.md still points the work loop at the
  deleted `ratchets/study-open.txt`; the line is an owner [E] and its text
  is a requirement fingerprint. `POLIS_ADMIN_HOST` (#757) is not yet in
  surfaces.md (the open security report PR #845 edits that page).
- Issues: #866 (hoch); #867-#875, #877 (mittel); #876 (niedrig).
