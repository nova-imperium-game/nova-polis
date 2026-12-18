# Nova Polis

A space strategy game in Rust (Laravel for Rust) with a React frontend, grown
out of the V3 study of Nova Imperium. Talk to the owner (Peter) in German; code
and OKF are English, the game interface German.

The decisions are an OKF bundle in `okf/`. Load only what the task needs.

- Entry point: `okf/index.md`; legend (E/V/U) in `okf/overview.md`
- Architecture: `okf/architecture/system.md`; numbers and admin:
  `okf/architecture/config.md`; tests first and the red list:
  `okf/architecture/testing.md`
- Requirements: content one file each in `okf/requirements/` (list
  `okf/requirements/index.md`), status in its GitHub issue (label
  `anforderung`), test mapping in `tests/study-trace/<system>.json`
- Checks and ratchets: `okf/ops/code-checks.md`; working rules and checks
  before a commit: `okf/ops/working-rules.md`
- Laravel for Rust notes: `server/.agents/skills/`
- The study (reference until replaced): `studie-v3/README.md`,
  `okf/features/v3-study-status.md`
- Open points: `okf/open-points.md`; update log: `okf/log/<date>-<name>.md`
