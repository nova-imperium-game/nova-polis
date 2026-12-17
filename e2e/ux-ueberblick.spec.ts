// UX5 (okf/design/ux-checks.md, #143): the overview questions of the study
// (studie-v3/metrik/fragen.js) in the game. A question has no single place:
// the player looks at the places where he would look, and the overview
// readiness says how much of the answer stands together (ueberblick.js).
// The situation of a question is seeded as `frage-<id>`.
import { createRequire } from 'node:module';
import { expect, test } from '@playwright/test';
import { enter, seed } from './support';
import { loose, perform, place, type Step } from './schritte';
import { LIMITS, overviewScore, UX_STEP_MS } from './ux';

interface Question {
  id: string;
  q: string;
  fx: [string, RegExp][];
  orte: [string, Step[], string][];
}

const require = createRequire(import.meta.url);
const questions = require('../studie-v3/metrik/fragen.js') as Question[];

test.beforeEach(({ page }) => page.setDefaultTimeout(UX_STEP_MS));

for (const question of questions) {
  test(`Überblick ${question.id}: ${question.q}`, async ({
    page,
    request,
  }, testInfo) => {
    const seeded = await seed(request, `frage-${question.id}`);
    const places: boolean[][] = [];
    const missing: string[] = [];
    for (const [name, steps, surface] of question.orte) {
      await enter(page, seeded, 'spieler');
      let found = question.fx.map(() => false);
      try {
        for (const step of steps) await perform(page, question.id, step);
        const where = place(surface);
        if (!where) throw new Error(`Fläche ${surface} nicht portiert`);
        const text = await page.locator(where).last().innerText();
        found = question.fx.map(([, pattern]) => loose(pattern).test(text));
      } catch (error) {
        missing.push(`${name}: ${String(error).split('\n')[0]}`);
      }
      places.push(found);
    }
    const score = overviewScore(places, question.fx.length);
    testInfo.annotations.push({
      type: 'ueberblicksreife',
      description: String(score),
    });
    expect(
      score,
      `Überblicksreife (Orte ohne Antwort: ${missing.join(' · ') || 'keine'})`,
    ).toBeGreaterThanOrEqual(LIMITS.ueberblicksreife_min);
  });
}
