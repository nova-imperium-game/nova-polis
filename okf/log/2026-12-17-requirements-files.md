---
type: log-entry
x-polis-date: 2026-12-17T15:00:00Z
x-polis-kind: Decision
x-polis-issues: [179]
---

The owner decides (issue #179) that every requirement is one OKF file under [okf/requirements/](/requirements/index.md) with its content, and one GitHub issue with its status: labels, part pull requests with „Part of #N“, the acceptance closes it. Claude migrates the 420 requirements of the study matrix and adds the 112 functions of the game discussed with the owner (including price scaling, the GM surface with impersonation, the admin panel on its own port, passkeys and 2FA, tickets, the maintenance CLI and the security and code reviews). The test mapping stays in `tests/study-trace.json`; the board from the issues is a report, not a gate. See [Tests first](/architecture/testing.md).
