---
type: log-entry
x-polis-date: 2026-12-16T22:00:00Z
x-polis-kind: Decision
x-polis-issues: [170, 168]
---

The administration becomes its own surface on its own port (issue #170): the owner decided an own subdomain and one server process with two ports, players on one, admin and game master on the other ([Two surfaces, two ports](/architecture/surfaces.md)). `polis:serve` opens both; the admin panel gets a side bar, the start page „Übersicht“, a Protokoll filtered on the server with CSV export and the table „Konten“. The game masters' surface `/gm` is built in #168. Details are Claude's [V].
