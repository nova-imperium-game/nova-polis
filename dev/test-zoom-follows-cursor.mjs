// The visible cursor stays on the thing while the bridge zooms with the wheel
// (Peter, 2026-12-08: "der Zoom scheint nicht dem Mauscursor zu folgen").
// Samples every frame: the distance between the cursor and the thing, and
// that every wheel event is sent at the cursor's position. DEV ONLY.
//   node dev/test-zoom-follows-cursor.mjs [videoDir]
import { openStudy } from './run.mjs';

// Runs in a wide and in a narrow window (Peter, 2026-12-08: in a narrow window
// the zoom went "beside" the thing: it aimed at the middle of the canvas, which
// the list of worlds covers in part). The thing must end in the free part.
const video = process.argv[2];
let failed = 0;
const check = (ok, text) => {
  console.log((ok ? 'ok   ' : 'FAIL ') + text);
  if (!ok) failed++;
};
for (const size of [
  { width: 1280, height: 800 },
  { width: 953, height: 790 },
  { width: 800, height: 1000 },
]) {
const s = await openStudy(video ? { video, size } : { size });
console.log('--- window ' + size.width + ' x ' + size.height);
for (const [id, level] of [
  ['planet:1:27:4', 'mid'],
  ['fleet:u-me', 'close'],
  ['system:1:12', 'close'],
  ['planet:1:27:2', 'max'],
]) {
  const r = await s.page.evaluate(
    async ([id, level]) => {
      const cur = () => {
        const m = /translate\(([-\d.]+)px,\s*([-\d.]+)px\)/.exec(document.getElementById('nova-dev-cursor')?.style.transform || '');
        return m ? { x: +m[1], y: +m[2] } : null;
      };
      const wheels = [];
      const map = document.getElementById('map');
      const onWheel = (e) => {
        const c = cur();
        wheels.push(c ? Math.hypot(c.x - e.clientX, c.y - e.clientY) : 999);
      };
      map.addEventListener('wheel', onWheel, { capture: true });
      const before = JSON.stringify([window.NovaDev.state().selection, window.NovaDev.state().windows]);
      const res = await window.NovaDev.exec('zoomTo', { id, level });
      const after = JSON.stringify([window.NovaDev.state().selection, window.NovaDev.state().windows]);
      map.removeEventListener('wheel', onWheel, { capture: true });
      const rect = map.getBoundingClientRect();
      const c = cur();
      const end = Math.hypot(c.x - (rect.left + res.screen.x), c.y - (rect.top + res.screen.y));
      const cover = [];
      for (const sel of ['#strip', '#tl', '#lage']) {
        const el = document.querySelector(sel);
        if (!el || getComputedStyle(el).display === 'none') continue;
        const b = el.getBoundingClientRect();
        const x = rect.left + res.screen.x;
        const y = rect.top + res.screen.y;
        if (x >= b.left && x <= b.right && y >= b.top && y <= b.bottom) cover.push(sel);
      }
      const off = res.centre ? Math.hypot(res.screen.x - res.centre.x, res.screen.y - res.centre.y) : 999;
      return { cover, off, k: res.k, wheels: wheels.length, wheelOff: Math.max(0, ...wheels), end, same: before === after, before, after };
    },
    [id, level],
  );
  check(r.wheels > 0, `${id} ${level}: ${r.wheels} wheel events, k=${r.k}`);
  check(r.wheelOff < 1, `${id} ${level}: every wheel event at the cursor (max ${r.wheelOff.toFixed(2)} px off)`);
  check(r.same, `${id} ${level}: zooming selects and opens nothing (${r.before} -> ${r.after})`);
  check(r.end < 8, `${id} ${level}: the cursor ends on the thing (${r.end.toFixed(1)} px)`);
  check(r.cover.length === 0, `${id} ${level}: the thing is not under a panel (${r.cover.join(',') || 'free'})`);
  check(r.off < 8, `${id} ${level}: the thing ends in the middle of the free map (${r.off.toFixed(1)} px off)`);
}
check(s.errors.length === 0, 'no page errors ' + s.errors.join('; '));
await s.close();
}
process.exit(failed ? 1 : 0);
