// The couplings of trade and pirates in the study (studie-v3/metrik/
// zusammenspiel.js Z01–Z07, issue #220 „Geklärt“): the escort of a route
// („tresc“) and the raid on a nest („pirhunt“) and what they do to loss,
// influence, relations and the sheet. Scenario geleit-und-nest
// (server/src/game/seeds/trade.rs): Lea's Aschenweg from Aurelia to
// Eisenfall, plundered by Kaltmark's Aschennest (70 %), the Kartell holds
// 44 % in the market of Eisenfall, Lea has 6 Abfangjäger and 6 Jagdkreuzer
// standing at home. Written red first
// (tests/red-list/e2e-zusammenspiel-handel.txt).
import { expect, test, type Locator, type Page } from '@playwright/test';
import { enter, openWindow, seed } from './support';
import { fliege, triff } from './karte';

async function start(page: Page, request: Parameters<typeof seed>[0]) {
  const seeded = await seed(request, 'szenario-geleit-und-nest');
  await enter(page, seeded, 'spieler');
}

/** The window of the Aschenweg, opened from „Handel und Routen“. */
async function route(page: Page): Promise<Locator> {
  await openWindow(page, 'handel');
  await page
    .locator('[data-window="handel"] [data-n="open"][data-a^="route:"]')
    .first()
    .click();
  const window = page.locator('[data-window^="route:"]');
  await expect(window).toBeVisible();
  return window;
}

/** Puts the escort on the Aschenweg in its window. */
async function escort(page: Page): Promise<Locator> {
  const window = await route(page);
  await window.locator('[data-n="geleit"]').click();
  return window;
}

/** The row of the market of Eisenfall in „Einfluss und Korridore“. */
async function eisenfallInfluence(page: Page): Promise<Locator> {
  await openWindow(page, 'einfluss');
  return page
    .locator('[data-window="einfluss"] li')
    .filter({ hasText: 'Kartell' })
    .first();
}

/** The Aschennest picked on the map: the window `auswahl`. */
async function nest(page: Page): Promise<Locator> {
  const mark = page.locator('[data-ziel^="piraten:"]').first();
  await expect(mark, 'Piratennest auf der Karte').toBeAttached();
  const key = (await mark.getAttribute('data-ziel'))!;
  // an opened window scrolls the page; the map's data-x/data-y are taken
  // with the page at the top
  await page.evaluate(() => window.scrollTo(0, 0));
  await fliege(page, key);
  await triff(page, key);
  const window = page.locator('[data-window="auswahl"]');
  await expect(window).toContainText('Piratengebiet');
  return window;
}

/** Raids the Aschennest from its window on the map. */
async function raid(page: Page): Promise<void> {
  const window = await nest(page);
  await window.locator('[data-n="ausheben"]').click();
  await expect(page.locator('[data-ziel^="piraten:"]')).toHaveCount(0);
}

/** A number the text of `place` shows in the first group of `pattern`. */
async function numberIn(place: Locator, pattern: RegExp): Promise<number> {
  await expect(place).toContainText(pattern);
  const found = (await place.innerText()).match(pattern);
  expect(found, `${pattern}`).toBeTruthy();
  return Number(found![1]);
}

const GUILD = /Dein Ansehen bei ihr: (\d+)/;
const KALTMARK = /Ansehen bei Kaltmark: (\d+) von 100/;

test('Z01 Geleit senkt den Verlust im Piratengebiet', async ({
  page,
  request,
}) => {
  await start(page, request);
  const window = await route(page);
  await expect(window).toContainText('Geleit: Verlust sinkt von 70 % auf 21 %');
  await window.locator('[data-n="geleit"]').click();
  await expect(window).toContainText(
    'Ein Geleitschiff fliegt mit: Verlust 21 %',
  );
});

test('Z02 Geleit hebt den Einfluss entlang der Route und beendet den Streit', async ({
  page,
  request,
}) => {
  await start(page, request);
  const row = await eisenfallInfluence(page);
  await expect(row).toContainText('du 55 % · Kontrolle · umstritten');
  await expect(row).toContainText('Kartell 44 %');
  await escort(page);
  await expect(row).toContainText('du 62 % · Kontrolle');
  await expect(row).not.toContainText('umstritten');
  await expect(row).toContainText('Kartell 38 %');
});

test('Z03 Geleit verschlechtert keine Beziehung', async ({ page, request }) => {
  await start(page, request);
  await openWindow(page, 'tore');
  const gates = page.locator('[data-window="tore"]');
  const guild = await numberIn(gates, GUILD);
  await openWindow(page, 'handel');
  const handel = page.locator('[data-window="handel"]');
  const kaltmark = await numberIn(handel, KALTMARK);
  const window = await escort(page);
  await expect(window).toContainText('Ein Geleitschiff fliegt mit');
  await expect(handel).toContainText(
    `Ansehen bei Kaltmark: ${kaltmark} von 100`,
  );
  await expect(gates).toContainText(`Dein Ansehen bei ihr: ${guild} `);
});

test('Z04 Geleit nimmt das Anliegen der geplünderten Route aus dem Schieber', async ({
  page,
  request,
}) => {
  await start(page, request);
  await page.locator('[data-band-main]').click();
  const need = page
    .locator('[data-lage-body] [data-notice$=":pluender"]')
    .filter({ hasText: 'Aschenweg wird geplündert' });
  await expect(need).toHaveCount(1);
  await need.locator('[data-n="lgo"]').first().click();
  const window = page.locator('[data-window^="route:"]');
  await window.locator('[data-n="geleit"]').click();
  await expect(window).toContainText('Ein Geleitschiff fliegt mit');
  await expect(page.locator('[data-notice$=":pluender"]')).toHaveCount(0);
  await expect(page.locator('[data-band-main]')).not.toContainText(
    'Aschenweg wird geplündert',
  );
});

test('Z05 Nest ausheben kostet Ansehen beim Schutzherrn Kaltmark und bringt Ansehen bei der Gilde', async ({
  page,
  request,
}) => {
  await start(page, request);
  await openWindow(page, 'tore');
  const gates = page.locator('[data-window="tore"]');
  const guild = await numberIn(gates, GUILD);
  await openWindow(page, 'handel');
  const handel = page.locator('[data-window="handel"]');
  const kaltmark = await numberIn(handel, KALTMARK);
  const window = await nest(page);
  await expect(window).toContainText(
    `Schutzherr: Kaltmark · dein Ansehen dort: ${kaltmark} von 100`,
  );
  await expect(window).toContainText('Nest ausheben braucht 12 Jäger');
  const consequence =
    /Folge: Ansehen bei Kaltmark sinkt von (\d+) auf (\d+), bei der Raumfahrergilde \+(\d+)/;
  await expect(window).toContainText(consequence);
  const [, from, to, thanks] = (await window.innerText()).match(consequence)!;
  expect(Number(from)).toBe(kaltmark);
  expect(Number(to)).toBeLessThan(kaltmark);
  expect(Number(thanks)).toBeGreaterThan(0);
  await window.locator('[data-n="ausheben"]').click();
  await expect(page.locator('[data-ziel^="piraten:"]')).toHaveCount(0);
  await expect(handel).toContainText(`Ansehen bei Kaltmark: ${to} von 100`);
  await expect(gates).toContainText(
    `Dein Ansehen bei ihr: ${Math.min(guild + Number(thanks), 100)} `,
  );
});

test('Z06 Nest ausheben macht die Route wieder befahrbar', async ({
  page,
  request,
}) => {
  await start(page, request);
  await openWindow(page, 'handel');
  const market = page
    .locator('[data-window="handel"] li')
    .filter({ hasText: /Markt .*Eisenfall/ })
    .first();
  await expect(market).toContainText('Risiko 70 %: Aschennest');
  await raid(page);
  await expect(market).toContainText('Risiko 0 %: kein Piratengebiet am Weg');
  await expect(page.locator('[data-band-main]')).not.toContainText(
    'Aschenweg wird geplündert',
  );
});

test('Z07 Nest ausheben lässt den Einfluss wieder fließen', async ({
  page,
  request,
}) => {
  await start(page, request);
  const row = await eisenfallInfluence(page);
  await expect(row).toContainText('du 55 % · Kontrolle · umstritten');
  await raid(page);
  await expect(row).toContainText('du 62 % · Kontrolle');
  await expect(row).not.toContainText('umstritten');
});
