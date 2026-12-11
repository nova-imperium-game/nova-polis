// The 76 scenarios of the study as acceptance tests of the game
// (studie-v3/metrik/szenarien.js). A scenario passes when the facts a player
// needs for the decision are visible and the action that carries it out can
// be pressed. The steps are ported where they do not depend on the study's
// own markup; a map step (xy, hit, sys, ring, pt) and a CSS selector of the
// study fail as „nicht portiert“ until the game gives them a stable handle.
import { createRequire } from 'node:module';
import { expect, test, type Page } from '@playwright/test';
import { enter, openWindow, seed } from './support';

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

async function perform(page: Page, step: Step): Promise<void> {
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
      for (const step of scenario.steps) await perform(page, step);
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
