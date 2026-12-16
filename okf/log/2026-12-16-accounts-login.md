---
type: log-entry
x-polis-date: 2026-12-16T23:30:00Z
x-polis-kind: Decision
x-polis-issues: [169]
---

Accounts log in with email and password (issue #169, [Accounts, login and the second factor](/architecture/accounts.md)). The admin invites by mail, the link sets the password; self sign-up opens behind a switch in the tab „Einladungen“; „Passwort vergessen“ mails a reset link; admins and game masters must set up an authenticator app with ten recovery codes, and the admin resets a lost factor by a mail with a fresh link (with the password it leads to the new factor). Mail goes out over the owner's SMTP server. Rate limits and the audit cover every step. The owner decided the switch, the real mail, SMTP, the kinds of second factor, the recovery and the separate address of a game master; the rest is Claude's [V]. Passkeys follow in a second step.
