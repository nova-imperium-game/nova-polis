// The 76 scenarios of the study as acceptance tests of the game
// (studie-v3/metrik/szenarien.js). A scenario passes when the facts a player
// needs for the decision are visible and the action that carries it out can
// be pressed. The steps are ported where they do not depend on the study's
// own markup; a CSS selector of the study fails as „nicht portiert“ until the
// game gives it a stable handle. The map steps (xy, hit, sys, ring, pt and the
// button `#z-home`) run on the handles of the map (e2e/karte.ts).
import { createRequire } from 'node:module';
import { expect, test } from '@playwright/test';
import { enter, seed } from './support';
import { clicksOf, loose, perform, place, type Scenario } from './schritte';
import {
  CLICK_LIMIT,
  LIMITS,
  decisionScore,
  measurePlace,
  UX_STEP_MS,
} from './ux';

const require = createRequire(import.meta.url);
const scenarios = require('../studie-v3/metrik/szenarien.js') as Scenario[];

for (const scenario of scenarios) {
  test(
    `Szenario ${scenario.id}: ${scenario.t}`,
    { tag: scenario.req.map((req) => `@${req}`) },
    async ({ page, request }) => {
      const seeded = await seed(request, `szenario-${scenario.id}`);
      await enter(page, seeded, 'spieler');
      for (const step of scenario.steps) await perform(page, scenario.id, step);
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

// UX1 and UX2 (okf/design/ux-checks.md, #143): the click limit of the owner
// and the decision readiness of the study, per scenario. The score is kept
// as an annotation for the mean (scripts/ux-score.ts).
for (const scenario of scenarios) {
  test(`Entscheidungsreife ${scenario.id}: ${scenario.t}`, async ({
    page,
    request,
  }, testInfo) => {
    page.setDefaultTimeout(UX_STEP_MS);
    const seeded = await seed(request, `szenario-${scenario.id}`);
    await enter(page, seeded, 'spieler');
    let clicks = 0;
    for (const step of scenario.steps) {
      await perform(page, scenario.id, step);
      clicks += clicksOf(step);
    }
    const where = place(scenario.surf);
    expect(where, `Fläche ${scenario.surf} portiert`).toBeTruthy();
    const surface = page.locator(where!).last();
    // the place has its final state: loaded and the requests answered
    await expect(surface).toBeVisible();
    await expect(surface).not.toContainText('Lädt …');
    await page.waitForLoadState('networkidle');
    const measured = await measurePlace(
      surface,
      scenario.fx.map(([, pattern]) => loose(pattern)),
      loose(scenario.act),
    );
    expect(measured, 'Ort der Entscheidung').toBeTruthy();
    const score = decisionScore(measured!, clicks);
    testInfo.annotations.push({
      type: 'entscheidungsreife',
      description: String(score),
    });
    const fast = CLICK_LIMIT.schnell.ids.includes(scenario.id);
    const limit = fast ? CLICK_LIMIT.schnell.ort : CLICK_LIMIT.ort;
    expect(clicks, `Klicks bis zum Ort (Grenze ${limit})`).toBeLessThanOrEqual(
      limit,
    );
    expect(
      score,
      `Entscheidungsreife (fehlt: ${scenario.fx
        .filter((_, index) => !measured!.found[index])
        .map(([fact]) => fact)
        .join(', ')})`,
    ).toBeGreaterThanOrEqual(LIMITS.entscheidungsreife_min);
  });
}
