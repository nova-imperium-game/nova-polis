---
type: Architecture
title: Two surfaces, two ports - the game and the administration
description: One server process with two ports - the players' port and the administration's port for admin and game master - behind two subdomains; the admin panel with overview, Protokoll and accounts; setup behind NPM Plus.
tags: [architecture, admin, security, deployment]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T22:00:00Z" }
sources:
  - { id: nova-polis-170, resource: "https://github.com/nova-imperium-game/nova-polis/issues/170" }
  - { id: nova-polis-168, resource: "https://github.com/nova-imperium-game/nova-polis/issues/168" }
---

# Decisions of the owner

* **[E]** The admin panel is its own surface, not part of the game; an
  admin account is no player account. Players see the game, game masters
  their surface, admins theirs; an admin can switch to the game masters'
  tools. The main view is tables and overviews to see quickly everything
  that happened (owner, 2026-12-16, #170).
* **[E]** The administration has its own subdomain behind a reverse proxy
  such as NPM Plus, with no path rewriting (owner, 2026-12-16, #170).
* **[E]** One server process opens two ports: players on one, admin and
  game master on the other, which is specially secured; the operator can
  add own measures there (owner, 2026-12-16, #170).

# Built (#170) **[V]**

* **`polis:serve`** runs the framework's server on `SERVER_PORT` (players)
  and, in the same process, a second listener on `POLIS_ADMIN_PORT`
  (required). Every request of the second port carries the axum extension
  `Surface::Admin`; no client can set it (no header, no host name).
* **Middleware `surface`** (`server/src/http/surface.rs`, in the web
  group): on the players' port `/admin…` and `/gm…` do not exist (404) and a
  logged-in admin or game master is sent to `POLIS_ADMIN_URL` (403 without
  it); on the administration's port a logged-in player gets 403, and every
  answer carries `cache-control: no-store`, `x-frame-options: DENY`,
  `content-security-policy: frame-ancestors 'none'`,
  `referrer-policy: no-referrer` and `x-robots-tag: noindex, nofollow`.
  Login pages and, for the game masters' player view (#168), the game's
  read pages pass on both ports.
* **Plain `serve`** serves one port with everything, as before: for
  development and the tests. Production runs `polis:serve`.
* **Sessions:** the session cookie has no `Domain`, so the browser keeps
  one cookie per subdomain; a player's session never reaches the
  administration's host.
* **Two surfaces, not one:** the administration is `/admin` (this page);
  the game masters' surface is `/gm` (#168). Each links to the other
  („Spielleitung“, „Verwaltung“). Where an account lands after the login is
  built by #168 (admin `/admin`, game master `/gm`).

# The admin panel **[V]**

* Side bar with two groups: Überblick (Übersicht, Protokoll, Konten) and
  Runde (Zahlen, Einladungen, Uhr, Runden), plus „Spielleitung“.
* **Übersicht** (`/admin`, start page): the round and the clock; six
  numbers over the window `admin.overview_window_ms` (wall clock): players
  with a realm, players active, player actions, changes of admins (reads
  and exports left out), interventions of game masters (`audit_entries`
  role `gm`), open invitations; each number links to its table. Player
  actions per hour for `admin.overview_hours` hours as bars with a table
  view; the newest `admin.overview_rows` interventions and player actions.
* **Protokoll** (`/admin/protokoll`): admin entries and player events in
  one list, filtered on the server by role, who, start of the action, text
  and days (UTC), paged by `admin.log_rows`; „Als CSV herunterladen“
  (`/admin/protokoll/export`, `;`, at most
  `admin.protocol_export_rows` lines, formulas defused) is logged as
  `admin.export` with its filter. Index `(round_id, created_at)` on both
  tables.
* **Konten** (`/admin/konten`): every account of the round with role,
  realm and seat, status, last action and actions in the window; sorted
  and filtered in the browser; links to the player file and to the game
  masters' view of the realm (`/gm/reiche/{seat}`).
* Green: `server/tests/admin_panel.rs`, `server/tests/surfaces.rs`,
  `e2e/admin.spec.ts`, `e2e/oberflaechen.spec.ts`.

# Behind NPM Plus

The proxy only points each subdomain at a port; nothing is rewritten.

1. Start the server: `SERVER_PORT=8000 POLIS_ADMIN_PORT=8001
   POLIS_ADMIN_URL=https://verwaltung.example.org polis-server polis:serve`
   (`APP_URL` is the players' site).
2. NPM Plus, „Proxy Hosts“ → „Add Proxy Host“ for the game:
   domain `spiel.example.org`, forward to `http://<server>:8000`,
   „Websockets Support“ on, SSL certificate with „Force SSL“.
3. A second proxy host for `verwaltung.example.org`, forward to
   `http://<server>:8001`, SSL with „Force SSL“. Extra protection is up to
   the operator here, such as an access list (allowed IP addresses or a
   basic-auth login) in „Access List“.
4. Do not expose port 8001 directly; only the proxy reaches it. The port
   listens on `POLIS_ADMIN_HOST`, by default `127.0.0.1` (nightly review
   2026-12-17, #748). If the proxy runs on another machine or in its own
   container, set it to an address only the proxy reaches, such as the
   Docker bridge address.

# Open **[U]**

* The study's further admin tabs: Fehler, gemeldete Nachrichten,
  Automatisierung, Mehrfachkonten, Servernachricht, Aufträge.
