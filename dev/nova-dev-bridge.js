/* Nova Imperium: dev control bridge for the V3 design study.
 *
 * DEV ONLY. This file is never part of the game build. It is loaded by the
 * dev runner (dev/run.mjs, Playwright) or by the study artifact copy that
 * Peter watches live. It adds `window.NovaDev`:
 *
 *   NovaDev.entities({kind, q})   every thing on the map with a stable id
 *   NovaDev.ui()                  every clickable element with id and description
 *   NovaDev.state()               camera, selection, open windows
 *   NovaDev.exec(op, args)        run one command (see OPS), returns JSON
 *
 * Zoom uses the same wheel path as the player: real WheelEvents on the map
 * canvas at the entity's current screen position (see wheelZoom).
 * Optionally the commands arrive through the artifact database (queue in
 * `devq`, results in `devr`) and are played with a visible cursor.
 */
(function () {
  'use strict';
  if (window.NovaDev) return;
  const NOVA_DEV_BRIDGE = 1;

  const num = (v) => Math.round(v * 1000) / 1000;
  const frame = () => new Promise((r) => requestAnimationFrame(() => r()));
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

  // A synthetic pointer has no active pointer for setPointerCapture; the study
  // would stop in its pointerdown handler. Only the bridge relaxes this.
  const capture = cv.setPointerCapture.bind(cv);
  cv.setPointerCapture = (id) => {
    try {
      capture(id);
    } catch (e) {
      /* synthetic pointer */
    }
  };

  /* ---------- the map: screen <-> world ---------- */
  const toWorld = (sx, sy) => ({
    x: (sx - W / 2) / cam.k + cam.x,
    y: (sy - H / 2) / cam.k + cam.y,
  });
  const canvasRect = () => cv.getBoundingClientRect();

  /** Zoom levels (cam.k) per kind: close, mid, max. Clamped to the allowed range. */
  const LEVELS = {
    galaxy: { close: 0.3, mid: 0.8, max: 1.35 },
    system: { close: 6, mid: 22, max: 90 },
    planet: { close: 60, mid: 380, max: 1200 },
    fleet: { close: 20, mid: 60, max: 200 },
    site: { close: 3, mid: 14, max: 60 },
    mothership: { close: 3, mid: 9, max: 60 },
  };
  const levelsOf = (kind) => {
    const L = LEVELS[kind] || LEVELS.system;
    const lo = typeof fgMinK === 'function' ? fgMinK() : 0.03;
    const c = (k) => num(Math.min(2600, Math.max(lo, k)));
    return { close: c(L.close), mid: c(L.mid), max: c(L.max) };
  };

  /** Current screen position of a fleet's lead ship (same maths as the draw loop). */
  function fleetScreen(f) {
    const a = refScreen(f.from);
    const b = refScreen(f.to);
    const q = trvAt(flPts(f, a, b), fracOf(f));
    return { x: q[0], y: q[1] };
  }

  /** All things on the map. Positions are in world units, `screen` is now. */
  function entities(filter) {
    const out = [];
    const add = (e) => {
      const s = e.screen || { x: SX(e.world.x), y: SY(e.world.y) };
      e.screen = { x: num(s.x), y: num(s.y) };
      e.world = { x: num(e.world.x), y: num(e.world.y) };
      e.zoom = levelsOf(e.kind);
      out.push(e);
    };
    GAL.forEach((g) =>
      add({
        id: 'galaxy:' + g.id,
        kind: 'galaxy',
        name: g.name,
        description: 'Galaxie ' + g.id + ' mit 50 Systemen',
        world: { x: g.x, y: g.y },
      }),
    );
    for (const key of Object.keys(SYSP)) {
      const [g, s] = key.split(':');
      add({
        id: 'system:' + key,
        kind: 'system',
        name: 'System ' + key,
        description: 'Sonnensystem ' + s + ' in Galaxie ' + g,
        world: SYSP[key],
      });
    }
    PL.forEach((p) => {
      const w = plW(p);
      const q = plScreen(p);
      add({
        id: 'planet:' + p.id,
        kind: 'planet',
        name: p.name,
        description:
          'Welt ' +
          p.id +
          ', Besitzer ' +
          p.ownerName +
          (p.type !== undefined ? ', Typ ' + (TYPES[p.type] ? TYPES[p.type].n : p.type) : ''),
        world: w,
        screen: { x: q.x, y: q.y },
      });
    });
    flightList().forEach((f) => {
      const s = fleetScreen(f);
      const w = toWorld(s.x, s.y);
      add({
        id: 'fleet:' + f.id,
        kind: 'fleet',
        name: f.label || f.id,
        description:
          (f.ghost ? 'Geplante Flotte (noch nicht gestartet, nicht anklickbar)' : f.kind === 'enemy' ? 'Feindliche Flotte' : 'Flotte') +
          ', Auftrag ' +
          (f.mission || '-') +
          ', von ' +
          tname(f.from) +
          ' nach ' +
          tname(f.to),
        world: w,
        screen: s,
        moving: !f.ghost,
        planned: !!f.ghost,
        progress: num(fracOf(f)),
      });
    });
    (typeof SITES !== 'undefined' ? SITES : []).forEach((s) =>
      add({
        id: 'site:' + s.id,
        kind: 'site',
        name: s.n,
        description: s.kind + (s.core ? ' (Kern)' : ' (Expeditionsort)'),
        world: { x: s.x, y: s.y },
      }),
    );
    // Motherships: where the map draws them now (its hit list), else at their place.
    (typeof MSH !== 'undefined' ? MSH : []).forEach((m) => {
      const h = hits.find((x) => x.t === 'msh' && x.mid === m.id);
      const sid = typeof MPL !== 'undefined' && MPL[m.at] ? MPL[m.at][2] : null;
      const site = sid && typeof SITE !== 'undefined' ? SITE[sid] : null;
      const home = m.at === 'home' && typeof WO !== 'undefined' && WO.aur ? plW(WO.aur.pl) : null;
      const base = site || home;
      if (!h && !base) return;
      add({
        id: 'mothership:' + m.id,
        kind: 'mothership',
        name: m.n,
        description: 'Mutterschiff, liegt ' + (site ? 'bei ' + site.n : 'im Orbit der Heimatwelt') + ', trägt: ' + m.carry,
        world: h ? toWorld(h.x, h.y) : { x: base.x, y: base.y },
        screen: h ? { x: h.x, y: h.y } : undefined,
        drawn: !!h,
      });
    });
    const { kind, q } = filter || {};
    return out.filter(
      (e) =>
        (!kind || e.kind === kind) &&
        (!q || (e.id + ' ' + e.name + ' ' + e.description).toLowerCase().includes(String(q).toLowerCase())),
    );
  }

  const byId = (id) => entities().find((e) => e.id === id);

  /**
   * Where one thing is on the screen now, without building the whole list
   * (the zoom asks this several times per wheel notch).
   */
  function locate(id) {
    const i = id.indexOf(':');
    const kind = id.slice(0, i);
    const rest = id.slice(i + 1);
    let p = null;
    if (kind === 'galaxy') {
      const g = GAL.find((x) => String(x.id) === rest);
      if (g) p = { x: SX(g.x), y: SY(g.y) };
    } else if (kind === 'system') {
      const w = SYSP[rest];
      if (w) p = { x: SX(w.x), y: SY(w.y) };
    } else if (kind === 'planet') {
      const pl = PL.find((x) => x.id === rest);
      if (pl) p = plScreen(pl);
    } else if (kind === 'fleet') {
      const f = flightList().find((x) => String(x.id) === rest);
      if (f) p = fleetScreen(f);
    }
    if (!p) {
      const e = byId(id);
      if (!e) throw new Error('unknown entity ' + id);
      p = e.screen;
    }
    return { x: p.x, y: p.y };
  }

  /**
   * The part of the map that no fixed panel covers (list of worlds on the left,
   * map bar on top, situation bar below), in canvas coordinates. The zoom aims
   * at its middle, so that the thing is in view in a narrow window too.
   */
  function freeRect() {
    const r = canvasRect();
    let left = 0;
    let top = 0;
    let right = r.width;
    let bottom = r.height;
    const box = (sel) => {
      const el = document.querySelector(sel);
      if (!el) return null;
      const st = getComputedStyle(el);
      const b = el.getBoundingClientRect();
      if (st.display === 'none' || st.visibility === 'hidden' || b.width < 20 || b.height < 20) return null;
      return b;
    };
    const strip = box('#strip');
    if (strip && strip.height > r.height * 0.3 && strip.right - r.left < r.width * 0.5) left = Math.max(left, strip.right - r.left);
    const bar = box('#tl');
    if (bar && bar.bottom - r.top < r.height * 0.3) top = Math.max(top, bar.bottom - r.top);
    const lage = box('#lage');
    if (lage && lage.top - r.top > r.height * 0.6) bottom = Math.min(bottom, lage.top - r.top);
    if (right - left < 200 || bottom - top < 200) return { left: 0, top: 0, right: r.width, bottom: r.height, cx: r.width / 2, cy: r.height / 2, w: r.width, h: r.height };
    return { left, top, right, bottom, cx: (left + right) / 2, cy: (top + bottom) / 2, w: right - left, h: bottom - top };
  }

  /** What a click at (sx, sy) would hit, by the study's own rules (pick / pickLine). */
  function pickAt(sx, sy) {
    const h = pick(sx, sy);
    const lf = pickLine(sx, sy);
    return {
      hit: h ? { t: h.t, id: h.pl ? 'planet:' + h.pl.id : h.id || null, pri: h.pri } : null,
      line: lf ? { id: 'fleet:' + lf.f.id } : null,
    };
  }

  /* ---------- visible cursor ---------- */
  let cursor = null;
  function cursorEl() {
    if (cursor) return cursor;
    cursor = document.createElement('div');
    cursor.id = 'nova-dev-cursor';
    cursor.setAttribute('aria-hidden', 'true');
    cursor.style.cssText =
      'position:fixed;left:0;top:0;width:22px;height:22px;margin:-11px 0 0 -11px;border:3px solid #ff4a3a;' +
      'border-radius:50%;background:rgba(255,74,58,.25);pointer-events:none;z-index:2147483647;' +
      'transition:transform .35s ease-out;transform:translate(-100px,-100px);box-shadow:0 0 12px #ff4a3a';
    document.body.appendChild(cursor);
    return cursor;
  }
  async function moveCursor(x, y, ms) {
    const c = cursorEl();
    c.style.transition = ms === 0 ? 'none' : 'transform ' + (ms === undefined ? 350 : ms) + 'ms ease-out';
    c.style.transform = 'translate(' + x + 'px,' + y + 'px)';
    if (ms !== 0) await sleep(ms === undefined ? 380 : ms + 30);
  }
  function ripple(x, y) {
    const r = document.createElement('div');
    r.style.cssText =
      'position:fixed;left:' + x + 'px;top:' + y + 'px;width:12px;height:12px;margin:-6px 0 0 -6px;' +
      'border:3px solid #ffd15a;border-radius:50%;pointer-events:none;z-index:2147483646;' +
      'transition:transform .6s ease-out,opacity .6s ease-out;opacity:1';
    document.body.appendChild(r);
    requestAnimationFrame(() => {
      r.style.transform = 'scale(5)';
      r.style.opacity = '0';
    });
    setTimeout(() => r.remove(), 700);
  }
  let showCursor = true;

  /* ---------- zoom through the player's wheel path ---------- */
  /**
   * Zooms to `level` (close|mid|max or a number) on entity `id`.
   * Every step is a real WheelEvent on the canvas at the entity's CURRENT
   * screen position, like a hand that keeps the mouse on the thing while
   * scrolling. Panning (when the entity is off screen) is a real pointer drag.
   */
  async function zoomTo(id, level) {
    const e = byId(id);
    if (!e) throw new Error('unknown entity ' + id);
    const target = typeof level === 'number' ? level : e.zoom[level || 'mid'];
    if (!target) throw new Error('unknown level ' + level);
    const r = canvasRect();
    const margin = 60;
    const free = freeRect();
    const mid = { x: free.cx, y: free.cy };
    const off = (p) => p.x < free.left + margin || p.y < free.top + margin || p.x > free.right - margin || p.y > free.bottom - margin;
    // 1. bring it into the free part of the map with a real drag (the player pans like this)
    let cur = locate(id);
    if (off(cur)) await drag(cur, mid);
    // 2. wheel steps until the camera factor is reached. The cursor glides to
    // the thing once, then sits on it: before every notch it jumps to where the
    // thing is NOW (orbits move while the zoom changes), as a hand would keep it there.
    // Whole pixels: a WheelEvent carries clientX/clientY as integers, as a mouse does.
    const at = () => {
      const s = locate(id);
      return { x: Math.round(r.left + s.x), y: Math.round(r.top + s.y) };
    };
    if (showCursor) await moveCursor(at().x, at().y);
    let guard = 0;
    const naOn = () => typeof NA !== 'undefined' && NA.on;
    let captured = null;
    while (Math.abs(Math.log(cam.k / target)) > 0.01 && guard++ < 600) {
      // The study switches to its close-up ("Nahansicht") when the wheel zooms
      // far onto something it picks near the cursor (naPick). A player lands
      // there too; the bridge stops and reports what took the zoom.
      if (naOn()) {
        captured = { view: 'Nahansicht', of: NA.sel ? { t: NA.sel.t, id: NA.sel.id || (NA.sel.f && NA.sel.f.id) || null } : null };
        break;
      }
      const p = at();
      // wheel up (negative deltaY) zooms in; at most 60 per notch, a calm wheel
      const dy = Math.max(-60, Math.min(60, -Math.log(target / cam.k) / 0.0016));
      if (showCursor) await moveCursor(p.x, p.y, 0);
      cv.dispatchEvent(new WheelEvent('wheel', { deltaY: dy, clientX: p.x, clientY: p.y, bubbles: true, cancelable: true }));
      await frame();
      if (showCursor) await moveCursor(at().x, at().y, 0);
      // Orbits move while the zoom changes: when the thing leaves the free part
      // of the map, a hand pans it back into the middle.
      const now = locate(id);
      if (off(now)) await drag(now, mid);
    }
    if (captured) {
      const f = byId(id);
      return { id, level: level || 'mid', k: num(cam.k), captured, screen: f.screen };
    }
    // final centring, a few rounds: panning is exact, the orbit moves only with the zoom
    for (let i = 0; i < 3; i++) {
      const now = locate(id);
      if (Math.hypot(now.x - mid.x, now.y - mid.y) < 1) break;
      await drag(now, mid);
    }
    await frame();
    await frame();
    const f = byId(id);
    return { id, level: level || 'mid', k: num(cam.k), screen: f.screen, centre: { x: num(mid.x), y: num(mid.y) }, pick: pickAt(f.screen.x, f.screen.y) };
  }

  /**
   * A real pointer drag on the canvas that moves the map by b - a (pan).
   * The study counts a press that moves 5 px or less as a CLICK (it would
   * select whatever is there), so the hand first moves 30 px aside and then
   * to b: the map follows the whole path, and only b - a remains.
   */
  async function drag(a, b) {
    const r = canvasRect();
    const mk = (type, p) =>
      new PointerEvent(type, {
        pointerId: 1,
        clientX: Math.round(r.left + p.x),
        clientY: Math.round(r.top + p.y),
        bubbles: true,
        cancelable: true,
        button: 0,
        buttons: type === 'pointerup' ? 0 : 1,
      });
    // A way of more than 5 px needs no step aside; a shorter one goes 8 px aside first.
    const far = Math.hypot(b.x - a.x, b.y - a.y) > 8;
    const side = far ? a : { x: a.x, y: a.y + (a.y > r.height / 2 ? -8 : 8) };
    const path = [];
    if (!far) for (let i = 1; i <= 2; i++) path.push({ x: a.x + ((side.x - a.x) * i) / 2, y: a.y + ((side.y - a.y) * i) / 2 });
    // an eased glide: slow start, slow end; longer ways take more frames
    const n = Math.round(Math.min(36, Math.max(10, Math.hypot(b.x - side.x, b.y - side.y) / 14)));
    for (let i = 1; i <= n; i++) {
      const u = i / n;
      const e = u * u * (3 - 2 * u);
      path.push({ x: side.x + (b.x - side.x) * e, y: side.y + (b.y - side.y) * e });
    }
    cv.dispatchEvent(mk('pointerdown', a));
    for (const p of path) {
      if (showCursor) await moveCursor(Math.round(r.left + p.x), Math.round(r.top + p.y), 0);
      cv.dispatchEvent(mk('pointermove', p));
      await frame();
    }
    cv.dispatchEvent(mk('pointerup', b));
    await frame();
  }

  /* ---------- the interface: ids and descriptions ---------- */
  const SEL = 'button,a[href],input,select,textarea,[data-n],[role=button],[role=tab],[data-testid],[data-sc]';
  const slug = (s) =>
    String(s || '')
      .toLowerCase()
      .replace(/ß/g, 'ss')
      .normalize('NFKD')
      .replace(/[\u0300-\u036f]/g, '')
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-|-$/g, '')
      .slice(0, 40);
  function visible(el) {
    const b = el.getBoundingClientRect();
    if (b.width < 2 || b.height < 2) return false;
    const st = getComputedStyle(el);
    if (st.visibility === 'hidden' || st.display === 'none') return false;
    // surface fields take their clicks through the surface, not through the button itself
    return st.pointerEvents !== 'none' || el.dataset.sc !== undefined;
  }
  /** Text of an element with a space between its parts ("Bauansicht Hineinzoomen ..."). */
  const textOf = (el) => {
    const parts = [];
    const walk = (n) => {
      if (n.nodeType === 3) parts.push(n.nodeValue);
      else if (n.nodeType === 1 && n.tagName !== 'svg' && n.tagName !== 'SVG') n.childNodes.forEach(walk);
    };
    walk(el);
    return parts.join(' ');
  };
  const labelOf = (el) =>
    (el.getAttribute('aria-label') || el.getAttribute('title') || textOf(el) || el.getAttribute('placeholder') || '')
      .replace(/\s+/g, ' ')
      .trim()
      .slice(0, 80);
  /** The id: data-testid, else data-n[:data-a], else role + label; duplicates get -2, -3. */
  function ui() {
    const seen = new Map();
    const list = [];
    document.querySelectorAll(SEL).forEach((el) => {
      if (el.id === 'nova-dev-cursor' || !visible(el)) return;
      const label = labelOf(el);
      const role = el.getAttribute('role') || el.tagName.toLowerCase();
      let base =
        el.getAttribute('data-testid') ||
        (el.dataset.sc !== undefined ? 'field:' + el.dataset.sc : '') ||
        (el.dataset.selact ? 'selact:' + el.dataset.selact : '') ||
        (el.dataset.n ? el.dataset.n + (el.dataset.a ? ':' + el.dataset.a : '') : '') ||
        (el.id ? '#' + el.id : '') ||
        role + ':' + slug(label);
      const n = (seen.get(base) || 0) + 1;
      seen.set(base, n);
      const id = n > 1 ? base + '~' + n : base;
      const tipText = el.getAttribute('data-tip') || '';
      const b = el.getBoundingClientRect();
      list.push({
        id,
        role,
        label,
        description: tipText.includes('|') ? tipText.slice(0, tipText.indexOf('|')) + ': ' + tipText.slice(tipText.indexOf('|') + 1) : tipText,
        enabled: !el.disabled && el.getAttribute('aria-disabled') !== 'true',
        value: 'value' in el && el.type !== 'button' ? el.value : undefined,
        screen: { x: Math.round(b.left + b.width / 2), y: Math.round(b.top + b.height / 2) },
        el,
      });
    });
    return list;
  }
  const uiPlain = () => ui().map(({ el, ...rest }) => rest);

  /**
   * Finds one element: by exact `id`, or by the patterns `idLike`, `label`,
   * `description` (regular expressions, case ignored). Of several matches the
   * one nearest the middle of the window wins, and one that is not covered wins
   * over a covered one.
   */
  function findUi(a) {
    const all = ui();
    if (typeof a === 'string') a = { id: a };
    if (Array.isArray(a.any)) {
      let last = null;
      for (const alt of a.any) {
        try {
          return findUi(alt);
        } catch (err) {
          last = err;
        }
      }
      throw last || new Error('nothing matches');
    }
    if (a.id) {
      const hit = all.find((u) => u.id === a.id);
      if (!hit) throw new Error('unknown ui id ' + a.id);
      return hit;
    }
    const rx = (v) => (v ? new RegExp(v, 'i') : null);
    const [ri, rl, rd] = [rx(a.idLike), rx(a.label), rx(a.description)];
    if (!ri && !rl && !rd) throw new Error('give id, idLike, label or description');
    const c = { x: innerWidth / 2, y: innerHeight / 2 };
    const free = (u) => {
      const t = document.elementFromPoint(u.screen.x, u.screen.y);
      return t && (t === u.el || u.el.contains(t) || (u.el.dataset.sc !== undefined && (t.id === 'map' || !!t.closest('#surf')))) ? 0 : 1;
    };
    const list = all
      .filter((u) => u.enabled && (!ri || ri.test(u.id)) && (!rl || rl.test(u.label)) && (!rd || rd.test(u.description)))
      .map((u) => ({ u, covered: free(u), d: Math.hypot(u.screen.x - c.x, u.screen.y - c.y) }))
      .sort((p, q) => p.covered - q.covered || p.d - q.d);
    if (!list.length) throw new Error('nothing matches ' + JSON.stringify(a));
    if (list[0].covered) throw new Error('every match is covered by something else: ' + JSON.stringify(a));
    return list[0].u;
  }

  async function click(a) {
    const hit = findUi(a);
    const id = hit.id;
    const { x, y } = hit.screen;
    if (showCursor) {
      await moveCursor(x, y);
      ripple(x, y);
    }
    const t = document.elementFromPoint(x, y) || hit.el;
    for (const type of ['pointerdown', 'mousedown', 'pointerup', 'mouseup', 'click'])
      t.dispatchEvent(
        new (type.startsWith('pointer') ? PointerEvent : MouseEvent)(type, {
          clientX: x,
          clientY: y,
          bubbles: true,
          cancelable: true,
          button: 0,
          pointerId: 1,
        }),
      );
    await frame();
    return { id, clicked: true };
  }
  async function fill(id, value) {
    const hit = ui().find((u) => u.id === id);
    if (!hit) throw new Error('unknown ui id ' + id);
    if (showCursor) await moveCursor(hit.screen.x, hit.screen.y);
    hit.el.focus();
    hit.el.value = value;
    hit.el.dispatchEvent(new Event('input', { bubbles: true }));
    hit.el.dispatchEvent(new Event('change', { bubbles: true }));
    return { id, value };
  }
  /** Click the map at an entity's screen position, like a player (selection rules of the study apply). */
  async function clickEntity(id) {
    const e = byId(id);
    if (!e) throw new Error('unknown entity ' + id);
    const r = canvasRect();
    const cx = r.left + e.screen.x;
    const cy = r.top + e.screen.y;
    if (showCursor) {
      await moveCursor(cx, cy);
      ripple(cx, cy);
    }
    const mk = (type) =>
      new PointerEvent(type, { pointerId: 1, clientX: cx, clientY: cy, bubbles: true, cancelable: true, button: 0 });
    cv.dispatchEvent(mk('pointerdown'));
    cv.dispatchEvent(mk('pointerup'));
    await frame();
    return { id, at: e.screen, selection: state().selection };
  }

  /** Click the map at a point of the canvas (x, y from its top left corner). */
  async function clickAt(x, y) {
    const r = canvasRect();
    const cx = Math.round(r.left + x);
    const cy = Math.round(r.top + y);
    if (showCursor) {
      await moveCursor(cx, cy);
      ripple(cx, cy);
    }
    const mk = (type) =>
      new PointerEvent(type, { pointerId: 1, clientX: cx, clientY: cy, bubbles: true, cancelable: true, button: 0 });
    cv.dispatchEvent(mk('pointerdown'));
    cv.dispatchEvent(mk('pointerup'));
    await frame();
    return { at: { x, y }, selection: state().selection };
  }
  /**
   * Test help: holds a flying fleet at a share of its way (0 = start, 1 = target),
   * so that a test can put a ship in front of a world. `progress: null` lets it fly again.
   */
  async function holdFleet(id, progress) {
    const f = flightList().find((x) => 'fleet:' + x.id === id);
    if (!f) throw new Error('unknown fleet ' + id);
    if (f.ghost) throw new Error(id + ' is planned, not flying');
    // While held the fleet must not arrive (the study removes arrived fleets):
    // its flight time is stretched and put back on release.
    if (progress === null || progress === undefined) {
      delete f.frac;
      if (f.heldDur !== undefined) {
        f.dur = f.heldDur;
        delete f.heldDur;
      }
    } else {
      f.frac = Math.min(1, Math.max(0, +progress));
      if (f.dur !== undefined && f.heldDur === undefined) {
        f.heldDur = f.dur;
        f.dur = 1e9;
      }
    }
    await frame();
    await frame();
    const e = byId(id); // a released fleet may arrive at once and be gone
    return { id, progress: num(fracOf(f)), screen: e ? e.screen : null, arrived: !e };
  }

  /* ---------- a caption, so that a watcher reads what happens ---------- */
  let cap = null;
  function say(text) {
    if (!cap) {
      cap = document.createElement('div');
      cap.id = 'nova-dev-say';
      cap.setAttribute('aria-live', 'polite');
      cap.style.cssText =
        'position:fixed;left:50%;bottom:62px;transform:translateX(-50%);max-width:min(720px,80vw);padding:8px 16px;' +
        'background:rgba(20,12,8,.92);border:1px solid #ff4a3a;color:#f3e9d2;font:500 15px/1.35 "EB Garamond",Georgia,serif;' +
        'border-radius:4px;pointer-events:none;z-index:2147483645;text-align:center;transition:opacity .3s';
      document.body.appendChild(cap);
    }
    cap.textContent = text ? 'KI-Steuerung: ' + text : '';
    cap.style.opacity = text ? '1' : '0';
    return { say: text || '' };
  }

  /** Zooms onto a thing until the study opens its close-up ("Nahansicht"). */
  async function closeUp(id) {
    const e = byId(id);
    if (!e) throw new Error('unknown entity ' + id);
    if (typeof NA === 'undefined') throw new Error('the study has no close-up');
    if (NA.on) naClose();
    let r = null;
    for (const k of [e.zoom.mid, e.zoom.max, e.zoom.max * 3, e.zoom.max * 9]) {
      r = await zoomTo(id, k);
      if (r.captured) break;
    }
    await sleep(400);
    return { id, closeUp: state().closeUp, k: num(cam.k) };
  }
  async function leaveCloseUp() {
    if (typeof NA !== 'undefined' && NA.on) naClose();
    await frame();
    return { closeUp: state().closeUp };
  }
  async function key(k) {
    for (const type of ['keydown', 'keyup'])
      (document.activeElement || document.body).dispatchEvent(new KeyboardEvent(type, { key: k, bubbles: true, cancelable: true }));
    await frame();
    return { key: k };
  }

  function state() {
    return {
      camera: { x: num(cam.x), y: num(cam.y), k: num(cam.k) },
      viewport: { w: W, h: H },
      flying: !!fly,
      selection: S.sel
        ? {
            t: S.sel.t,
            id: S.sel.f
              ? 'fleet:' + S.sel.f.id
              : S.sel.pl
                ? 'planet:' + S.sel.pl.id
                : S.sel.t === 'msh' && (S.sel.mid || S.sel.id)
                  ? 'mothership:' + (S.sel.mid || S.sel.id)
                  : undefined,
          }
        : null,
      windows: S.wins.map((w) => ({ id: w.id, type: w.type })),
      closeUp: typeof NA !== 'undefined' && NA.on ? { t: NA.sel && NA.sel.t, id: NA.sel && (NA.sel.id || (NA.sel.f && NA.sel.f.id)) } : null,
    };
  }

  /** What is in the picture: state, the things whose centre is on screen (by kind, nearest the middle first), the open windows' buttons. */
  function view() {
    const r = canvasRect();
    const on = entities()
      .filter((e) => e.screen.x >= 0 && e.screen.y >= 0 && e.screen.x <= r.width && e.screen.y <= r.height)
      .map((e) => ({ ...e, fromCentre: Math.round(Math.hypot(e.screen.x - r.width / 2, e.screen.y - r.height / 2)) }))
      .sort((p, q) => p.fromCentre - q.fromCentre);
    const kinds = {};
    on.forEach((e) => {
      (kinds[e.kind] = kinds[e.kind] || []).push(e);
    });
    const brief = (e) => ({ id: e.id, name: e.name, screen: e.screen, fromCentre: e.fromCentre });
    return {
      state: state(),
      level: cam.k < 0.5 ? 'Universum/Galaxie' : cam.k < 8 ? 'Galaxie/Systeme' : cam.k < 150 ? 'System/Welten' : 'Nahaufnahme',
      onScreen: Object.fromEntries(Object.entries(kinds).map(([k, v]) => [k, v.slice(0, 12).map(brief)])),
      counts: Object.fromEntries(Object.entries(kinds).map(([k, v]) => [k, v.length])),
      surface: typeof SF !== 'undefined' && SF.on ? { world: SF.wid, fields: uiPlain().filter((u) => u.id.startsWith('field:')).length } : null,
      buttons: uiPlain()
        .filter((u) => !u.id.startsWith('field:'))
        .map((u) => u.id + ' = ' + u.label)
        .slice(0, 120),
    };
  }

  const OPS = {
    view: () => view(),
    entities: (a) => entities(a).map((e) => e),
    ui: () => uiPlain(),
    state: () => state(),
    zoomTo: (a) => zoomTo(a.id, a.level),
    click: (a) => click(a),
    fill: (a) => fill(a.id, a.value),
    clickEntity: (a) => clickEntity(a.id),
    pickAt: (a) => pickAt(a.x, a.y),
    clickAt: (a) => clickAt(a.x, a.y),
    holdFleet: (a) => holdFleet(a.id, a.progress),
    closeUp: (a) => closeUp(a.id),
    leaveCloseUp: () => leaveCloseUp(),
    key: (a) => key(a.key),
    say: (a) => say(a.text),
    run: (a) => run(a.steps),
    demo: (a) => {
      const d = DEMOS[a.name || 'tour'];
      if (!d) throw new Error('unknown demo; known: ' + Object.keys(DEMOS).join(', '));
      // `fast` keeps the steps and cuts the reading pauses, for tests
      return run(a.fast ? d.map((st) => ({ ...st, pause: st.pause ? Math.min(st.pause, 700) : 0 })) : d);
    },
    wait: async (a) => {
      await sleep(Math.min(20000, Math.max(0, +a.ms || 0)));
      return { waited: +a.ms || 0 };
    },
    cursor: (a) => {
      showCursor = a.on !== false;
      return { cursor: showCursor };
    },
  };
  /**
   * Plays a list of steps in order: [{op, args, optional, pause}]. A step that
   * fails stops the run unless it is `optional`. `pause` waits after the step (ms).
   */
  let running = false;
  async function run(steps) {
    if (running) throw new Error('a run is already playing');
    running = true;
    const demoButton = document.getElementById('nova-dev-demo');
    if (demoButton) demoButton.style.display = 'none';
    const log = [];
    try {
      for (const st of steps || []) {
        try {
          const r = await exec(st.op, st.args);
          log.push({ op: st.op, ok: true, brief: JSON.stringify(r).slice(0, 160) });
        } catch (err) {
          log.push({ op: st.op, ok: false, error: String(err && err.message ? err.message : err) });
          if (!st.optional) break;
        }
        if (st.pause) await sleep(st.pause);
      }
    } finally {
      running = false;
      if (demoButton) demoButton.style.display = '';
    }
    return { steps: log.length, of: (steps || []).length, failed: log.filter((l) => !l.ok).length, log };
  }

  /* A tour of about two minutes (Peter, 2026-12-08): a world, a building, an
     upgrade, out of the system, to the Aschenkrone and its mothership. */
  const DEMOS = {
    tour: [
      { op: 'cursor', args: { on: true } },
      { op: 'leaveCloseUp' },
      { op: 'say', args: { text: 'Ich schalte zuerst die Tipps aus, damit die Karte frei ist.' }, pause: 1500 },
      { op: 'click', args: { label: '^Alle Tipps aus' }, optional: true, pause: 800 },
      { op: 'say', args: { text: 'Mit dem Mausrad fahre ich auf die Heimatwelt Aurelia.' } },
      { op: 'zoomTo', args: { id: 'planet:1:27:4', level: 'mid' }, pause: 1200 },
      { op: 'say', args: { text: 'Ein Klick auf den Planeten wählt ihn aus.' } },
      { op: 'clickEntity', args: { id: 'planet:1:27:4' }, pause: 3000 },
      { op: 'say', args: { text: 'Ich öffne die Bauansicht und gehe näher an die Oberfläche.' } },
      { op: 'click', args: { label: '^Bauansicht' }, optional: true, pause: 1200 },
      { op: 'click', args: { idLike: '^selact:x$' }, optional: true, pause: 600 },
      { op: 'zoomTo', args: { id: 'planet:1:27:4', level: 520 }, pause: 2500 },
      { op: 'click', args: { label: '^Alle Tipps aus' }, optional: true, pause: 600 },
      { op: 'say', args: { text: 'Ein freies Feld: ein Klick öffnet das Kreismenü.' } },
      { op: 'click', args: { idLike: '^field:', description: ': Frei\\|' }, pause: 3500 },
      { op: 'say', args: { text: 'Ich wähle die Adamantbohrung und bestätige den Bau.' } },
      { op: 'click', args: { label: '^Adamantbohrung' }, pause: 3500 },
      { op: 'click', args: { label: '^Bauen$' }, pause: 5000 },
      { op: 'say', args: { text: 'Jetzt ein Ausbau: ein bestehendes Gebäude bekommt eine Stufe mehr.' } },
      {
        op: 'click',
        args: { any: [{ idLike: '^field:', label: 'Adamant-Gew' }, { idLike: '^field:', label: 'Sonnenkathedrale' }, { idLike: '^field:', description: 'Stufe \\d' }] },
        pause: 3500,
      },
      { op: 'click', args: { any: [{ label: '^Ausbauen' }, { label: '^In die H' }] }, pause: 1500 },
      { op: 'click', args: { label: '^(Bauen|Ausbauen|Best)' }, optional: true, pause: 4000 },
      { op: 'say', args: { text: 'Ich verlasse die Welt: erst das System, dann die ganze Galaxie.' } },
      { op: 'zoomTo', args: { id: 'system:1:27', level: 'close' }, pause: 2500 },
      { op: 'zoomTo', args: { id: 'galaxy:1', level: 'close' }, pause: 2500 },
      { op: 'say', args: { text: 'Draußen im tiefen Raum liegt die Aschenkrone, ein Supernova-Überrest.' } },
      { op: 'zoomTo', args: { id: 'site:sn', level: 'close' }, pause: 3000 },
      { op: 'say', args: { text: 'Dort liegt das Mutterschiff „Geduld“. Ein Klick wählt es aus.' } },
      { op: 'clickEntity', args: { id: 'mothership:m1' }, pause: 4500 },
      { op: 'click', args: { idLike: '^selact:x$' }, optional: true, pause: 800 },
      { op: 'say', args: { text: 'Wer weiter hineinzoomt, landet in der Nahansicht des Schiffs.' } },
      { op: 'closeUp', args: { id: 'mothership:m1' }, pause: 1500 },
      { op: 'click', args: { idLike: '^selact:x$' }, optional: true, pause: 22000 },
      { op: 'say', args: { text: 'Das war die Runde. Jeder Schritt war ein echter Klick oder ein echtes Mausrad.' }, pause: 5000 },
      { op: 'say', args: { text: '' } },
    ],
  };

  async function exec(op, args) {
    if (!OPS[op]) throw new Error('unknown op ' + op + '; known: ' + Object.keys(OPS).join(', '));
    return OPS[op](args || {});
  }

  /* A button that plays the tour, so that it does not depend on anyone sending a command. */
  {
    const b = document.createElement('button');
    b.id = 'nova-dev-demo';
    b.type = 'button';
    b.textContent = '▶ KI-Vorführung';
    b.title = 'Spielt die Vorführung der KI-Steuerung ab (etwa zwei Minuten)';
    b.style.cssText =
      'position:fixed;right:14px;bottom:62px;z-index:2147483644;padding:8px 14px;background:#2a1108;color:#f3e9d2;' +
      'border:1px solid #ff4a3a;border-radius:4px;font:500 13px Cinzel,Georgia,serif;letter-spacing:.06em;cursor:pointer';
    b.onclick = async () => {
      if (running) return;
      await run(DEMOS.tour);
    };
    document.body.appendChild(b);
  }

  window.NovaDev = { marker: NOVA_DEV_BRIDGE, entities, ui: uiPlain, state, exec, pickAt, ops: Object.keys(OPS) };

  /* ---------- live follow in the artifact: commands through the database ---------- */
  (async function remote() {
    if (typeof claude === 'undefined' || !claude.use) return;
    let db;
    try {
      db = await claude.use('db');
    } catch (e) {
      return;
    }
    if (!db) return;
    const born = Date.now() - 3000;
    const handled = new Set();
    let queue = Promise.resolve();
    db.collection('devq').onSnapshot((snap) => {
      snap.docs.forEach((d) => {
        const c = d.data();
        if (!c || handled.has(d.id) || !(c.ts >= born)) return;
        handled.add(d.id);
        queue = queue.then(async () => {
          let res;
          try {
            res = { ok: true, result: await exec(c.op, c.args) };
          } catch (err) {
            res = { ok: false, error: String(err && err.message ? err.message : err) };
          }
          let json = JSON.stringify(res);
          if (json.length > 200000) json = JSON.stringify({ ok: true, truncated: true, head: json.slice(0, 190000) });
          await db.doc('devr/' + d.id).set({ ts: Date.now(), op: c.op, json });
        });
      });
    });
    window.NovaDev.remote = true;
  })();
})();
