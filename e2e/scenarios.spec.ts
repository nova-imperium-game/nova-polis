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
  in?: string;
  prep?: string;
  [other: string]: unknown;
}

interface Scenario {
  id: string;
  req: string[];
  t: string;
  steps: Step[];
  surf: string;
  fx: [string, RegExp][];
  act: RegExp;
}

const require = createRequire(import.meta.url);
const scenarios = require('../studie-v3/metrik/szenarien.js') as Scenario[];

// The places of the study and their stable handles in the game
// (okf/architecture/shell.md). A selector of the study made only of
// `data-n`/`data-a` is the same in the game and runs as it is.
const PLACES: [string, string][] = [
  ['#wins > *:last-child', '[data-window] >> nth=-1'],
  ['#lage .lline .lcnt', '[data-band-counter]'],
  ['#lage .lline .lmain', '[data-band-main]'],
  ['#lage .ltabs', '[data-lage-tabs]'],
  ['#lage .lbody', '[data-lage-body]'],
  ['#lage', '[data-lage]'],
  ['#sel', '[data-window="auswahl"]'],
  ['.menu', '[data-menu-panel]'],
  ['#hz', '[data-n="open"][data-a="astro"]'],
];
const ACTION_ONLY = /^(?:\[data-[na]\^?=(?:"[^"]*"|[^\]"]*)\])+$/;
const MAP_STEPS = ['xy', 'hit', 'sys', 'ring', 'pt', 'n'];

/** The handle of the game for a place of the study, or null. */
function place(selector: string): string | null {
  for (const [study, game] of PLACES) {
    if (selector === study) return game;
    if (selector.startsWith(`${study} `)) {
      const rest = place(selector.slice(study.length + 1));
      return rest ? `${game} >> ${rest}` : null;
    }
  }
  return ACTION_ONLY.test(selector) ? selector : null;
}

/** The study measured the visible text (innerText), so case does not count. */
function loose(pattern: RegExp): RegExp {
  return pattern.flags.includes('i')
    ? pattern
    : new RegExp(pattern.source, `${pattern.flags}i`);
}

async function perform(page: Page, step: Step): Promise<void> {
  if (step.prep) return; // the seed of the scenario builds the situation
  if (step.win) return openWindow(page, step.win);
  if (step.row) return page.getByText(loose(step.row)).first().click();
  if (typeof step.c === 'string') {
    const scope = typeof step.in === 'string' ? place(step.in) : 'body';
    if (!scope) throw new Error(`Schritt nicht portiert: in ${step.in}`);
    return page
      .locator(scope)
      .getByText(new RegExp(step.c, 'i'))
      .first()
      .click();
  }
  if (step.q === '#menu-b')
    return page.getByRole('button', { name: 'Menü' }).click();
  const handle = step.q ? place(step.q) : null;
  if (handle) return page.locator(handle).first().click();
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
      const where = place(scenario.surf);
      expect(where, `Fläche ${scenario.surf} portiert`).toBeTruthy();
      const surface = page.locator(where!).last();
      for (const [fact, pattern] of scenario.fx) {
        await expect(surface, `Tatsache „${fact}“`).toContainText(
          loose(pattern),
          { useInnerText: true },
        );
      }
      await expect(
        surface.getByRole('button', { name: loose(scenario.act) }).first(),
      ).toBeEnabled();
    },
  );
}
