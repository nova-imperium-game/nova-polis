---
type: Architecture
title: Accounts, login and the second factor
description: Login with email and password, invitations by mail, self sign-up behind a switch, password reset, the second factor (authenticator app and recovery codes) that admins and game masters must have, rate limits and audit (issue #169).
tags: [architecture, accounts, login, security, mail, 2fa]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T23:30:00Z" }
sources:
  - { id: nova-polis-169, resource: "https://github.com/nova-imperium-game/nova-polis/issues/169" }
---

# Decisions of the owner

* **[E]** The admin panel switches between „only by invitation“ and „self
  sign-up too“ (owner, 2026-12-16, #169).
* **[E]** An invitation sends a real email; its link sets the password
  (owner, 2026-12-16, #169).
* **[E]** Mail goes out through an own SMTP server (owner, 2026-12-16, #169).
* **[E]** A game master always has a second factor. A passkey (with user
  verification) or an authenticator app (TOTP) counts; no SMS or mail codes
  (owner, 2026-12-16, #169).
* **[E]** After the loss of the second factor: ten one-time recovery codes;
  without them the admin resets the factor (logged). Never a fallback to
  the password or the mail alone (owner, 2026-12-16, #169).
* **[E]** The admin reset is a mail with a fresh link; the new second factor
  is set up only through it, not with the password alone (owner,
  2026-12-16 22:08, #169).
* **[V]** The factor link also asks for the password, so mail and password
  together lead to the setup; a session from before the reset is logged out.
  The link holds `account.invite_hours` and works once. A password reset by
  „Passwort vergessen“ does not open the setup either.
* **[E]** An address that a player account uses is not taken for a game
  master account (owner, 2026-12-16, #169).
* **[E]** Passkeys are supported (owner, 2026-12-16, #169; built in a second
  step).

# Decided by Claude **[V]**

The owner may decide otherwise (#169, „Geklärt“ comment).

* An address is unique over all accounts, stored trimmed and in lower case;
  an invitation, a sign-up or `polis:start` with a used address is refused.
* Admins need a second factor too (they have more rights than a game master).
* Links of mails work once and expire: invitation `account.invite_hours`
  (72), reset `account.reset_minutes` (60), confirmation of a sign-up
  `account.verify_hours` (24). Only the SHA-256 of a token is stored.
* A sign-up needs a confirmed address before the login. A sign-up with a
  known address tells the same as a fresh one and mails the owner of the
  address a note instead; „Passwort vergessen“ tells the same whether the
  address exists or not.
* Players may set up a second factor and remove it; admins and game masters
  cannot remove theirs.
* Rate limits: failed logins per address and IP and minute
  (`account.login_failures_per_minute`, 5), wrong codes per account and
  minute (`account.code_failures_per_minute`, 5), mails of sign-up and reset
  per IP and hour (`account.mails_per_hour`, 10).
* Passwords: at least `account.password_min_chars` (12) characters and at
  most `account.password_max_bytes` (72) bytes, because bcrypt reads no more.
* The TOTP secret is stored encrypted with the application key; a step is
  accepted once (RFC 6238, 5.2); `account.code_skew_steps` (1) steps of
  30 s either way. Recovery codes are UUIDs, stored as SHA-256.
* The numbers of the login are those of the newest running round (the login
  comes before the account and its round).
* The permanent login link is gone. It stays for the test seeds only and
  answers 404 where `POLIS_TEST_SEED` is off. `polis:start <name> <email>`
  mails the first admin the link to set a password.
* Mails go out in the background (`send_background`, no queue worker yet):
  `log` locally and in tests, `smtp` live with `MAIL_HOST`, `MAIL_PORT`,
  `MAIL_USERNAME`, `MAIL_PASSWORD`, `MAIL_ENCRYPTION` (`tls`, `starttls`,
  `none`) and `MAIL_FROM_ADDRESS`. A mail lost by a restart is sent again
  from the admin panel („Neu senden“) or by „Passwort vergessen“.
* Links of admins and game masters point to `POLIS_ADMIN_URL` (the
  administration site of the thread „Eigenes Admin-Panel“), else `APP_URL`.
* Everything is in the audit of the round: `account.invite`,
  `account.invite_again`, `account.password`, `account.reset_mail`,
  `account.reset`, `account.signup`, `account.signup_known`,
  `account.verify`, `login`, `login.failed`, `login.code`, `login.recovery`,
  `login.code_failed`, `logout`, `factor.setup`, `factor.remove`,
  `factor.reset`, `factor.link`, `login.no_factor`; the switch is a `settings.change` of `account.self_signup`.

# How it is built **[V]**

| Part | Where | Tests |
| --- | --- | --- |
| Tokens, password rule, numbers | `server/src/auth/mod.rs` | unit tests there |
| Links by mail | `server/src/auth/links.rs`, table `account_links` | `server/tests/accounts.rs` |
| TOTP and recovery codes | `server/src/auth/totp.rs`, `factors.rs`, tables `second_factors`, `recovery_codes` | RFC 6238 vectors, `server/tests/accounts.rs` |
| Mails and SMTP | `server/src/mail/`, `resources/views/mail/` | `server/tests/accounts.rs` |
| Login, code, logout | `server/src/http/handlers/login.rs` | `server/tests/accounts.rs`, `e2e/konto.spec.ts` |
| Password, sign-up, factor pages | `password.rs`, `signup.rs`, `factor.rs`, `resources/js/pages/Konto/` | same |
| Admin: invite, again, reset, switch | `admin/invitations.rs`, tab „Einladungen“ | `server/tests/accounts.rs`, `e2e/admin.spec.ts` |

Between password and second factor the session holds the account for
`account.pending_minutes` (5); only then `auth.login` runs, so an admin or
game master is never logged in without the second factor. The admin panel
also sends an admin without one to the setup.

# Open **[U]**

* Passkeys (WebAuthn with user verification) as second factor and as login
  without a password: the second step of #169.
* Admin and game master log in only on the administration port, players
  only on the game port, once the surface of the thread „Eigenes
  Admin-Panel“ is on main.
* A queue worker would retry failed mails; today a failure is only logged.
* One address can hold only one account, so a person cannot play two lines
  of rounds at once.
