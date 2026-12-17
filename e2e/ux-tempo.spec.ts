// UX6 and UX7 (okf/design/ux-checks.md, #143): the speed of the game page
// (Core Web Vitals LCP, INP, CLS) and the zoom of the map, where no target
// may jump in its opacity from one step of the mouse wheel to the next.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { enter, seed } from './support';
import { karte } from './karte';
import { LIMITS, UX_STEP_MS } from './ux';

const MENU = readFileSync(
  new URL('../server/resources/js/shell/menu.ts', import.meta.url),
  'utf8',
);
const KEYS = [...MENU.matchAll(/key: '([^']+)',\s*title: '/g)].map(
  ([, key]) => key,
);
const PERCENTILE = 0.95;
/** Wheel steps in one direction before the zoom must have reached its end. */
const MAX_STEPS = 150;
/** One notch of a mouse wheel in pixels, as browsers send it. */
const NOTCH = 100;

test.beforeEach(({ page }) => page.setDefaultTimeout(UX_STEP_MS));

test('Tempo: LCP, INP und CLS der Spielseite', async ({ page, request }) => {
  await page.addInitScript(() => {
    const store = { lcp: 0, cls: 0, events: new Map<number, number>() };
    (window as unknown as { __tempo: typeof store }).__tempo = store;
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries()) store.lcp = entry.startTime;
    }).observe({ type: 'largest-contentful-paint', buffered: true });
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries() as (PerformanceEntry & {
        value: number;
        hadRecentInput: boolean;
      })[])
        if (!entry.hadRecentInput) store.cls += entry.value;
    }).observe({ type: 'layout-shift', buffered: true });
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries() as (PerformanceEntry & {
        interactionId: number;
      })[])
        if (entry.interactionId)
          store.events.set(
            entry.interactionId,
            Math.max(
              store.events.get(entry.interactionId) ?? 0,
              entry.duration,
            ),
          );
    }).observe({
      type: 'event',
      buffered: true,
      durationThreshold: 16,
    } as PerformanceObserverInit);
  });
  await enter(page, await seed(request, 'laufende-runde'), 'spieler');
  await page.waitForLoadState('networkidle');
  for (const key of KEYS) {
    await page.getByRole('button', { name: 'Menü' }).click();
    await page.locator(`[data-open="${key}"]`).click();
    await expect(page.locator(`[data-window="${key}"]`)).toBeVisible();
  }
  const measured = await page.evaluate((percentile) => {
    const store = (
      window as unknown as {
        __tempo: { lcp: number; cls: number; events: Map<number, number> };
      }
    ).__tempo;
    const durations = [...store.events.values()].sort((one, two) => one - two);
    const at = Math.min(
      durations.length - 1,
      Math.floor(durations.length * percentile),
    );
    return { lcp: store.lcp, cls: store.cls, inp: durations[at] ?? 0 };
  }, PERCENTILE);
  test.info().annotations.push({
    type: 'tempo',
    description: JSON.stringify(measured),
  });
  expect(measured.lcp, 'LCP in ms').toBeLessThanOrEqual(LIMITS.lcp_ms);
  expect(measured.inp, 'INP (p95) in ms').toBeLessThanOrEqual(LIMITS.inp_ms);
  expect(measured.cls, 'CLS').toBeLessThanOrEqual(LIMITS.cls);
});

test('Zoom: kein Ziel der Karte springt in der Deckkraft', async ({
  page,
  request,
}) => {
  await enter(page, await seed(request, 'laufende-runde'), 'spieler');
  const map = karte(page);
  await expect(map).toHaveAttribute('data-ruht', 'true');
  const box = (await map.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  const alphas = () =>
    page
      .locator('[data-ziel]')
      .evaluateAll((buttons) =>
        Object.fromEntries(
          buttons.map((button) => [
            button.getAttribute('data-ziel'),
            button.getAttribute('data-alpha'),
          ]),
        ),
      );
  let worst = { jump: 0, target: '', zoom: '' };
  for (const direction of [-1, 1]) {
    let before = await alphas();
    for (let step = 0; step < MAX_STEPS; step++) {
      const zoom = await map.getAttribute('data-zoom');
      await page.mouse.wheel(0, direction * NOTCH);
      await expect(map).toHaveAttribute('data-ruht', 'true');
      const after = await alphas();
      for (const target of new Set([
        ...Object.keys(before),
        ...Object.keys(after),
      ])) {
        const was = before[target];
        const now = after[target];
        expect(
          target in after ? now : was,
          `data-alpha an ${target}`,
        ).not.toBeNull();
        const jump = Math.abs(Number(now ?? 0) - Number(was ?? 0));
        if (jump > worst.jump) worst = { jump, target, zoom: zoom ?? '' };
      }
      before = after;
      if ((await map.getAttribute('data-zoom')) === zoom) break;
    }
  }
  expect(
    worst.jump,
    `größter Sprung an ${worst.target} bei Zoom ${worst.zoom}`,
  ).toBeLessThanOrEqual(LIMITS.zoom_sprung);
});
