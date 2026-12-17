---
type: Architecture
title: The map
description: The map of the game in React and WebGL2 - seamless zoom, hand camera, flights, the hit test, rule D26, the stable handles for the tests the universe with fog and the registers of the systems (issue #108).
tags: [architecture, map, webgl, frontend, tests]
status: draft
generated: { by: "agent:claude", at: "2026-12-17T16:30:00Z" }
sources:
  - { id: nova-polis-94, resource: "https://github.com/nova-imperium-game/nova-polis/issues/94" }
  - { id: nova-polis-386, resource: "https://github.com/nova-imperium-game/nova-polis/issues/386" }
  - { id: nova-polis-194, resource: "https://github.com/nova-imperium-game/nova-polis/issues/194" }
---

# Decisions of the owner

* **[E]** The map is React with WebGL (owner, 2026-12-11, #94: proposals
  accepted).
* **[E]** Rule D26: a field of a map is at least 24 px, on touch 44 px
  (owner, 2026-12-10).
* **[E]** Everything on the map is clickable; no overlays on the map
  (owner, 2026-12-09, [Working rules](/ops/working-rules.md)).

# How it is built **[V]**

| Part | Where |
|---|---|
| What the map shows (galaxies, systems, worlds; one list per player) | `polis_core::chart` (`Chart`, `ChartObject`) |
| The map from the universe of the rules, with fog; marks of the systems | `polis_core::chart::chart`, `MARKS`, numbers `chart.*` |
| The prop `chart` of the game page with the numbers `map.*` | `server/src/http/handlers/game.rs` (`chart_view`) |
| Scene, levels of detail, hit test | `server/resources/js/map/scene.ts` |
| Camera: zoom, hand, glide, flight | `server/resources/js/map/camera.ts` |
| WebGL2 renderer | `server/resources/js/map/renderer.ts` |
| Component, input, names, handles | `server/resources/js/map/Karte.tsx` |
| The map in the shell, the window `auswahl` | `server/resources/js/map/MapSlot.tsx`, `server/resources/js/windows/Karte.tsx`, `server/src/game/map.rs` |
| Parts of the systems in the window `auswahl` | `server/src/game/map.rs`, `SELECTION_PARTS` |
| Tests | `e2e/karte.spec.ts`, `e2e/karte.ts`, `server/tests/slice.rs`, unit tests in `chart.rs` and `map.rs` |

* **Places in whole map units.** The rules know no floating point; the
  chart gives every place as an integer, a world as orbit and position
  (`angle_step` of `angle_steps`) around its star. The browser computes the
  screen places in double precision relative to the camera and hands the
  GPU pixels, so the zoom over seven orders of magnitude keeps its
  precision without tricks in the shader.
* **One instanced draw.** Every mark (galaxy glow, star, world, orbit,
  selection and keyboard focus ring) is one instance of a quad; the shader
  draws the shape. Only what the camera sees is collected, by walking the
  tree and cutting every branch whose extent is off screen.
* **Seamless zoom.** The wheel and the keys set a goal; the scale eases
  toward it in log space (`map.ease_ms`) around the point under the pointer.
  The children of an object fade in while its extent on screen grows from
  `map.reveal_px` to `map.reveal_full_px`; a galaxy is a region and stops
  being a target once its systems are fully there; an object larger than
  `map.hide_px` is no target.
* **Hand camera.** Dragging moves the map under the pointer; after
  `map.click_slop_px` a press is a drag, not a click. Only a movement of
  the last `map.glide_window_ms` lets the map glide on (`map.inertia_ms`),
  so holding still before letting go stops it. Two fingers pan and zoom.
* **Flights** follow the smooth path of van Wijk and Nuij (2003), which
  zooms out on the way when the goal is far; the curvature √2 is the one of
  the paper, the duration is `map.fly_ms`.
* **Levels of a flight.** `universum` fits the universe, `galaxie`,
  `system` and `welt` fit the object of that level around the target. A
  flight zooms at least so far that the children of the level are fully
  there and, in a galaxy, two neighbouring systems are a D26 field apart, so
  every system can be hit.
* **Hit test.** Of all targets whose hit radius holds the point, the
  deepest wins (a world before its system), then the nearest. A mark of a
  system (a battle, a ring) lies beside the stars and worlds and wins
  against them only where it is the nearer one, whatever its depth
  **[V]** (B2, 2026-12-12, #114). The hit radius is the drawn radius, at
  least half the D26 field (`map.hit_min_px`, `map.hit_min_touch_px` for
  touch).
* **Names** are drawn on a 2D canvas above the WebGL canvas (part of the
  map, not an overlay of the interface): deepest and largest first, none
  overlapping another, at most `map.labels_max`.
* **Keyboard and screen readers.** The map is focusable: arrows pan, `+`
  and `−` zoom, Escape clears the choice. Every target on screen (at most
  `map.targets_max`, the marks of the systems first **[V]**) has an
  invisible button that Tab reaches; Enter picks
  it, and the map draws a focus ring around it.
* **Choice.** A click on a target opens the detail window `auswahl` (the
  `#sel` of the study) through the shell ([The shell of the game](/architecture/shell.md)):
  the map sits in the slot `map` of the shell (`map/MapSlot.tsx`), the
  window is registered in `windows/Karte.tsx`, and its view comes from the
  server (`server/src/game/map.rs`, one line in the register of the
  windows). A click into the void closes it. The systems fill it per kind
  of object.
* **„Heimat“ and „Universum“** are buttons below the map, not on it.

# Stable handles for the tests **[V]**

* `[data-karte]`: `data-renderer` (`webgl2`), `data-zoom` (px per map
  unit), `data-ruht` (`true` when the camera stands still), `data-auswahl`
  (the chosen target or empty), `data-hauptobjekt` (the main object of the
  view).
* `[data-ziel="<art>:<id>"]`: one button per target on screen with the
  kinds of the study (`gal`, `sys`, `planet`; later systems add theirs, such
  as `battle`, `astro`, `dring`, `thing`). Its box is the hit area, its
  `data-x`/`data-y` the centre on the page, `data-eigen` whether it is the
  player's own.
* The DOM event `polis:karte-flug` with `{ ziel, stufe }` on `[data-karte]`
  flies the camera; windows use it for „auf der Karte zeigen“
  (`showOnMap`).
* `[data-karte-heim]` flies to the home world.
* The map steps of the scenarios are ported in `e2e/scenarios.spec.ts`:
  `sys` flies to the system, `ring` flies to the galaxy level and clicks the
  system, `hit` clicks a target of a kind, `#z-home` presses „Heimat“. A
  click on pixels (`xy`) or on a point of the plane (`pt`) of the study is
  ported to the target it hit there: `ausspaehen` the world `1:29:7`,
  `eigene-welt-karte` the own world, `piratengebiet` a target of the kind
  `piraten` (B1 names it).

# The universe on the map **[V]**

* Since #113 the map draws the universe of the rules (`World.universe`,
  [Universe and worlds](/features/universe-worlds.md)): a galaxy is the
  circle round its rectangle, a system sits at its place, a world on its
  orbit (`chart.orbit_first` + (orbit − 1) · `chart.orbit_step`) at
  `turn_permille` of a turn. The first test universe (`chart::sample`) is
  gone.
* **Fog.** Every galaxy and every system is on the map, so a player can
  pick a system in the fog and explore it; a system the player does not
  know (`Universe::knows`) is drawn grey and shows none of its worlds. The
  window `auswahl` says „Im Nebel“ for it. Without a seat every system is in
  the fog.
* `[data-karte]` carries `data-heim`, the id of the player's capital.

# Registers for the systems **[V]**

* **Marks on the map.** A system adds its targets (a battle, the border of
  the known, a pirate area, a defence ring) with one line in
  `polis_core::chart::MARKS`: `fn(&World, &Settings, GameMs,
  Option<PlayerId>) -> Vec<ChartObject>` with `kind: Kind::Mark("<art>")`.
  Its `parent` decides the level it appears in (none: the universe, `g`: in
  the galaxy, `g:s`: in the system); on the map it is
  `[data-ziel="<art>:<path>"]`.
* **Parts of the window `auswahl`.** A system adds what it says about a
  picked object with one line in `server/src/game/map.rs` `SELECTION_PARTS`:
  `fn(Viewer, &ChartObject) -> Option<Value>` giving `{ title, lines,
  actions: [{ n, a, label }] }`. The window draws the parts in order, the
  actions as buttons with `data-n`/`data-a`; they go to `POST /handeln` with
  the window `auswahl`, answered by the system's `WindowSystem` with that
  key.

# Prominence, detail table and colours **[V]**

Built in `Karte und Ansichten` part 1 (requirements #194, #187, #18, #27,
#28, #313).

* **Prominence follows the zoom, not the camera.** Every shown body has a
  `prominence` of 0 to 1. The home chain (the home world and its
  ancestors), an owned galaxy, star or world, and every planet are 1. A
  galaxy, a star or a mark is `map.context_permille` / 1000 (350) blended to
  1 by how far it is opened (`opened`). So the neighbour galaxies are
  context until the player zooms into them. The mark of a layer is drawn
  with `alpha × prominence`; the orbit ring keeps its own `opened` ramp,
  because a product of two ramps would break D13.
* **One main object per view** (`mainObject` in `scene.ts`): among the
  targets that are no marks, the deepest whose circle holds the view centre;
  otherwise the most prominent, then the nearest, then the shallowest. A
  mark counts only when there is no other target. It is the handle
  `data-hauptobjekt` and its button always stays among the targets.
* **One detail table** (`levels.ts`, `detailTable`): per kind (galaxy,
  system, world) from which size of its parent it appears
  (`map.reveal_px`), where it is fully there (at least twice that, so the
  opacity changes by at most 0.2 per zoom step of 1.1, rule D13) and until
  which size it is a target (`map.hide_px`). `collect` and the drawers
  (`marks.ts`, the names) read it.
* **Marks by layer** (`marks.ts`, `marksOf`): `galaxy`, `orbit`, `star`,
  `planet`, `mark`, `select`; the tests sweep the zoom per layer
  (`scripts/map-zoom.test.ts`), also with the wheel zoom around the mouse.
* **Colours are tokens.** The tones of the map are `color.map.*` in
  [Design tokens](/design/tokens.md) and the CSS variables `--map-*` of
  `app.css` (one test holds them equal). The renderer reads them once at the
  start into the uniform `u_palette`; the names use `--map-label` and
  `--map-label-own`.

# Actions on a thing of the map **[V]**

Built in part 2 (requirement #386, [Actions on every thing of the map](/features/v3-study-ideas.md),
section 27).

* The view of the window `auswahl` has one list `actions` of all parts, in
  part order: `{ n, a, label, detail?, lock?, main }`. `main` is the first
  action without a lock and stays when the list is cut to
  `map.actions_max` (7). A part gives `detail` (cost or effect) and `lock`
  (the reason) as text; `enabled: false` without a reason becomes the lock
  „Im Moment nicht möglich“. A row without text for `n`, `a` or `label` is
  dropped.
* The window draws the card „Was kann ich hier tun?“ (`[data-aktionen]`; the
  main action has `data-haupt`; a locked one is disabled and its reason in
  `[data-grund]`; without actions `[data-keine-aktion]`). The actions are not
  drawn again in the parts (D9).
* A right click on a target selects it and opens `[data-kartenmenue]`
  (`role="menu"`) at the pointer with the same rows; the digits 1 to 9 run
  the row through the shell like a click; Escape closes it first (the choice
  only the next time), a click outside closes it too. A menu key on a
  focused target opens it as well. A long press on touch
  (`map.long_press_ms`, 500) does the same, and the lift does not select
  again. A right click in the void opens nothing. The hit test respects the
  Kartenfilter.
* Not built: lock reasons for the actions of the existing parts (the
  influence part still drops disabled buttons), flags and a menu in the
  void, a „Mehr …“ row beyond the cap, arrow keys inside the menu.

# Kartenfilter **[V]**

* Below the map (the `#tr` of the study, `[data-kartenfilter]`): a button
  „Kartenfilter“ opens the presets (Handel, Krieg, Reich) and one row per
  filter with its name and one line on what it shows; a row switches it.
  The choice stays on the device (localStorage `polis.kartenfilter`).
* A system adds its filters with one line in
  `server/resources/js/map/filters.ts` (`FILTERS`): a filter names the
  kinds of marks it shows, whether it is on at first and its presets. A
  preset shows its filters and hides all others. The map hides the marks of
  every filter that is off (`Karte`'s `hidden`), without moving the camera.
* The invisible target buttons list the marks of the systems first, then
  galaxies, systems and worlds, so a mark keeps its button under
  `map.targets_max` in a crowded galaxy (#116).
* A mark whose `extent` is larger than its `radius` is an area: the map
  draws a glow of the extent around its place and the target on its orbit.

# Open **[U]**

* Size: the whole chart goes to the browser with the page. At 2,000
  players a chart in tiles that the camera loads is likely needed; the load
  run (A4) measures it.
* What the detail window `auswahl` shows per kind belongs to the systems.
* Marks of fleets and battles come with their systems; lines (routes) need
  a shape of their own in the renderer.
