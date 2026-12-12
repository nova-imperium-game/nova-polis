---
type: Architecture
title: The map
description: The map of the game in React and WebGL2 - seamless zoom, hand camera, flights, the hit test, rule D26, the stable handles for the tests and the test universe until the universe of the rules exists (issue #108).
tags: [architecture, map, webgl, frontend, tests]
status: draft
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
| The test universe until the universe of the rules exists | `polis_core::chart::sample`, numbers `chart.*` |
| The prop `chart` of the game page with the numbers `map.*` | `server/src/http/handlers/game.rs` (`chart_view`) |
| Scene, levels of detail, hit test | `server/resources/js/map/scene.ts` |
| Camera: zoom, hand, glide, flight | `server/resources/js/map/camera.ts` |
| WebGL2 renderer | `server/resources/js/map/renderer.ts` |
| Component, input, names, handles | `server/resources/js/map/Karte.tsx` |
| The map in the shell, the window `auswahl` | `server/resources/js/map/MapSlot.tsx`, `server/resources/js/windows/Karte.tsx`, `server/src/game/map.rs` |
| Tests | `e2e/karte.spec.ts`, `e2e/karte.ts`, `server/tests/slice.rs`, unit tests in `chart.rs` |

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
  deepest wins (a world before its system), then the nearest. The hit
  radius is the drawn radius, at least half the D26 field
  (`map.hit_min_px`, `map.hit_min_touch_px` for touch).
* **Names** are drawn on a 2D canvas above the WebGL canvas (part of the
  map, not an overlay of the interface): deepest and largest first, none
  overlapping another, at most `map.labels_max`.
* **Keyboard and screen readers.** The map is focusable: arrows pan, `+`
  and `−` zoom, Escape clears the choice. Every target on screen (at most
  `map.targets_max`) has an invisible button that Tab reaches; Enter picks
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
  (the chosen target or empty).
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

# Test universe **[V]**

`chart::sample` builds three galaxies in a row with forty systems each and
two to nine worlds per system from the id of the round; the home world of
seat n is the first world of system `1:n`. The numbers (`chart.*`) only
apply between rounds. The universe of the rules (A1, `polis_core::universe`)
replaces it: `chart` then reads the galaxies, systems and worlds of the
world and the knowledge of the player.

# Open **[U]**

* Fog: the chart shows the whole test universe; with A1 it shows what the
  player knows.
* Size: the whole chart goes to the browser with the page. At 2,000
  players a chart in tiles that the camera loads is likely needed; the load
  run (A4) measures it.
* What the detail window `auswahl` shows per kind belongs to the systems.
* The map has no filters yet (scenario `kartenfilter`) and no marks of
  routes, fleets or battles; those come with the systems.
