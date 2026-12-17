// UX3 and UX4 (okf/design/ux-checks.md, #143): every window of the menu,
// in a running round, against the design rules of the study
// (studie-v3/metrik/designregeln.js, proben.js) on three devices and against
// axe-core (WCAG 2.0 to 2.2, A and AA) on the desktop and the phone. A window
// that is not built yet fails.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { enter, seed } from './support';
import {
  LIMITS,
  axeFindings,
  designFindings,
  openBuiltWindow,
  UX_STEP_MS,
} from './ux';

const MENU = readFileSync(
  new URL('../server/resources/js/shell/menu.ts', import.meta.url),
  'utf8',
);
const WINDOWS = [...MENU.matchAll(/key: '([^']+)',\s*title: '([^']+)'/g)].map(
  ([, key, title]) => ({ key, title }),
);
const AXE_DEVICES = ['Desktop', 'Handy'];

test.beforeEach(({ page }) => page.setDefaultTimeout(UX_STEP_MS));

for (const [name, device] of Object.entries(LIMITS.geraete)) {
  test.describe(name, () => {
    test.use({
      viewport: { width: device.width, height: device.height },
      hasTouch: device.mobil,
    });
    for (const { key, title } of WINDOWS) {
      test(`Designregeln ${key} (${name}): ${title}`, async ({
        page,
        request,
      }) => {
        await enter(page, await seed(request, 'laufende-runde'), 'spieler');
        const selector = await openBuiltWindow(page, key);
        expect(await designFindings(page, selector, device.mobil)).toEqual([]);
      });
      if (!AXE_DEVICES.includes(name)) continue;
      test(`Barrierefreiheit ${key} (${name}): ${title}`, async ({
        page,
        request,
      }) => {
        await enter(page, await seed(request, 'laufende-runde'), 'spieler');
        const selector = await openBuiltWindow(page, key);
        expect(await axeFindings(page, selector)).toEqual([]);
      });
    }
  });
}
