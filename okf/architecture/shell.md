---
type: Architecture
title: The shell of the game
description: The frame every system hangs into - menu, windows, the band „Braucht dich“ with its sheet, the stable handles data-n/data-a, and the registers a system joins with its own file (seeds, windows, actions, notices).
tags: [architecture, shell, frontend, windows, band, seeds, e2e]
status: draft
generated: { by: "agent:claude", at: "2026-12-16T22:40:00Z" }
sources:
  - { id: nova-polis-173, resource: "https://github.com/nova-imperium-game/nova-polis/issues/173" }
---

# Decision of the owner

* **[E]** Build the whole V3 study and everything worked out in the OKF,
  in parallel threads (owner, 2026-12-12). The shell is built first so the
  systems can hang into it side by side.

# Contract **[V]**

| Part | Game | Study |
|---|---|---|
| Menu button | button „Menü“ | `#menu-b` |
| Menu panel | `[data-menu-panel]`, entries `data-open="<key>"` | `.menu` |
| Window | `[data-window="<key>"]`, the last one is the newest | `#wins > *:last-child` |
| Action | an element with `data-n` (what) and `data-a` (on what) | the same |
| Band | `[data-lage]`, `[data-band-main]`, `[data-band-counter]` | `#lage`, `.lmain`, `.lcnt` |
| Sheet | `[data-lage-body]`, tabs `[data-lage-tabs]` | `.lbody`, `.ltabs` |
| Selection of the map | `[data-window="auswahl"]` | `#sel` |

* Window keys are those of the study (`boerse`, `tore`, `world:aur:bauen`).
* The menu holds the groups and windows of the study
  (`server/resources/js/shell/menu.ts`). A window no system has registered
  yet opens and says „Dieses Fenster ist noch nicht gebaut.“
* The shell handles `open`, `p6wgo` (world window), `lgo` (window of a
  notice) and `ldet` (the sheet as window `lage`) itself
  (`shell/actions.ts`); every other `data-n` is sent with its window to
  `POST /handeln`.

# Registers: a system registers itself in its own file **[V]**

Since #173 no register names a system: a system adds its own file to the
folder, and the register finds it by a scan of the folder (`server/build.rs`
for Rust, `import.meta.glob` in the browser). Two threads that each add a
system touch no common line; only the sorted `pub mod <system>;` line of the
folder's `mod.rs` remains, and a file without it fails the build. The
architecture test `crates/polis-arch/tests/registers.rs` keeps the registers
free of system names. The order is the frame first, then the files sorted by
name.

| What | Where the system puts it | Signature |
|---|---|---|
| Window view | its file in `server/src/game/windows/`: `pub const KEYS`, `pub fn view`, `pub fn action`, or one `pub const WINDOWS: WindowSystem` | keys exact or prefix ending in `:` |
| Window action | same file | `fn(Viewer, Action) -> Option<Result<Command, String>>`; the command goes through `game::play`, so it is logged |
| Window drawing | its file in `server/resources/js/windows/`: an exported `WindowDef[]` whose name ends with `Windows` | `WindowDef { key, prefix?, local?, title, render }`; a key registered twice fails at load |
| Notices of the band | its file in `server/src/game/windows/`: `pub fn notices` | `fn(&Round, PlayerId) -> Vec<Notice>`; build a notice with `..Notice::default()`; `details` unfold on a click, `button` labels its window button |
| Scenario seeds | its file in `server/src/game/seeds/`: `pub const SCENARIOS` and `pub async fn seed(id, &Seed)` | an id seeded by two systems fails a test |

* A scenario `szenario-<id>` seeds an admin and the player „Lea“ on seat 1
  (login `spieler`); `Seed::play` plays a command, `Seed::edit` sets the
  world directly for situations no command reaches quickly.
* The band shows the most urgent decision not put off, else the newest
  info not seen. „Später“ and „Zur Kenntnis“ are stored per account
  (`notice_marks`); a decision put off stays under „Braucht dich“.
* Remaining time reads in its largest unit („noch 13 Min“, „noch 5 h“,
  „noch 2 T“), game time.
* A window reloads its view whenever the round changes (the push of
  [Realtime](/architecture/realtime.md)).

# Porting the scenarios **[V]**

`e2e/scenarios.spec.ts` maps the places of the study to the handles above;
a selector of the study made only of `data-n`/`data-a` runs unchanged. Text
is compared as the study measured it, visible text without regard to case.
The map steps (`xy`, `hit`, `sys`, `ring`, `pt`, `#z-home`) belong to the
thread of the map.

# Sound **[V]**

* The window „Einstellungen und Konto“ (`konto`) holds the sound: music
  (made in the device from two tones), sound effects, three levels and
  „Alles stumm schalten“. Each device keeps its own setting
  (`localStorage`), as the study does; nothing goes to the server, so
  nothing is logged.
* The levels and the tones are numbers of the admin panel (`sound.*`); the
  window gets them with its view. Music is off until the player turns it
  on, because a browser plays sound only after a click.
* The battle view asks `effectsGain()` (`shell/sound.ts`) how loud its
  effects may be.
