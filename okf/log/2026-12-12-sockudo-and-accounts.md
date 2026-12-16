---
type: log-entry
x-polis-date: 2026-12-12T13:00:00Z
x-polis-kind: Decision and code
x-polis-issues: [102]
---

The owner chooses Sockudo as the websocket server of production (issue #102): checked (MIT, monthly releases, Redis and NATS adapters, fan-out over two nodes tested), in `deploy/compose.yaml` and as a service of the e2e tests in the CI; Reverb stays for local development. Players get accounts by invitation of the admin, the first admin by `polis:start`. See [Realtime](/architecture/realtime.md) and [The first vertical slice](/architecture/first-slice.md).
