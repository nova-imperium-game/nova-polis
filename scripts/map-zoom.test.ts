// The zoom of the map, written first (okf/architecture/map.md):
//   #313 D13   the opacity of a layer changes by at most 0.2 per zoom step of
//              factor 1.1 and is 0 outside its range;
//   #187 A5, #194 Q-05, #18 L-15
//              every zoom level has one recognisable main object; prominence
//              follows importance for the player, not nearness; neighbour
//              galaxies stay context;
//              prominence is 1 on the home chain (home world and ancestors)
//              and for an owned galaxy, star or world, and for every planet
//              (detail of an opened system, no extra context dimming), else
//              context + (1 - context) * opened: it follows the zoom only,
//              never the view centre, so a wheel zoom around the mouse keeps
//              D13; the main object is chosen among the targets that are no
//              marks (isMark), only without such a target among the marks:
//              the deepest candidate whose circle holds the centre, else the
//              most prominent candidate, then the nearest, then the
//              shallowest;
//   #27 L-24   one detail table zoom -> layers and clickability, read by
//              every drawer; a mark's opacity scales with the prominence,
//              except the orbit ring: its opacity is alpha * opened (a
//              product with the prominence would break D13);
//   #28 L-25   the colours of the map canvas are the tokens of the CSS.
//
// The modules of the map are imported directly (node strips the types), each
// test on its own, so a missing module fails only the tests that need it.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

type SceneModule = typeof import('../server/resources/js/map/scene.ts');
type Scene = import('../server/resources/js/map/scene.ts').Scene;
type Shown = import('../server/resources/js/map/scene.ts').Shown;
type Body = import('../server/resources/js/map/scene.ts').Body;
type View = import('../server/resources/js/map/scene.ts').View;
type Chart = import('../server/resources/js/map/scene.ts').Chart;
type ChartObject = import('../server/resources/js/map/scene.ts').ChartObject;
type Numbers = import('../server/resources/js/map/scene.ts').Numbers;

interface Row {
  kind: 'gal' | 'sys' | 'planet';
  appearsAtParentPx: number;
  fullAtParentPx: number;
  clickableUntilPx: number;
}
interface Mark {
  screenX: number;
  screenY: number;
  radius: number;
  alpha: number;
  shape: string;
  tone: string;
  layer: string;
}
interface Map3 extends SceneModule {
  mainObject: (shown: Shown[], view: View) => Shown | null;
  detailTable: (numbers: Numbers) => Row[];
  marksOf: (
    shown: Shown[],
    scale: number,
    selected: string | null,
    focused: string | null,
  ) => Mark[];
}

const MAP = '../server/resources/js/map/';
const ROOT = new URL('..', import.meta.url);
const read = (file: string): string =>
  readFileSync(new URL(file, ROOT), 'utf8');

async function scene(): Promise<SceneModule> {
  return import(`${MAP}scene.ts`);
}
/** scene.ts, levels.ts and marks.ts together. */
async function map(): Promise<Map3> {
  const [one, levels, marks] = await Promise.all([
    import(`${MAP}scene.ts`),
    import(`${MAP}levels.ts`),
    import(`${MAP}marks.ts`),
  ]);
  return { ...one, ...levels, ...marks };
}

const EPSILON = 1e-9;
/** D13: the most the opacity of a layer may change per zoom step. */
const STEP_MOST = 0.2;
const ZOOM_STEP = 1.1;
const WIDTH = 1280;
const HEIGHT = 800;
const LAYERS = ['galaxy', 'orbit', 'star', 'planet', 'mark', 'select'];

// ---------------------------------------------------------------- numbers

/** The defaults of every `[map.*]` number in crates/polis-config/params/map.toml. */
function mapDefaults(): Record<string, number> {
  const values: Record<string, number> = {};
  let section: string | null = null;
  for (const line of read('crates/polis-config/params/map.toml').split('\n')) {
    const head = /^\[([^\]]+)\]/.exec(line);
    if (head) {
      section = head[1]!.startsWith('map.') ? head[1]! : null;
      continue;
    }
    const value = /^default\s*=\s*(-?[\d_.]+)/.exec(line);
    if (section && value) values[section] = Number(value[1]!.replace(/_/g, ''));
  }
  return values;
}

/** The section `[map.<code>]` of params/map.toml as key → raw value. */
function paramSection(code: string): Record<string, string> | null {
  const text = read('crates/polis-config/params/map.toml');
  const start = text.indexOf(`[map.${code}]\n`);
  if (start < 0) return null;
  const rest = text.slice(start).split('\n').slice(1);
  const fields: Record<string, string> = {};
  for (const line of rest) {
    if (line.startsWith('[')) break;
    const field = /^(\w+)\s*=\s*(.+)$/.exec(line);
    if (field) fields[field[1]!] = field[2]!.trim();
  }
  return fields;
}

// ------------------------------------------------------- synthetic chart

const GALAXY_EXTENT = 8000;
const GALAXY_SPACING = 30000;
/** Offsets of the 4 × 4 systems of a galaxy around its centre. */
const GRID = [-3600, -1200, 1200, 3600];
const STAR = 12;
const BODY = 4;
const ORBIT_FIRST = 24;
const ORBIT_STEP = 8;
const POSITIONS = [2, 5, 9];
const ANGLE_STEPS = 1000;
/** Galaxy 2 sits in the middle of the universe and holds the home world. */
const HOME_GALAXY = '2';
const HOME_SYSTEM = '2:6';
const HOME = '2:6:5';
const COLONY = '3:10:2';
const NEIGHBOUR_SYSTEM = '1:6';
const FOG_SYSTEM = '3:1';
const AREA = 'piraten-1';

function object(
  fields: Partial<ChartObject> & Pick<ChartObject, 'kind' | 'path'>,
): ChartObject {
  return {
    parent: null,
    pos_x: 0,
    pos_y: 0,
    radius: 0,
    extent: 0,
    orbit: 0,
    angle_step: 0,
    name: fields.path,
    owned: false,
    known: true,
    ...fields,
  };
}

/** Three galaxies in a row, 16 systems each, three worlds per known system,
 * a fog system, a colony in a neighbour galaxy and a pirate area. */
function chart(
  numbers: Record<string, number>,
  home: string | null = HOME,
): Chart {
  const objects: ChartObject[] = [];
  for (let galaxy = 1; galaxy <= 3; galaxy++) {
    const centreX = (galaxy - 1) * GALAXY_SPACING;
    objects.push(
      object({
        kind: 'gal',
        path: String(galaxy),
        pos_x: centreX,
        radius: GALAXY_EXTENT,
        extent: GALAXY_EXTENT,
        name: `Galaxie ${galaxy}`,
      }),
    );
    let system = 0;
    for (const offsetY of GRID) {
      for (const offsetX of GRID) {
        system += 1;
        const path = `${galaxy}:${system}`;
        const jitterX = ((system * 7919 + galaxy * 104729) % 301) - 150;
        const jitterY = ((system * 6151 + galaxy * 15485863) % 301) - 150;
        const known = path !== FOG_SYSTEM;
        const outermost =
          ORBIT_FIRST + (POSITIONS.at(-1)! - 1) * ORBIT_STEP + BODY;
        const place = {
          pos_x: centreX + offsetX + jitterX,
          pos_y: offsetY + jitterY,
        };
        objects.push(
          object({
            kind: 'sys',
            path,
            parent: String(galaxy),
            ...place,
            radius: STAR,
            extent: known ? outermost : STAR,
            name: `System ${path}`,
            known,
          }),
        );
        if (!known) continue;
        for (const position of POSITIONS) {
          const world = `${path}:${position}`;
          objects.push(
            object({
              kind: 'planet',
              path: world,
              parent: path,
              ...place,
              radius: BODY,
              extent: BODY,
              orbit: ORBIT_FIRST + (position - 1) * ORBIT_STEP,
              angle_step:
                (system * 137 + position * 311 + galaxy * 59) % ANGLE_STEPS,
              owned: world === home || world === COLONY,
            }),
          );
        }
      }
    }
  }
  // a pirate area of galaxy 1: it glows over its extent around its place
  objects.push(
    object({
      kind: 'piraten',
      path: AREA,
      parent: '1',
      pos_x: 2400,
      pos_y: 2400,
      radius: 30,
      extent: 1500,
      name: 'Piratengebiet',
    }),
  );
  return { objects, home, angle_steps: ANGLE_STEPS, numbers };
}

function view(centerX: number, centerY: number, scale: number): View {
  return { centerX, centerY, scale, width: WIDTH, height: HEIGHT };
}

function body(built: Scene, target: string): Body {
  const found = built.byTarget.get(target);
  assert.ok(found, `${target} in der Szene`);
  return found;
}

/** Whether the circle of a body touches the screen (the cut of collect). */
function onScreen(found: Body, at: View): boolean {
  const screenX = (found.posX - at.centerX) * at.scale + at.width / 2;
  const screenY = (found.posY - at.centerY) * at.scale + at.height / 2;
  const reach = found.object.extent * at.scale;
  return !(
    screenX + reach < 0 ||
    screenY + reach < 0 ||
    screenX - reach > at.width ||
    screenY - reach > at.height
  );
}

/** Every scale from the widest to the closest zoom in steps of 1.1. */
function sweepScales(module: SceneModule, numbers: Numbers): number[] {
  const [lowest, highest] = module.scaleLimits(numbers);
  const scales: number[] = [];
  for (let scale = lowest; scale <= highest * (1 + EPSILON); scale *= ZOOM_STEP)
    scales.push(scale);
  return scales;
}

/** The centres of the sweeps: the home world, a system of a neighbour
 * galaxy and the centre of the universe. */
function sweepCentres(
  module: SceneModule,
  built: Scene,
  numbers: Numbers,
): [string, number, number][] {
  const home = body(built, `planet:${HOME}`);
  const neighbour = body(built, `sys:${NEIGHBOUR_SYSTEM}`);
  const whole = module.fitAll(built, view(0, 0, 1), numbers);
  return [
    ['Heimatwelt', home.posX, home.posY],
    ['System der Nachbargalaxie', neighbour.posX, neighbour.posY],
    ['Mitte des Universums', whole.centerX, whole.centerY],
  ];
}

/** The opacity of every mark, keyed by target, layer and index. */
function alphas(
  module: Map3,
  shown: Shown[],
  scale: number,
): Map<string, number> {
  const out = new Map<string, number>();
  for (const entry of shown) {
    const counts = new Map<string, number>();
    for (const mark of module.marksOf([entry], scale, null, null)) {
      const index = counts.get(mark.layer) ?? 0;
      counts.set(mark.layer, index + 1);
      out.set(`${entry.body.target}|${mark.layer}|${index}`, mark.alpha);
    }
  }
  return out;
}

function rowOf(table: Row[], found: Body): Row {
  const own = table.find((row) => row.kind === found.object.kind);
  if (own) return own;
  // a mark of a system appears with the first layer that has a parent
  const child = table.filter((row) => row.appearsAtParentPx > 0);
  return child.reduce((one, other) =>
    other.appearsAtParentPx < one.appearsAtParentPx ? other : one,
  );
}

/** The home chain: the home world and its ancestors. */
function homeChain(built: Scene & { home?: string | null }): Set<string> {
  const chain = new Set<string>();
  const start = built.home
    ? built.byTarget.get(`planet:${built.home}`)
    : undefined;
  for (let at = start ?? null; at; at = at.parent) chain.add(at.target);
  return chain;
}

/** The distance of a shown body from the centre of the view (px). */
function centreDistance(entry: Shown, at: View): number {
  return Math.hypot(
    entry.screenX - at.width / 2,
    entry.screenY - at.height / 2,
  );
}

/** The prominence of the contract: 1 on the home chain, for an owned galaxy,
 * star or world, and for every planet (a planet is detail of an opened
 * system and carries no extra context dimming); else (galaxies, systems,
 * marks) context, blended toward 1 by the body's opened (0 for a childless
 * mark). It does not depend on the view centre. */
function prominenceOf(
  _module: SceneModule,
  built: Scene & { home?: string | null },
  entry: Shown,
  numbers: Numbers,
): number {
  const kind = entry.body.object.kind;
  const universe = kind === 'gal' || kind === 'sys' || kind === 'planet';
  if (
    kind === 'planet' ||
    homeChain(built).has(entry.body.target) ||
    (entry.body.object.owned && universe)
  )
    return 1;
  const context = numbers.get('context_permille') / 1000;
  return context + (1 - context) * entry.opened;
}

// ------------------------------------------------------------ the tests

test('L-24/D13: map.context_permille ist eine Zahl des Admins (350, 0 bis 1000, live)', () => {
  const section = paramSection('context_permille');
  assert.ok(
    section,
    '[map.context_permille] in crates/polis-config/params/map.toml',
  );
  assert.equal(section.default, '350');
  assert.equal(section.min, '0');
  assert.equal(section.max, '1000');
  assert.equal(section.live, 'true');
  assert.equal(section.system, '"map"');
});

test('L-24: die Module der Karte laden in Node (renderer.ts ohne WebGL beim Import)', async () => {
  const renderer = await import(`${MAP}renderer.ts`);
  assert.ok(Array.isArray(renderer.TONES), 'TONES aus renderer.ts');
  await scene();
  await import(`${MAP}levels.ts`);
  await import(`${MAP}marks.ts`);
});

test('L-24: die Szene kennt die Heimatwelt (scene.home)', async () => {
  const module = await scene();
  const numbers = mapDefaults();
  const built = module.buildScene(chart(numbers)) as Scene & { home?: unknown };
  assert.equal(built.home, HOME);
  const homeless = module.buildScene(chart(numbers, null)) as Scene & {
    home?: unknown;
  };
  assert.equal(homeless.home, null);
});

test('L-24: die Detailtabelle nennt je Ebene Erscheinen, Volldeckung und Klickbarkeit', async () => {
  const module = await map();
  const defaults = mapDefaults();
  const table = module.detailTable(new module.Numbers(defaults));
  assert.deepEqual(
    table.map((row) => row.kind),
    ['gal', 'sys', 'planet'],
  );
  const byKind = Object.fromEntries(table.map((row) => [row.kind, row]));
  assert.equal(byKind.gal!.appearsAtParentPx, 0);
  for (const kind of ['sys', 'planet']) {
    assert.equal(byKind[kind]!.appearsAtParentPx, defaults['map.reveal_px']);
    assert.equal(
      byKind[kind]!.fullAtParentPx,
      Math.max(defaults['map.reveal_full_px']!, 2 * defaults['map.reveal_px']!),
    );
  }
  for (const row of table)
    assert.equal(row.clickableUntilPx, defaults['map.hide_px'], row.kind);
  // the guard of D13: full is at least twice the start, whatever the admin sets
  const tight = module.detailTable(
    new module.Numbers({
      ...defaults,
      'map.reveal_px': 160,
      'map.reveal_full_px': 170,
    }),
  );
  for (const row of tight.filter((one) => one.kind !== 'gal')) {
    assert.equal(row.appearsAtParentPx, 160, row.kind);
    assert.equal(row.fullAtParentPx, 320, row.kind);
  }
  const wide = module.detailTable(
    new module.Numbers({
      ...defaults,
      'map.reveal_px': 100,
      'map.reveal_full_px': 500,
    }),
  );
  for (const row of wide.filter((one) => one.kind !== 'gal'))
    assert.equal(row.fullAtParentPx, 500, row.kind);
});

for (const [name, overrides] of [
  ['Vorgaben', {}],
  [
    'enge Zahlen des Admins',
    { 'map.reveal_px': 160, 'map.reveal_full_px': 170 },
  ],
] as const) {
  test(`L-24: collect folgt der Detailtabelle (${name})`, async () => {
    const module = await map();
    const numbers = new module.Numbers({ ...mapDefaults(), ...overrides });
    const table = module.detailTable(numbers);
    const built = module.buildScene(chart(mapDefaults()));
    for (const [where, centerX, centerY] of sweepCentres(
      module,
      built,
      numbers,
    )) {
      for (const scale of sweepScales(module, numbers)) {
        for (const entry of module.collect(
          built,
          view(centerX, centerY, scale),
          numbers,
          false,
        )) {
          const at = `${entry.body.target} bei ${where}, Zoom ${scale}`;
          const row = rowOf(table, entry.body);
          const parent = entry.body.parent;
          if (parent && entry.alpha > 0) {
            const parentReach = parent.object.extent * scale;
            assert.ok(
              parentReach >= row.appearsAtParentPx - EPSILON,
              `${at}: erscheint zu früh (${parentReach} px)`,
            );
            // a child of a root (alpha 1) is fully there from fullAtParentPx
            if (parent.depth === 0 && parentReach >= row.fullAtParentPx) {
              assert.ok(
                Math.abs(entry.alpha - 1) < EPSILON,
                `${at}: ganz da ab fullAtParentPx`,
              );
            }
          }
          if (entry.hit > 0) {
            assert.ok(entry.alpha > 0, `${at}: Ziel ohne Deckkraft`);
            assert.ok(
              entry.reach < row.clickableUntilPx,
              `${at}: Ziel über clickableUntilPx`,
            );
          }
        }
      }
    }
  });
}

test('L-24: marksOf ordnet jede Marke einer Ebene zu und gewichtet sie mit der Prominenz', async () => {
  const module = await map();
  const numbers = new module.Numbers(mapDefaults());
  const built = module.buildScene(chart(mapDefaults()));
  const neighbour = body(built, `sys:${NEIGHBOUR_SYSTEM}`);
  const area = body(built, `piraten:${AREA}`);
  const expected: Record<string, string[]> = {
    gal: ['galaxy'],
    sys: ['orbit', 'star'],
    planet: ['planet'],
    piraten: ['mark'],
  };
  const seen = new Set<string>();
  for (const [centre, scale] of [
    [neighbour, 3],
    [area, 0.05],
  ] as const) {
    const shown = module.collect(
      built,
      view(centre.posX, centre.posY, scale),
      numbers,
      false,
    );
    for (const entry of shown) {
      const marks = module.marksOf(
        [entry],
        scale,
        entry.body.target,
        entry.body.target,
      );
      for (const mark of marks) {
        assert.ok(LAYERS.includes(mark.layer), `Ebene ${mark.layer}`);
        if (mark.tone === 'selected' || mark.tone === 'focus') {
          assert.equal(mark.layer, 'select');
          continue;
        }
        assert.ok(
          expected[entry.body.object.kind]!.includes(mark.layer),
          `${entry.body.target}: ${mark.tone} in Ebene ${mark.layer}`,
        );
        seen.add(mark.layer);
      }
      const half = module.marksOf(
        [{ ...entry, prominence: entry.prominence / 2 }],
        scale,
        null,
        null,
      );
      const full = module.marksOf([entry], scale, null, null);
      assert.equal(half.length, full.length);
      half.forEach((mark, index) => {
        if (mark.layer === 'orbit') {
          // the orbit ring follows its own opened ramp, not the prominence
          // (prominence times opened would break D13)
          assert.ok(
            Math.abs(mark.alpha - entry.alpha * entry.opened) < EPSILON,
            `${entry.body.target}: Bahn mit Deckkraft mal geöffnet`,
          );
          assert.ok(
            Math.abs(full[index]!.alpha - entry.alpha * entry.opened) < EPSILON,
            `${entry.body.target}: Bahn ohne Prominenz`,
          );
          return;
        }
        assert.ok(
          Math.abs(mark.alpha - full[index]!.alpha / 2) < EPSILON,
          `${entry.body.target}: Deckkraft mal Prominenz`,
        );
      });
    }
  }
  assert.deepEqual([...seen].sort(), [
    'galaxy',
    'mark',
    'orbit',
    'planet',
    'star',
  ]);
});

for (const [name, overrides] of [
  ['Vorgaben', {}],
  [
    'enge Zahlen des Admins',
    { 'map.reveal_px': 160, 'map.reveal_full_px': 170 },
  ],
] as const) {
  test(`D13: je Zoomschritt 1,1 ändert sich keine Ebene um mehr als 0,2 und außerhalb ihres Bereichs ist sie 0 (${name})`, async () => {
    const module = await map();
    const numbers = new module.Numbers({ ...mapDefaults(), ...overrides });
    const table = module.detailTable(numbers);
    const built = module.buildScene(chart(mapDefaults()));
    const planetRow = table.find((row) => row.kind === 'planet')!;
    let worst = { jump: 0, at: '' };
    for (const [where, centerX, centerY] of sweepCentres(
      module,
      built,
      numbers,
    )) {
      let before: Map<string, number> | null = null;
      let beforeView: View | null = null;
      for (const scale of sweepScales(module, numbers)) {
        const at = view(centerX, centerY, scale);
        const shown = module.collect(built, at, numbers, false);
        const now = alphas(module, shown, scale);
        // outside its range a layer is 0
        for (const entry of shown) {
          const marks = module.marksOf([entry], scale, null, null);
          const parent = entry.body.parent;
          const row = rowOf(table, entry.body);
          for (const mark of marks) {
            if (mark.alpha <= 0) continue;
            if (parent) {
              assert.ok(
                parent.object.extent * scale >= row.appearsAtParentPx - EPSILON,
                `${where}, Zoom ${scale}: Ebene ${mark.layer} von ${entry.body.target} vor ihrem Bereich`,
              );
            }
            if (mark.layer === 'orbit') {
              assert.ok(
                entry.reach >= planetRow.appearsAtParentPx - EPSILON,
                `${where}, Zoom ${scale}: Bahnen von ${entry.body.target} vor ihrem Bereich`,
              );
            }
          }
        }
        if (before && beforeView) {
          for (const key of new Set([...before.keys(), ...now.keys()])) {
            const target = key.split('|')[0]!;
            const found = built.byTarget.get(target)!;
            // a body that leaves or enters the screen is no step of a layer
            if (!onScreen(found, beforeView) || !onScreen(found, at)) continue;
            const jump = Math.abs((now.get(key) ?? 0) - (before.get(key) ?? 0));
            if (jump > worst.jump)
              worst = { jump, at: `${key} bei ${where}, Zoom ${scale}` };
          }
        }
        before = now;
        beforeView = at;
      }
    }
    assert.ok(
      worst.jump <= STEP_MOST + EPSILON,
      `größter Sprung ${worst.jump} an ${worst.at}`,
    );
  });
}

/** D13 with the wheel: the zoom steps around the mouse, which rests at
 * MOUSE px from the view centre, so the centre moves with every step. */
const MOUSE = { x: 300, y: 100 };

/** The views of a wheel zoom in steps of 1.1 from the widest to the closest
 * zoom, starting at (startX, startY): the point under the mouse is the
 * anchor, the new centre is anchor + (centre - anchor) / 1.1. */
function wheelViews(
  module: SceneModule,
  numbers: Numbers,
  startX: number,
  startY: number,
): View[] {
  const views: View[] = [];
  let centerX = startX;
  let centerY = startY;
  const scales = sweepScales(module, numbers);
  scales.forEach((scale, index) => {
    views.push(view(centerX, centerY, scale));
    const next = scales[index + 1];
    if (next === undefined) return;
    const anchorX = centerX + MOUSE.x / scale;
    const anchorY = centerY + MOUSE.y / scale;
    const factor = scale / next;
    centerX = anchorX + (centerX - anchorX) * factor;
    centerY = anchorY + (centerY - anchorY) * factor;
  });
  return views;
}

for (const [name, overrides] of [
  ['Vorgaben', {}],
  [
    'enge Zahlen des Admins',
    { 'map.reveal_px': 160, 'map.reveal_full_px': 170 },
  ],
] as const) {
  test(`D13: beim Zoom um die Maus (300 px rechts, 100 px unter der Mitte) ändert sich keine Deckkraft mal Prominenz um mehr als 0,2 (${name})`, async () => {
    const module = await map();
    const numbers = new module.Numbers({ ...mapDefaults(), ...overrides });
    const built = module.buildScene(chart(mapDefaults()));
    const [lowest] = module.scaleLimits(numbers);
    const starts: [string, number, number][] = [];
    for (const [where, target] of [
      ['Heimatwelt', `planet:${HOME}`],
      ['Nachbargalaxie', `sys:${NEIGHBOUR_SYSTEM}`],
    ] as const) {
      const found = body(built, target);
      // the view centred on the body, and the mouse resting on the body
      starts.push([`${where} in der Mitte`, found.posX, found.posY]);
      starts.push([
        `${where} unter der Maus`,
        found.posX - MOUSE.x / lowest,
        found.posY - MOUSE.y / lowest,
      ]);
    }
    let worst = { jump: 0, at: '' };
    for (const [where, startX, startY] of starts) {
      let before: Map<string, number> | null = null;
      let beforeView: View | null = null;
      for (const at of wheelViews(module, numbers, startX, startY)) {
        const shown = module.collect(built, at, numbers, false);
        const now = alphas(module, shown, at.scale);
        if (before && beforeView) {
          for (const key of new Set([...before.keys(), ...now.keys()])) {
            const target = key.split('|')[0]!;
            const found = built.byTarget.get(target)!;
            // a body that leaves or enters the screen is no step of a layer
            if (!onScreen(found, beforeView) || !onScreen(found, at)) continue;
            const jump = Math.abs((now.get(key) ?? 0) - (before.get(key) ?? 0));
            if (jump > worst.jump)
              worst = { jump, at: `${key} bei ${where}, Zoom ${at.scale}` };
          }
        }
        before = now;
        beforeView = at;
      }
    }
    assert.ok(
      worst.jump <= STEP_MOST + EPSILON,
      `größter Sprung ${worst.jump} an ${worst.at}`,
    );
  });
}

test('A5/Q-05: in der Sicht aufs Universum ist die Heimatgalaxie voll da, Nachbargalaxien sind Kontext', async () => {
  const module = await map();
  const numbers = new module.Numbers(mapDefaults());
  const context = numbers.get('context_permille') / 1000;
  assert.ok(context <= 0.5, `Kontext ${context} höchstens halb`);
  const built = module.buildScene(chart(mapDefaults()));
  const whole = module.fitAll(built, view(0, 0, 1), numbers);
  const shown = module.collect(
    built,
    view(whole.centerX, whole.centerY, whole.scale),
    numbers,
    false,
  );
  const galaxies = shown.filter((entry) => entry.body.object.kind === 'gal');
  assert.equal(galaxies.length, 3);
  for (const entry of shown) {
    const expected = prominenceOf(module, built, entry, numbers);
    assert.ok(
      Math.abs(entry.prominence - expected) < EPSILON,
      `${entry.body.target}: Prominenz ${entry.prominence}, erwartet ${expected}`,
    );
  }
  for (const entry of galaxies) {
    assert.equal(
      entry.opened,
      0,
      `${entry.body.target} in der Sicht aufs Universum geschlossen`,
    );
    const expected = entry.body.object.path === HOME_GALAXY ? 1 : context;
    assert.ok(
      Math.abs(entry.prominence - expected) < EPSILON,
      `${entry.body.target}: Prominenz ${entry.prominence}, erwartet ${expected}`,
    );
  }
});

test('A5/L-15: im System einer Nachbargalaxie ist deren Kette voll da, die Prominenz folgt dem Vertrag', async () => {
  const module = await map();
  const numbers = new module.Numbers(mapDefaults());
  const built = module.buildScene(chart(mapDefaults()));
  const neighbour = body(built, `sys:${NEIGHBOUR_SYSTEM}`);
  const goal = module.viewFor(
    built,
    neighbour,
    'system',
    view(0, 0, 1),
    numbers,
    false,
  );
  const at = view(goal.centerX, goal.centerY, goal.scale);
  const shown = module.collect(built, at, numbers, false);
  const main = module.mainObject(shown, at);
  assert.equal(main?.body.target, `sys:${NEIGHBOUR_SYSTEM}`);
  const byTarget = new Map(shown.map((entry) => [entry.body.target, entry]));
  assert.equal(byTarget.get(`sys:${NEIGHBOUR_SYSTEM}`)?.prominence, 1);
  assert.equal(byTarget.get('gal:1')?.prominence, 1);
  // every other body: a planet 1, else context blended toward 1 by its opened
  for (const entry of shown) {
    const expected = prominenceOf(module, built, entry, numbers);
    assert.ok(
      Math.abs(entry.prominence - expected) < EPSILON,
      `${entry.body.target}: Prominenz ${entry.prominence}, erwartet ${expected}`,
    );
  }
  // one level up, centred on the same system: its sibling systems are context
  const wider = module.viewFor(
    built,
    neighbour,
    'galaxie',
    view(0, 0, 1),
    numbers,
    false,
  );
  const around = view(wider.centerX, wider.centerY, wider.scale);
  const aroundShown = module.collect(built, around, numbers, false);
  assert.equal(
    module.mainObject(aroundShown, around)?.body.target,
    `sys:${NEIGHBOUR_SYSTEM}`,
  );
  const siblings = aroundShown.filter(
    (entry) =>
      entry.body.parent?.target === 'gal:1' &&
      entry.body.object.kind === 'sys' &&
      entry.body.target !== `sys:${NEIGHBOUR_SYSTEM}`,
  );
  assert.ok(siblings.length > 0, 'Nachbarsysteme sichtbar');
  for (const entry of siblings) {
    const expected = prominenceOf(module, built, entry, numbers);
    assert.ok(
      Math.abs(entry.prominence - expected) < EPSILON,
      `${entry.body.target}: Prominenz ${entry.prominence}, erwartet ${expected}`,
    );
    // only its own opened lifts a sibling to full, not its nearness
    if (entry.opened < 1)
      assert.ok(entry.prominence < 1, `${entry.body.target} ist Kontext`);
  }
  assert.ok(
    siblings.some((entry) => entry.prominence < 1),
    'mindestens ein Nachbarsystem ist Kontext',
  );
});

test('A5: ein fremder Planet in der Weltsicht ist voll da, nicht Kontext', async () => {
  const module = await map();
  const numbers = new module.Numbers(mapDefaults());
  const built = module.buildScene(chart(mapDefaults()));
  const target = `planet:${NEIGHBOUR_SYSTEM}:5`;
  const planet = body(built, target);
  // a leaf of someone else, off the home chain
  assert.equal(planet.children.length, 0);
  assert.equal(planet.object.owned, false);
  assert.ok(
    !homeChain(built).has(target),
    `${target} nicht auf der Heimatkette`,
  );
  const goal = module.viewFor(
    built,
    planet,
    'welt',
    view(0, 0, 1),
    numbers,
    false,
  );
  const at = view(goal.centerX, goal.centerY, goal.scale);
  const shown = module.collect(built, at, numbers, false);
  const entry = shown.find((one) => one.body.target === target);
  assert.ok(entry, `${target} in der Weltsicht gezeigt`);
  // opened stays 0 for a leaf; a planet carries no context dimming
  assert.equal(entry.opened, 0);
  assert.ok(
    Math.abs(entry.prominence - 1) < EPSILON,
    `${target}: Prominenz ${entry.prominence} (Reichweite ${entry.reach} px), erwartet 1`,
  );
  assert.ok(
    Math.abs(entry.prominence - prominenceOf(module, built, entry, numbers)) <
      EPSILON,
    `${target}: Prominenz nach dem Vertrag`,
  );
  // it can be the main object and is drawn at full brightness
  assert.ok(entry.hit > 0, `${target} ist ein Ziel`);
  assert.equal(module.mainObject(shown, at)?.body.target, target);
  const marks = module
    .marksOf([entry], at.scale, null, null)
    .filter((mark) => mark.layer === 'planet');
  assert.ok(marks.length > 0, `${target} hat eine Marke der Ebene planet`);
  for (const mark of marks)
    assert.ok(
      Math.abs(mark.alpha - entry.alpha) < EPSILON,
      `${target}: Deckkraft ${mark.alpha}, erwartet ${entry.alpha}`,
    );
});

test('A5/Q-05: jede Zoomstufe hat ein Hauptobjekt, kein Ziel ist prominenter', async () => {
  const module = await map();
  const numbers = new module.Numbers(mapDefaults());
  const built = module.buildScene(chart(mapDefaults()));
  const views: [string, View][] = [];
  for (const [where, centerX, centerY] of sweepCentres(
    module,
    built,
    numbers,
  )) {
    for (const scale of sweepScales(module, numbers))
      views.push([`${where}, Zoom ${scale}`, view(centerX, centerY, scale)]);
  }
  for (const target of [
    `planet:${HOME}`,
    `planet:${NEIGHBOUR_SYSTEM}:5`,
    `planet:${COLONY}`,
  ]) {
    for (const level of ['universum', 'galaxie', 'system', 'welt'] as const) {
      const goal = module.viewFor(
        built,
        body(built, target),
        level,
        view(0, 0, 1),
        numbers,
        false,
      );
      views.push([
        `${target} ${level}`,
        view(goal.centerX, goal.centerY, goal.scale),
      ]);
    }
  }
  for (const [where, at] of views) {
    const shown = module.collect(built, at, numbers, false);
    const targets = shown.filter((entry) => entry.hit > 0);
    if (targets.length === 0) continue;
    const main = module.mainObject(shown, at);
    assert.ok(main, `${where}: kein Hauptobjekt`);
    assert.ok(
      main.hit > 0,
      `${where}: das Hauptobjekt ${main.body.target} ist kein Ziel`,
    );
    // the candidates: the targets that are no marks, else the marks
    const plain = targets.filter((entry) => !module.isMark(entry.body.object));
    const candidates = plain.length > 0 ? plain : targets;
    assert.ok(
      candidates.includes(main),
      `${where}: das Hauptobjekt ${main.body.target} ist eine Marke, obwohl es Ziele gibt`,
    );
    const holding = candidates.filter(
      (entry) => centreDistance(entry, at) <= entry.reach,
    );
    if (holding.length > 0) {
      // the deepest candidate whose circle holds the centre
      assert.ok(
        holding.includes(main),
        `${where}: ${main.body.target} hält die Mitte nicht`,
      );
      for (const entry of holding)
        assert.ok(
          entry.body.depth <= main.body.depth,
          `${where}: ${entry.body.target} ist tiefer als ${main.body.target} und hält die Mitte`,
        );
    } else {
      // else the most prominent candidate
      for (const entry of candidates)
        assert.ok(
          entry.prominence <= main.prominence + EPSILON,
          `${where}: ${entry.body.target} (${entry.prominence}) prominenter als ${main.body.target} (${main.prominence})`,
        );
    }
    for (const entry of shown) {
      assert.ok(
        entry.prominence >= 0 && entry.prominence <= 1,
        `${where}: ${entry.body.target} Prominenz in 0..1`,
      );
      const expected = prominenceOf(module, built, entry, numbers);
      assert.ok(
        Math.abs(entry.prominence - expected) < EPSILON,
        `${where}: ${entry.body.target} Prominenz ${entry.prominence}, erwartet ${expected}`,
      );
    }
  }
  // the universe: the main object is the galaxy holding the centre (here the
  // home galaxy), never the pirate area within it
  const whole = module.fitAll(built, view(0, 0, 1), numbers);
  const at = view(whole.centerX, whole.centerY, whole.scale);
  const main = module.mainObject(module.collect(built, at, numbers, false), at);
  assert.ok(main, 'Hauptobjekt in der Sicht aufs Universum');
  assert.equal(main.body.target, `gal:${HOME_GALAXY}`);
});

// --------------------------------------------------- mainObject by hand

function fake(
  target: string,
  depth: number,
  screenX: number,
  screenY: number,
  reach: number,
  hit: number,
  prominence = 1,
): Shown {
  const [kind, ...path] = target.split(':');
  const found = {
    target,
    object: { kind, path: path.join(':') },
    depth,
    parent: null,
    children: [],
  } as unknown as Body;
  return {
    body: found,
    screenX,
    screenY,
    drawn: reach,
    reach,
    alpha: 1,
    opened: 0,
    hit,
    prominence,
  } as Shown;
}

test('A5: mainObject nimmt das tiefste Ziel, dessen Kreis die Mitte hält', async () => {
  const module = (await scene()) as unknown as Map3;
  const at = view(0, 0, 1);
  const middleX = WIDTH / 2;
  const middleY = HEIGHT / 2;
  const shown = [
    fake('gal:1', 0, middleX + 50, middleY, 400, 12),
    fake('sys:1:1', 1, middleX + 20, middleY, 30, 12),
    fake('planet:1:1:1', 2, middleX + 40, middleY, 4, 12),
    // deeper, holds the middle, but no target
    fake('planet:1:1:2', 2, middleX, middleY, 10, 0),
  ];
  assert.equal(module.mainObject(shown, at)?.body.target, 'sys:1:1');
});

test('A5: ohne Kreis um die Mitte nimmt mainObject das prominenteste Ziel, dann das nächste, dann das flachste', async () => {
  const module = (await scene()) as unknown as Map3;
  const at = view(0, 0, 1);
  const middleX = WIDTH / 2;
  const middleY = HEIGHT / 2;
  const shown = [
    fake('sys:1:1', 1, middleX + 300, middleY, 10, 12, 0.5),
    // far, but the most prominent target
    fake('sys:1:4', 1, middleX + 400, middleY, 10, 12, 0.8),
    // nearer, but less prominent
    fake('planet:1:3:1', 2, middleX + 20, middleY, 4, 12, 0.4),
    // nearest and most prominent, but no target
    fake('gal:2', 0, middleX + 30, middleY, 10, 0, 1),
  ];
  assert.equal(module.mainObject(shown, at)?.body.target, 'sys:1:4');
  // the same prominence: the nearest
  const level = [
    fake('sys:1:1', 1, middleX + 300, middleY, 10, 12, 0.5),
    fake('sys:1:2', 1, middleX - 100, middleY, 10, 12, 0.5),
    fake('planet:1:3:1', 2, middleX + 200, middleY, 4, 12, 0.5),
  ];
  assert.equal(module.mainObject(level, at)?.body.target, 'sys:1:2');
  // the same prominence and distance: the shallower
  const even = [
    fake('planet:1:3:1', 2, middleX + 100, middleY, 4, 12, 0.5),
    fake('sys:1:2', 1, middleX, middleY - 100, 10, 12, 0.5),
  ];
  assert.equal(module.mainObject(even, at)?.body.target, 'sys:1:2');
});

test('A5: eine Marke über der Mitte verliert gegen ein Ziel, das keine Marke ist', async () => {
  const module = (await scene()) as unknown as Map3;
  const at = view(0, 0, 1);
  const middleX = WIDTH / 2;
  const middleY = HEIGHT / 2;
  // the mark is deeper and holds the middle, the galaxy holds it too
  const both = [
    fake('gal:1', 0, middleX + 50, middleY, 400, 12, 0.35),
    fake('piraten:piraten-13', 1, middleX, middleY, 60, 12, 1),
  ];
  assert.equal(module.mainObject(both, at)?.body.target, 'gal:1');
  // no other target holds the middle and the mark is the most prominent
  const alone = [
    fake('sys:1:1', 1, middleX + 300, middleY, 10, 12, 0.35),
    fake('piraten:piraten-13', 1, middleX, middleY, 60, 12, 1),
  ];
  assert.equal(module.mainObject(alone, at)?.body.target, 'sys:1:1');
});

test('A5: nur Marken als Ziele: das Hauptobjekt ist eine Marke', async () => {
  const module = (await scene()) as unknown as Map3;
  const at = view(0, 0, 1);
  const middleX = WIDTH / 2;
  const middleY = HEIGHT / 2;
  const holding = [
    fake('piraten:piraten-1', 1, middleX + 300, middleY, 10, 12, 1),
    fake('piraten:piraten-2', 1, middleX + 10, middleY, 60, 12, 0.35),
    // a galaxy that is no target does not count
    fake('gal:1', 0, middleX, middleY, 400, 0, 1),
  ];
  assert.equal(
    module.mainObject(holding, at)?.body.target,
    'piraten:piraten-2',
  );
  // no mark holds the middle: the most prominent mark
  const apart = [
    fake('piraten:piraten-1', 1, middleX + 300, middleY, 10, 12, 0.8),
    fake('piraten:piraten-2', 1, middleX + 100, middleY, 10, 12, 0.35),
  ];
  assert.equal(module.mainObject(apart, at)?.body.target, 'piraten:piraten-1');
});

test('A5: ohne Ziel gibt es kein Hauptobjekt', async () => {
  const module = (await scene()) as unknown as Map3;
  const at = view(0, 0, 1);
  assert.equal(module.mainObject([], at), null);
  assert.equal(
    module.mainObject([fake('gal:1', 0, WIDTH / 2, HEIGHT / 2, 100, 0)], at),
    null,
  );
});

// ------------------------------------------------------- colours, L-25

const TOKEN_NAMES_EXTRA = ['label', 'label-own'];

test('L-25: jede Farbe der Karte ist ein Token und dieselbe CSS-Variable', async () => {
  // the tones of renderer.ts, read from its source (its import is tested above)
  const tones = /export const TONES = \[([^\]]*)\]/.exec(
    read('server/resources/js/map/renderer.ts'),
  );
  assert.ok(tones, 'TONES in renderer.ts');
  const names: string[] = [
    ...[...tones[1]!.matchAll(/'([^']+)'/g)].map((match) => match[1]!),
    ...TOKEN_NAMES_EXTRA,
  ];
  const tokens = JSON.parse(read('design/tokens.tokens.json'));
  const group = tokens.color?.map;
  assert.ok(group, 'Gruppe color.map in design/tokens.tokens.json');
  const tokenNames = Object.keys(group).filter((key) => !key.startsWith('$'));
  assert.deepEqual([...tokenNames].sort(), [...names].sort());
  const css = read('server/resources/css/app.css');
  const root = /:root\s*\{([^}]*)\}/g;
  const declared = new Map<string, string>();
  for (const block of css.matchAll(root)) {
    for (const match of block[1]!.matchAll(/--map-([a-z-]+)\s*:\s*([^;]+);/g)) {
      declared.set(match[1]!, match[2]!.trim().toLowerCase());
    }
  }
  assert.deepEqual(
    [...declared.keys()].sort(),
    [...names].sort(),
    ':root --map-* in app.css',
  );
  for (const name of names) {
    const token = group[name];
    const hex = token?.$value?.hex;
    assert.match(
      String(hex),
      /^#[0-9a-fA-F]{6}$/,
      `color.map.${name} ist ein DTCG-Farbtoken mit hex`,
    );
    assert.ok(
      Array.isArray(token.$value.components),
      `color.map.${name} hat components`,
    );
    assert.equal(
      declared.get(name),
      String(hex).toLowerCase(),
      `--map-${name} gleich dem Token`,
    );
  }
});

test('L-25: renderer.ts und Karte.tsx haben keine fest verdrahteten Farben', () => {
  const renderer = read('server/resources/js/map/renderer.ts');
  const literal = /vec3\(\s*-?[\d.]+\s*,\s*-?[\d.]+\s*,\s*-?[\d.]+\s*\)/g;
  assert.deepEqual(
    renderer.match(literal) ?? [],
    [],
    'vec3-Farben in renderer.ts',
  );
  assert.match(
    renderer,
    /uniform\s+vec3\s+u_palette\s*\[/,
    'die Palette als uniform u_palette',
  );
  const karte = read('server/resources/js/map/Karte.tsx');
  assert.deepEqual(
    karte.match(/#[0-9a-fA-F]{6}\b/g) ?? [],
    [],
    '#rrggbb in Karte.tsx',
  );
  // the palette comes from the CSS variables, not from a second list in code
  const sources = ['renderer.ts', 'Karte.tsx', 'marks.ts', 'levels.ts']
    .map((file) => {
      try {
        return read(`server/resources/js/map/${file}`);
      } catch {
        return '';
      }
    })
    .join('\n');
  assert.match(sources, /--map-/, 'die Karte liest die Variablen --map-*');
});
