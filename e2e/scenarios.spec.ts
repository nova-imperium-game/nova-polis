// The 76 scenarios of the study as acceptance tests of the game
// (studie-v3/metrik/szenarien.js). A scenario passes when the facts a player
// needs for the decision are visible and the action that carries it out can
// be pressed. The steps are ported where they do not depend on the study's
// own markup; a CSS selector of the study fails as „nicht portiert“ until the
// game gives it a stable handle. The map steps (xy, hit, sys, ring, pt and the
// button `#z-home`) run on the handles of the map (e2e/karte.ts).
import { createRequire } from 'node:module';
import { expect, test, type Page } from '@playwright/test';
import { enter, openWindow, seed } from './support';
import { fliege, ruhe, triff } from './karte';

interface Step {
  c?: string;
  q?: string;
  row?: RegExp;
  win?: string;
  prep?: string;
  [other: string]: unknown;
}

interface Scenario {
  id: string;
  req: string[];
  t: string;
  steps: Step[];
  fx: [string, RegExp][];
  act: RegExp;
}

const require = createRequire(import.meta.url);
const scenarios = require('../studie-v3/metrik/szenarien.js') as Scenario[];

// The counter of the band „Braucht dich“ of the study, the one CSS step with
// a meaning in the game.
const BAND_COUNTER = '#lage .lline .lcnt';
const MAP_STEPS = ['xy', 'hit', 'sys', 'ring', 'pt', 'n'];

// A click on pixels of the study's map (xy) or on a point of its plane (pt)
// has no meaning in the game; each one is ported to the target it hit there
// (okf/architecture/map.md). `heim` is the player's own world.
const MAP_TARGETS: Record<string, string> = {
  ausspaehen: 'planet:1:29:7',
  'eigene-welt-karte': 'heim',
  piratengebiet: 'piraten',
};

async function mapStep(
  page: Page,
  scenario: string,
  step: Step,
): Promise<boolean> {
  if (step.q === '#z-home') {
    await page.locator('[data-karte-heim]').click();
    await ruhe(page);
    return true;
  }
  if (typeof step.sys === 'string') {
    await fliege(page, `sys:${step.sys}`, 'system');
    return true;
  }
  if (typeof step.ring === 'string') {
    await fliege(page, `sys:${step.ring}`, 'galaxie');
    await triff(page, `sys:${step.ring}`);
    return true;
  }
  const hit = step.hit as { t: string; id?: string } | undefined;
  const target = hit
    ? hit.id
      ? `${hit.t}:${hit.id}`
      : hit.t
    : 'xy' in step || 'pt' in step
      ? MAP_TARGETS[scenario]
      : undefined;
  if (!target) return false;
  if (target === 'heim') {
    const home = page.locator('[data-ziel^="planet:"][data-eigen="true"]');
    await triff(page, (await home.first().getAttribute('data-ziel'))!);
    return true;
  }
  if (!target.includes(':')) {
    // a kind without an id: the first target of that kind on screen
    const first = page.locator(`[data-ziel^="${target}:"]`).first();
    await triff(page, (await first.getAttribute('data-ziel'))!);
    return true;
  }
  await fliege(page, target);
  await triff(page, target);
  return true;
}

async function perform(
  page: Page,
  scenario: string,
  step: Step,
): Promise<void> {
  if (await mapStep(page, scenario, step)) return;
  if (step.prep) return; // the seed of the scenario builds the situation
  if (step.win) return openWindow(page, step.win);
  if (step.row) return page.getByText(step.row).first().click();
  if (typeof step.c === 'string')
    return page.getByText(new RegExp(step.c)).first().click();
  if (step.q === BAND_COUNTER)
    return page.locator('[data-band-counter]').click();
  const kind =
    MAP_STEPS.find((key) => key in step) ??
    (step.q ? `q ${step.q}` : JSON.stringify(step));
  throw new Error(`Schritt nicht portiert: ${kind}`);
}

for (const scenario of scenarios) {
  test(
    `Szenario ${scenario.id}: ${scenario.t}`,
    { tag: scenario.req.map((req) => `@${req}`) },
    async ({ page, request }) => {
      const seeded = await seed(request, `szenario-${scenario.id}`);
      await enter(page, seeded, 'spieler');
      for (const step of scenario.steps) await perform(page, scenario.id, step);
      const surface = page.locator('[data-window]').last();
      for (const [fact, pattern] of scenario.fx) {
        await expect(surface, `Tatsache „${fact}“`).toContainText(pattern);
      }
      await expect(
        surface.getByRole('button', { name: scenario.act }).first(),
      ).toBeEnabled();
    },
  );
}
