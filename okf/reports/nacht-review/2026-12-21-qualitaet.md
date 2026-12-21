---
type: Report
title: Nightly quality review 2026-12-21
description: Code-quality review of the PRs merged 2026-12-17 04:00 to 2026-12-18 02:21 UTC (runs of 19 and 20 December missed), the interactions between them, and the issues and fixes it produced. Input for the weekly pattern analysis.
tags: [review, nacht-review, quality]
status: draft
generated: { by: "agent:claude", at: "2026-12-21T13:30:00Z" }
sources:
  - { id: nova-polis-881, resource: "https://github.com/nova-imperium-game/nova-polis/issues/881" }
  - { id: nova-polis-882, resource: "https://github.com/nova-imperium-game/nova-polis/issues/882" }
---

Owner's standing order of 2026-12-16: each night, review every PR merged
to `main` separately, then one pass over the interactions between them;
small clear fixes as an own PR with auto-merge, larger findings as issues
with the label `nacht-review`. The runs of 2026-12-19 and 2026-12-20 did
not happen, so this run covers everything since the window of the
[review of 2026-12-17](/reports/nacht-review/2026-12-17-qualitaet.md):
56 PRs merged 2026-12-17 04:00 to 2026-12-18 02:21 UTC (36 with code, 20
okf-only; nothing merged after that until 2026-12-21 11:22, because the
CodeQL configuration kept PRs out of the queue, see #859). The report PR
of the last run (#783) was not reviewed. Each PR was reviewed with the
code-review skill (medium), small PRs and okf-only PRs by reading the
diff; every finding was checked again on `main` at ba28e55. The
interaction pass read only PR summaries and changed public items. 88
findings per PR, 7 from interactions.

## Per PR

| PR | Topic | Result |
|---|---|---|
| #181 | login, password, second factor | admin locked out during factor setup, old session wins, no migration, orphan round, no staff factor reset → #887; two security-only points handed to the security review |
| #766 | politics parts 1+2 (B4) | `Deed::Left` field without default → fixed in #886; flood window, estates exemption, herald, marshal, output cut → #888 |
| #817 | hundreds of worlds | sector KPI day vs tick and on wall clock, silent governor settlement → #888 |
| #561 | Einstieg part 1 | guide restarts after Kommunikation 1 → fixed in #886; guide ignores stage floor → #889; `stage.floor` without migration → #770 |
| #807 | Kommunikation gate (Forschung 1) | fleet window buttons before Kommunikation 1 → fixed in #886; gate covers three commands, floor vs gate → #889; stored commands refused → #770 |
| #813 | scholars' network (Forschung 2) | silent payment, zero-length steps, stuck goal → #889 |
| #828 | Einstieg part 2 | front marks of unknown worlds → fixed in #886; landing-stage battle marks, workshops → #889 |
| #830 | astrophages spread | stored `grown` without migration → #770 |
| #836 | antidote shields | warning for antidote holders → fixed in #886; mixed-owner blight → #782 |
| #827 | Himmelsorte | neighbour galaxy rule in two places, last galaxy → fixed in #886 |
| #793 | star kinds, belts | salvage bot reorder, claim button → fixed in #886; bot stuck on refused claim → #891; belt payout per stretch → #775 |
| #308 | Ordal couplings (B7) | delivery kept after holder change → fixed in #886; guild buys in uprising, later realms → #890; fog part → #483 |
| #801 | guild strike (B7) | gates shut after the strike's end → fixed in #886 |
| #798 | trade couplings Z01–Z07 | missing range (fixed by #821); plunder notice, foreign route as corridor → #890 |
| #810 | trade loops G14 | route income on global Kurs, loop bot → #890 |
| #821 | nest raid range | `fighters` test-only → fixed in #886; distance copy → #353 |
| #757 | security fixes 2026-12-17 | credit on a lost world → #782 |
| #800 | multiple accounts | mark failure fails the action → #887 (not a small fix: no server log to drop it into) |
| #811 | params per group | `build.rs` watched the deleted file, rebuilt every run → fixed in #886 |
| #787 | map prominence | quadratic dedupe → fixed in #883; token failure, slot → #891 |
| #803 | map card and quick menu | stale rows, pan under menu → fixed in #883; limits, viewport → #891 |
| #802 | design rules D2, D5 | D5 check silenced by `.seg` → #891 |
| #157 | UX checks | map target `handelswege` → fixed in #883; measuring size, exact ratchet, tempo tests → #892 |
| #180 | CI pipeline rules | daily run red on fewer missed mutants, release gate unenforced → #892 |
| #819 | Richtquarz star comparison | report-only step fails the daily run → fixed in #883 |
| #832 | requirements scripts | three script robustness fixes in #883; §67 acceptance lost, inheritance order → #892; empty base (fixed by #839) |
| #839 | study ratchet base | swallowed errors → fixed in #883 |
| #837 | test lists as folders | stale e2e comments → fixed in #883; stale okf → this PR |
| #796 | okf or code per PR | stale `okf-log` comment → fixed in #883 |
| #425, #477, #785 | requirements parts 3, 4, 9 | cut texts, rule names only → #779; positional ids, double decision → #892 |
| #686 | way of working | names removed `ratchets/study-open.txt` → this PR |
| #764 | acceptance review | names `tests/red-list.txt` → this PR; claims a scheduled task „Nova Polis Abnahme“ that project notes say cannot be created here (not verified) |
| #840, #859 | merged 2026-12-21 during this run | no finding; #859 runs CodeQL twice per run to satisfy two categories, which doubles its time |
| #761, #763, #786, #792, #799, #784, #805, #815, #826, #829, #788, #768, #795, #809, #812, #814, #822, #823, #824, #825, #834 | | no finding |

## Interactions

- **Refusals without disabled buttons** (#803 × #801, #798, #821, #793):
  the core refuses jumps during a strike, raids without rested fighters
  and early belt claims, while the window buttons stay enabled; since
  #803 the card makes them the main action → #891.
- **Round-wide events as a realm's stage** (#561 × #828, #830, #836):
  the global astrophage and storm triggers give every realm, a new one
  too, the full menu and map and end its guide → #889.
- **Dead guild path** (#561 × #807): stage „Erster Kontakt“ and the guide
  still allow a guild without Kommunikation 3, which #807 closed → #889.
- **Daily run as release gate** (#819, #832 × #180): the report-only star
  job and the missing PR labels on schedule can turn the daily run red
  and block a release while the alarm reports green → #892.
- **Proxy switch** (#800 × #181): `POLIS_TRUST_PROXY` re-keys the login
  and mail throttles too; documented for the account watch only → #887.
- **Contract moves without okf follow-up** (#837, #832 under #796):
  fixed in this PR.

## Patterns for the weekly analysis

- **Rule refusal without the button state**: a core refusal is added, the
  window's `enabled` stays; three PRs in one day.
- **Stored format without migration** again three times (#561, #807,
  #830) after #770 named it; #770 asks for a format version and a check.
- **Round-wide facts reused as per-realm triggers or gates.**
- **Same rule in several places** (neighbour galaxy, stage floor vs core
  gate vs menu); tests build impossible states instead of catching drift.
- **okf/code split**: a contract move needs a later okf PR that is easy to
  forget, and nothing checks okf/ for paths that no longer exist.
- **CI changes assume a PR event**: jobs added to the daily run silently
  become release gates and get no PR context.
