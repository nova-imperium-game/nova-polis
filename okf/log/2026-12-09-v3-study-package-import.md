---
type: log-entry
x-polis-date: 2026-12-09T21:20:00Z
x-polis-kind: Decision and code
---

The owner (2026-12-09) handed over the full package of the v3 interface study and asked to put everything into this repository, so that it is the one source from now on.

* **[E]** (owner, 2026-12-09) The built page is not checked in; the build scripts use paths relative to the repository; outdated hand-over documents are left out.
* The sources, measures and tests of the package were already here byte for byte; the build from these sources gives exactly the published `full.html`. New are the media of the herald (`studie-v3/medien/`).
* **[V]** `build.sh`, `mk.sh`, `reg.sh`, the tests and the measures write to `studie-v3/build/` instead of `/home/user/work` and `/tmp`.
