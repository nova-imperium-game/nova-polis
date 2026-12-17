---
type: Specification
title: Multiple accounts
description: Detection of multiple accounts (Kat/L-10, issue #13) - one server-wide switch, salted address hashes, contacts between realms, an hourly sweep, cases in the admin tab „Mehrfachkonten“, no automatic suspension; what the operator must set up.
tags: [ops, admin, accounts, abuse, privacy]
status: draft
generated: { by: "agent:claude", at: "2026-12-17T18:00:00Z" }
sources:
  - { id: nova-polis-13, resource: "https://github.com/nova-imperium-game/nova-polis/issues/13" }
---

# Decisions

* **[E]** Build the whole study; Claude decides open points on the basis of
  existing decisions (owner, 2026-12-12 and 2026-12-16). Part 1 of Kat/L-10
  takes over the owner's decisions on multiple accounts in nova-imperium
  (#540 there), recorded in the „Geklärt“ comment of #13.
* **[V]** One server-wide switch „Erkennung von Mehrfachkonten“, off by
  default, kept across rounds, changed in the admin tab and audited. While
  it is off no contact is kept and no mark is written.
* **[V]** Addresses are kept only as an HMAC-SHA-256 hash with a secret salt
  of the server; the admin never sees an address.
* **[V]** A contact is an accepted command that reaches another realm
  directly: Börsenhandel, Termingeschäft, Kredit, Handelsroute, Angriff,
  Landung, Freundschaft. Espionage does not count (as in #540). The houses
  are led by the game, not by players, so their deals are no contact.
* **[V]** A pair with a contact and a shared address hash within the window
  is one case. **Nobody is suspended automatically**; the admin decides and
  closes a case with „Erledigt“.

# Built (PR #800) **[V]**

* `polis_core::contacts`: which command is a contact, computed on the world
  before the command applies, kept in the command's transaction.
* `server/src/game/account_watch.rs`: marks (one per account, minute and
  address hash, from every `POST /handeln` of a seated player, refused ones
  too), contacts, the hourly sweep (task `account-watch`, under a Postgres
  advisory lock, safe on several nodes), cases with first and last time, how
  often and the contacts. A new case is a `system` entry `account.case` in
  the Protokoll.
* Switch in table `server_settings` (`account_watch`); admin tab
  `/admin/mehrfachkonten` with the switch, the open cases and „Erledigt“,
  each write audited as `admin.write`.
* Admin numbers: `watch.window_days` (default 30) - how long marks and
  contacts count and are kept; `watch.case_days` (default 30) - how long a
  closed case is kept.
* Deleting an account deletes its marks and contacts and closes its cases.

# For the operator **[V]**

* **The scheduler must run.** `polis:serve` does not run it. Run
  `polis-server schedule:run` every minute (cron or a systemd timer), or
  `polis-server schedule:work` as its own process. Without it no case is
  opened and marks and contacts are never deleted after the window.
* **The salt file** `server/storage/app/address-salt` is made at the first
  start (mode 0600). An empty or broken file stops the start. Keep it on
  persistent storage and back it up: a new salt makes every kept mark
  unmatchable. It is never committed.
* **`POLIS_TRUST_PROXY`** (default off). Off: only the TCP peer counts and
  forwarded headers are ignored. On: the last `X-Forwarded-For` entry that is
  not the peer counts; `X-Real-IP` only when no `X-Forwarded-For` came. The
  proxy must set `X-Forwarded-For` itself (nginx
  `proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;`), exactly
  one proxy hop, and the players' port reachable only through it. Behind a
  proxy with the switch off all players share one address and every contact
  becomes a case.

# Open **[U]**

* Later parts of Kat/L-10: sharing of one account (device heuristic),
  shared connections confirmed by the admin, the proxy warning, change locks
  against Absprachen; on deleting an account the names in the audit lines of
  its cases become „(gelöscht)“.
