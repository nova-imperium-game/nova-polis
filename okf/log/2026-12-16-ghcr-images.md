---
type: log-entry
x-polis-date: 2026-12-16T23:00:00Z
x-polis-kind: Code
x-polis-issues: [173]
---

Container images come from ghcr.io instead of Docker Hub (issue #173): gitleaks and sockudo from their own ghcr.io packages with the same digests, actionlint as the release binary from GitHub. Postgres and Redis are official images only on Docker Hub; the new workflow mirror-images.yml copies them weekly to ghcr.io, and the switch of CI to the copies follows once the first copy exists. The test scripts/images.test.ts lists the two images still waiting.
