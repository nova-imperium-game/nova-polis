// The couplings of supply with mood and missions in the study
// (studie-v3/metrik/zusammenspiel.js L01, L05, L06; values in
// studie-v3/quellen/jsZ56.txt; issue #331 „Geklärt“, points 1 to 4): hunger
// lowers the mood of a world, and „Der Lotse ohne Gilde“ offers a choice by
// the standing with the Raumfahrergilde and one by a shortage of food.
//
// Scenario hunger-und-lotse (new, seeded as `szenario-hunger-und-lotse`,
// e.g. in server/src/game/seeds/missions.rs or politics.rs): Lea's realm of
// the study; her capital wants food and has had none for at least one week
// of politics, so it carries the memory „Hunger“ and counts as hungry
// (`politics::hunger::hungry`); her standing with the Raumfahrergilde is the
// start (50, under the 60 of `missions.lotse_ask_standing`); the mission
// „Der Lotse ohne Gilde“ is open at step „a“. The numbers are those of
// crates/polis-config/params.toml. Written red first (tests/red-list.txt).
import { expect, test, type Locator, type Page } from '@playwright/test';
import { enter, openWindow, seed } from './support';

async function start(page: Page, request: Parameters<typeof seed>[0]) {
  const seeded = await seed(request, 'szenario-hunger-und-lotse');
  await enter(page, seeded, 'spieler');
}

/** The tab „Welten“ of „Hof und Politik“: every world with its mood. */
async function worlds(page: Page): Promise<Locator> {
  await openWindow(page, 'politik');
  await page
    .locator('[data-window="politik"]')
    .getByRole('navigation', { name: 'Reiter' })
    .locator('[data-a="politik:welten"]')
    .click();
  const window = page.locator('[data-window="politik:welten"]');
  await expect(window).toBeVisible();
  return window;
}

/** The window of „Der Lotse ohne Gilde“, opened from „Missionen“. */
async function lotse(page: Page): Promise<Locator> {
  await openWindow(page, 'missionen');
  await page
    .locator('[data-window="missionen"] [data-n="dtopen"][data-a="mis:lotse"]')
    .click();
  const window = page.locator('[data-window="mis:lotse"]');
  await expect(window).toContainText('Der Lotse ohne Gilde');
  return window;
}

/** The line of a choice in the window of a mission, with its button. */
function choice(window: Locator, label: string) {
  const line = window.locator('li').filter({
    has: window.page().locator('[data-n="miopt"]', { hasText: label }),
  });
  return {
    line,
    button: line.locator('[data-n="miopt"]', { hasText: label }),
  };
}

test('L01 Hunger senkt die Stimmung der Welt und steht in ihren Gründen', async ({
  page,
  request,
}) => {
  await start(page, request);
  const window = await worlds(page);
  await expect(window).toContainText(/Hunger −\d+/);
});

test('L05 Die Raumfahrergilde vorher fragen ist erst ab Ansehen 60 offen und sagt warum', async ({
  page,
  request,
}) => {
  await start(page, request);
  const window = await lotse(page);
  const ask = choice(window, 'Die Raumfahrergilde vorher fragen');
  await expect(ask.button).toBeDisabled();
  await expect(ask.line).toContainText(
    /Erst ab Ansehen 60 bei der Raumfahrergilde\. Jetzt: \d+\./,
  );
});

test('L06 Der Lotse bietet Nahrung an, solange eine Welt hungert', async ({
  page,
  request,
}) => {
  await start(page, request);
  const window = await lotse(page);
  const food = choice(window, 'Ihn Nahrung fliegen lassen');
  await expect(food.button).toBeEnabled();
  await expect(food.line).not.toContainText(
    'Keine deiner Welten hungert gerade.',
  );
  await food.button.click();
  const worldsWindow = await worlds(page);
  await expect(worldsWindow).not.toContainText(/Hunger −\d+/);
});
