---
type: Policy
title: Dependency updates through the merge queue
description: How Renovate updates of nova-polis merge by themselves through the merge queue without crowding out the feature pull requests - groups, weekly window, limits, majors by hand, security pull requests (issue #177).
tags: [ci, renovate, dependencies, merge-queue]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T22:30:00Z" }
sources:
  - { id: nova-polis-177, resource: "https://github.com/nova-imperium-game/nova-polis/issues/177" }
---

Renovate (`renovate.json`) proposes every update of Cargo, npm, GitHub
Actions, Node and the images of the CI. Nothing merges past the merge queue:
the ruleset of main has no bypass, and an automatic merge is GitHub's
auto-merge, which puts the pull request into the queue once the CI Gate is
green (`platformAutomerge`).

* **[E]** Patch and minor updates merge by themselves, through the merge
  queue only and without crowding out the auto-merges of the feature pull
  requests (owner, 2026-12-16, #177).
* **[E]** Major updates are done by hand, as in nova-imperium: no pull
  request before its box in the Dependency Dashboard is ticked, never
  auto-merge (owner, 2026-12-16, #177). A minor update below 1.0 counts as
  a major one (owner, 2026-11-18).
* **[V]** One pull request per ecosystem and week (Rust, JavaScript, CI and
  images, plus lock file maintenance), so a broken update of one ecosystem
  does not hold back the others and the queue sees about four extra entries
  a week.
* **[V]** Window Sunday 00:00-05:59 UTC (`schedule`): the fewest CI runs of
  nova-polis and nova-imperium fall into the early hours (count of the runs
  2026-12-09..16), and on Sunday the threads open the fewest feature pull
  requests. Renovate opens and updates its branches only inside the window;
  auto-merge is switched on when the pull request is opened, so the pull
  request enters the queue as soon as its CI is green, which may be after
  the window (`automergeSchedule` does not apply to platform auto-merge).
* **[V]** At most 4 open Renovate pull requests and 2 new ones per hour
  (`prConcurrentLimit`, `branchConcurrentLimit`, `prHourlyLimit`); a release
  must be 3 days old (`minimumReleaseAge`).
* **[V]** Security pull requests (from the Dependabot alerts of the
  repository) come at once, outside the window, carry the label `security`
  and do not merge by themselves: Renovate applies `vulnerabilityAlerts` over
  every package rule (`force`), so a security fix that is a major update
  could not be held back by update type.
* **[V]** Renovate opens all update pull requests; Dependabot only supplies
  the alerts. Two bots for the same packages would open each update twice.

Settings only the owner can change (repository and organization): the
Renovate app must be installed for nova-polis, and the Dependabot alerts of
the repository must be on for the security pull requests; Dependabot
security updates stay off.
