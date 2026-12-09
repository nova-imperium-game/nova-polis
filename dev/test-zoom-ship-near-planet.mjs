// Regression test for design issue #28: "a ship in front of a planet: the click
// or the zoom goes to the wrong one of the two". DEV ONLY.
//   node dev/test-zoom-ship-near-planet.mjs
// 1. A click on a flying ship that stands in front of a world selects the ship.
// 2. A click on the same world beside the ship selects the world.
// 3. The wheel on a world stays on the world: the close-up of a convoy nearby
//    does not take the zoom.
// 4. A planned fleet (dashed, not started) is marked as such and takes no click.
import { openStudy } from './run.mjs';

const s = await openStudy();
await s.exec('cursor', { on: false });
let failed = 0;
const check = (ok, text) => {
  console.log((ok ? 'ok   ' : 'FAIL ') + text);
  if (!ok) failed++;
};

const fleets = await s.exec('entities', { kind: 'fleet' });
const flying = fleets.find((f) => f.id === 'fleet:f1') || fleets.find((f) => !f.planned);
const planned = fleets.find((f) => f.planned);
check(!!flying, 'there is a flying fleet (' + (flying && flying.id) + ')');

// The fleet would arrive while the test runs: it is held half way first.
await s.exec('holdFleet', { id: flying.id, progress: 0.5 });

// 3. the wheel on the home world stays there
for (const level of ['mid', 'max']) {
  const z = await s.exec('zoomTo', { id: 'planet:1:27:4', level });
  check(!z.captured, `wheel on planet:1:27:4 to ${level} is not taken by a close-up (${JSON.stringify(z.captured || null)})`);
  check(z.pick && z.pick.hit && z.pick.hit.id === 'planet:1:27:4', `wheel ${level}: the world is under the cursor`);
}

// 1. and 2.: hold the ship shortly before its target, in front of the world's disc
await s.exec('zoomTo', { id: 'planet:1:27:4', level: 'mid' });
let held = null;
for (const progress of [0.995, 0.99, 0.98, 0.97, 0.95, 0.9]) {
  const h = await s.exec('holdFleet', { id: flying.id, progress });
  const p = await s.exec('pickAt', h.screen);
  if (p.hit && p.hit.t === 'planet' && p.line && p.line.id === flying.id) {
    held = { ...h, world: p.hit.id };
    break;
  }
}
check(!!held, 'the ship stands in front of a world (' + (held ? held.world + ' at progress ' + held.progress : 'no spot found') + ')');
if (held) {
  const c = await s.exec('clickEntity', { id: flying.id });
  check(c.selection?.id === flying.id, `a click on the ship selects the ship (selected: ${c.selection?.id ?? 'nothing'})`);
  const w = (await s.exec('entities', { q: held.world })).find((e) => e.id === held.world);
  // a point on the disc, away from the ship
  const ship = (await s.exec('entities', { q: flying.id }))[0].screen;
  const dx = w.screen.x - ship.x;
  const dy = w.screen.y - ship.y;
  const L = Math.hypot(dx, dy) || 1;
  const at = { x: w.screen.x + (dx / L) * 25, y: w.screen.y + (dy / L) * 25 };
  const c2 = await s.exec('clickAt', at);
  check(c2.selection?.id === held.world, `a click on the world beside the ship selects the world (selected: ${c2.selection?.id ?? 'nothing'})`);
}
await s.exec('holdFleet', { id: flying.id, progress: null });

// 5. the selection of a world can be closed: its close button is not covered
await s.exec('click', { label: '^Alle Tipps aus' }).catch(() => {});
await s.exec('clickEntity', { id: 'planet:1:27:4' });
const closed = await s.exec('click', { idLike: '^selact:x$' }).then(
  () => s.exec('state'),
  (e) => ({ error: String(e.message || e) }),
);
check(!closed.error && closed.selection === null, 'the selection of a world closes with its close button ' + (closed.error || ''));

// 4. planned fleets
if (planned) {
  check(planned.moving === false, `${planned.id} is reported as planned, not moving`);
  const c = await s.exec('clickEntity', { id: planned.id });
  check(c.selection?.id !== planned.id, `a click where ${planned.id} waits does not select it (selected: ${c.selection?.id ?? 'nothing'})`);
}
check(s.errors.length === 0, 'no page errors ' + s.errors.join('; '));
await s.close();
process.exit(failed ? 1 : 0);
