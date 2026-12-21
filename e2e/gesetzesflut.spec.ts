// The flood of laws, the council and the form of the seat (ideas section 87,
// couplings Z27 to Z44 of studie-v3/metrik/zusammenspiel.js), ported as a
// player sees them: seed a realm, pass laws through „Hof und Politik“, read
// the numbers the windows show. Written red first
// (tests/red-list/e2e-gesetzesflut.txt).
import {
  expect,
  test,
  type Browser,
  type Locator,
  type Page,
} from '@playwright/test';
import { enter, openWindow, seed, type Seeded } from './support';

type Request = Parameters<typeof seed>[0];

/** The seats of the council as the window „Der Rat“ names them. */
const OFFICES = [
  'Kämmerer',
  'Marschall',
  'Späherin',
  'Astronomin',
  'Sprecher des Herolds',
];

/** The start loyalty of a seat (`politics.loyalty_start`). */
const LOYALTY_START = 60;

async function begin(
  page: Page,
  request: Request,
  situation: string,
): Promise<Seeded> {
  const seeded = await seed(request, `szenario-${situation}`);
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'politik');
  return seeded;
}

/** Opens (or reads again) a tab of „Hof und Politik“. */
async function tab(page: Page, key: string): Promise<Locator> {
  const politik = page.locator('[data-window="politik"]');
  if (!(await politik.isVisible())) await openWindow(page, 'politik');
  await politik
    .getByRole('navigation', { name: 'Reiter' })
    .locator(`[data-a="${key}"]`)
    .click();
  const window = page.locator(`[data-window="${key}"]`);
  await expect(window).toBeVisible();
  return window;
}

/** The laws that count now and the window in weeks, from the tab „Gesetze“. */
async function flood(page: Page): Promise<{ weeks: number; laws: number }> {
  const laws = await tab(page, 'politik:gesetze');
  await expect(laws).toContainText(/Gesetze in \d+ Wochen: \d+/);
  const text = await laws.innerText();
  const found = /Gesetze in (\d+) Wochen: (\d+)/.exec(text);
  expect(found, 'Gesetze in … Wochen: …').toBeTruthy();
  return { weeks: Number(found![1]), laws: Number(found![2]) };
}

/** Sets a law through its buttons: a law of the realm in „Folgen im Detail“,
 * an administrative law with „Gilt“/„Aus“ in the tab „Gesetze“. Waits until
 * the count of the flood has moved. */
async function enact(page: Page, code: string, option: number) {
  const before = (await flood(page)).laws;
  const laws = page.locator('[data-window="politik:gesetze"]');
  // The buttons render after the text: wait for them before counting.
  await expect(laws.locator('[data-a^="gz:"]').first()).toBeVisible();
  const direct = laws.locator(`[data-n="gesetz"][data-a="${code}:${option}"]`);
  let button = direct;
  if ((await direct.count()) === 0) {
    await laws.locator(`[data-a="gz:${code}"]`).click();
    button = page
      .locator(`[data-window="gz:${code}"]`)
      .locator(`[data-n="gesetz"][data-a="${code}:${option}"]`);
  }
  await expect(button, `${code}:${option} lässt sich erlassen`).toBeEnabled();
  await button.click();
  await expect
    .poll(async () => (await flood(page)).laws, `${code}:${option} erlassen`)
    .not.toBe(before);
}

/** The loyalty of every seat, from the window „Der Rat“ (Berater). */
async function loyalties(page: Page): Promise<Record<string, number>> {
  const council = await tab(page, 'rat');
  await expect(council).toContainText('Treue');
  const seats: Record<string, number> = {};
  for (const line of await council.locator('li').allInnerTexts()) {
    const office = OFFICES.find((name) => line.startsWith(`${name} `));
    const loyalty = /Treue (\d+)/.exec(line);
    if (office && loyalty && !line.includes('Sitz leer'))
      seats[office] = Number(loyalty[1]);
  }
  return seats;
}

/** The mood of every world, from the tab „Welten“. */
async function moods(page: Page): Promise<Record<string, number>> {
  const worlds = await tab(page, 'politik:welten');
  await expect(worlds).toContainText('Stimmung');
  const found: Record<string, number> = {};
  for (const section of await worlds.locator('section').all()) {
    const name = (await section.locator('h3').innerText()).trim();
    const mood = /Stimmung (-?\d+)/.exec(await section.innerText());
    if (mood) found[name] = Number(mood[1]);
  }
  return found;
}

/** The admin fast-forwards the clock of the round (a test instance). */
async function fastForward(browser: Browser, seeded: Seeded, span: string) {
  const context = await browser.newContext();
  const admin = await context.newPage();
  await enter(admin, seeded, 'admin');
  await admin.goto('/admin/uhr');
  const before = await admin.getByTestId('spielzeit').textContent();
  await admin.getByLabel('Vorspulen um').fill(span);
  await admin.getByRole('button', { name: 'Vorspulen' }).click();
  await expect(admin.getByTestId('spielzeit')).not.toHaveText(before ?? '');
  await context.close();
}

async function reload(page: Page) {
  await page.reload();
  await openWindow(page, 'politik');
}

/** Waits until every seat shows less loyalty than in `before`: the window
 * „Der Rat“ may still show the old numbers right after a law counts. */
async function everyLower(page: Page, before: Record<string, number>) {
  expect(Object.keys(before)).toHaveLength(OFFICES.length);
  await expect
    .poll(async () => {
      const after = await loyalties(page);
      return OFFICES.filter((office) => !(after[office]! < before[office]!));
    })
    .toEqual([]);
}

test('Ab dem dritten Gesetz in acht Wochen sinkt die Haltung jedes Beraters, und das Gesetz gilt trotzdem', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-rat');
  const before = await loyalties(page);
  await enact(page, 'steuer', 2);
  await everyLower(page, before);
  await expect(await tab(page, 'politik:gesetze')).toContainText(
    'Steuern: hoch',
  );
});

test('Die ersten zwei Gesetze nimmt der Rat hin, ab dem dritten sinkt die Treue jedes Ratssitzes', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-leer');
  const start = await loyalties(page);
  await enact(page, 'steuer', 2);
  await enact(page, 'wehr', 1);
  expect(await loyalties(page)).toEqual(start);
  await enact(page, 'zoll', 1);
  await everyLower(page, start);
});

test('Jede Welt misst die Flut an ihrer eigenen Form: unter einem Statthalter murren Volksherrschaft und Ständerat, Statthalter-Welten nicht', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-rat');
  const before = await moods(page);
  // an administrative law moves no mood itself: only the flood does
  await enact(page, 'quiet', 1);
  const after = await moods(page);
  expect(after['KESTREL'], 'Kestrel (Ständerat)').toBeLessThan(
    before['KESTREL']!,
  );
  expect(after['NOX'], 'Nox (Volksherrschaft)').toBeLessThan(before['NOX']!);
  expect(after['GOLGATHA'], 'Golgatha (Statthalter)').toBe(before['GOLGATHA']);
  expect(after['VESPER'], 'Vesper (Statthalter)').toBe(before['VESPER']);
});

test('Nach acht Wochen zählt ein Gesetz nicht mehr: das nächste kostet wieder nichts', async ({
  page,
  request,
  browser,
}) => {
  test.setTimeout(60_000);
  const seeded = await begin(page, request, 'flut-rat');
  await enact(page, 'steuer', 2);
  const flut = page.locator('[data-window="gz:flut"]');
  await (
    await tab(page, 'politik:gesetze')
  )
    .locator('[data-a="gz:flut"]')
    .click();
  await expect(flut).toContainText(/nächstes: −\d+ Haltung/);
  const { weeks } = await flood(page);
  await fastForward(browser, seeded, `${weeks}d`);
  await reload(page);
  expect((await flood(page)).laws).toBe(0);
  await (
    await tab(page, 'politik:gesetze')
  )
    .locator('[data-a="gz:flut"]')
    .click();
  await expect(flut).toContainText('nächstes: ohne Unmut');
});

test('Das Bild des Rates murrt erst, wenn mehr Gesetze zählen, als er hinnimmt', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-rat');
  const council = await tab(page, 'rat');
  await expect(council).toContainText('Haltung des Rates zu dir');
  await expect(council).not.toContainText('murrt');
  await enact(page, 'zoll', 0);
  await expect(await tab(page, 'rat')).toContainText(
    /Er murrt über 3 Gesetze in \d+ Wochen/,
  );
});

test('Was die Gesetzesflut vorher zeigt, tritt genau so ein (Treue und Ständerat)', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-rat');
  await (
    await tab(page, 'politik:gesetze')
  )
    .locator('[data-a="gz:flut"]')
    .click();
  const flut = page.locator('[data-window="gz:flut"]');
  await expect(flut).toContainText('Treue heute');
  const preview: Record<string, number> = {};
  for (const line of await flut.locator('li').allInnerTexts()) {
    const after = /heute -?\d+, danach (-?\d+)/.exec(line);
    const office = OFFICES.find((name) => line.startsWith(`Rat: ${name} `));
    if (after && office) preview[office] = Number(after[1]);
    if (after && line.startsWith('Kestrel: Ständerat'))
      preview['KESTREL'] = Number(after[1]);
  }
  expect(Object.keys(preview)).toHaveLength(OFFICES.length + 1);
  await enact(page, 'quiet', 1);
  const seats = await loyalties(page);
  for (const office of OFFICES)
    expect(seats[office], office).toBe(preview[office]);
  expect((await moods(page))['KESTREL'], 'Kestrel').toBe(preview['KESTREL']);
});

test('Das Wesen wirkt mit: der gründliche Kämmerer verliert mehr Treue als der treue Marschall', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-rat');
  await expect(await tab(page, 'rat')).toContainText(/Kämmerer .*gründlich/s);
  const before = await loyalties(page);
  await enact(page, 'steuer', 2);
  const after = await loyalties(page);
  const treasurer = before['Kämmerer']! - after['Kämmerer']!;
  const marshal = before['Marschall']! - after['Marschall']!;
  expect(marshal).toBeGreaterThan(0);
  expect(treasurer).toBeGreaterThan(marshal);
});

test('Ein Verwaltungsgesetz zählt wie jedes Gesetz: das dritte kostet Haltung', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-leer');
  await enact(page, 'pr', 0);
  await enact(page, 'quiet', 1);
  const before = await loyalties(page);
  await enact(page, 'build', 0);
  expect((await flood(page)).laws).toBe(3);
  await everyLower(page, before);
});

test('Unter 30 Treue blockiert ein Sitz die Gesetze seines Bereichs: der Kämmerer lässt keine Steuern durch', async ({
  page,
  request,
}) => {
  await begin(page, request, 'rat-blockiert');
  await (
    await tab(page, 'politik:gesetze')
  )
    .locator('[data-a="gz:steuer"]')
    .click();
  const taxes = page.locator('[data-window="gz:steuer"]');
  await expect(taxes.locator('[data-a="steuer:2"]')).toBeDisabled();
  await expect(taxes).toContainText(/Gesperrt: Kämmerer .* blockiert/);
  await enact(page, 'wehr', 1);
  await expect(await tab(page, 'politik:gesetze')).toContainText(
    'Wehrpflicht: Pflicht',
  );
});

/** Adamant per hour of a world in the empire overview. */
async function adamant(page: Page, world: string): Promise<number> {
  await openWindow(page, 'tabellen');
  const row = page
    .locator('[data-window="tabellen"] tbody tr')
    .filter({ hasText: world });
  const cell = await row.locator('td').nth(4).innerText();
  return Number(cell.replace(/\./g, ''));
}

test('Unter 15 Treue fällt ein Sitz ab: der Kämmerer geht, die Förderung sinkt um 20 %, neu besetzen hebt das auf', async ({
  page,
  request,
}) => {
  await begin(page, request, 'rat-faellt-ab');
  await enact(page, 'wake', 0);
  const council = await tab(page, 'rat');
  await expect(council).toContainText('Kämmerer: Sitz leer');
  const gone = await adamant(page, 'Aurelia');
  await council.locator('[data-n="besetzen"][data-a="kaem"]').click();
  await expect(await tab(page, 'rat')).not.toContainText('Kämmerer: Sitz leer');
  // A new treasurer starts loyal: the yield of the full council is the base.
  const restored = await adamant(page, 'Aurelia');
  expect(restored).toBeGreaterThan(gone);
  expect(gone / restored).toBeCloseTo(0.8, 1);
});

test('Eine ehrgeizige Ratsherrin rebelliert statt zu gehen: jede Welt verliert Stimmung', async ({
  page,
  request,
}) => {
  await begin(page, request, 'rat-aufruhr');
  const before = await moods(page);
  await enact(page, 'pr', 0);
  await expect(await tab(page, 'rat')).toContainText('Späherin: Sitz leer');
  const after = await moods(page);
  expect(Object.keys(before).length).toBeGreaterThan(1);
  for (const world of Object.keys(before))
    expect(after[world], world).toBeLessThan(before[world]!);
});

test('Jede Woche gewinnt ein Sitz 2 Treue zurück, höchstens bis zum Anfangswert', async ({
  page,
  request,
  browser,
}) => {
  test.setTimeout(60_000);
  const seeded = await begin(page, request, 'rat-erholt');
  const start = (await loyalties(page))['Kämmerer']!;
  expect(start).toBe(LOYALTY_START - 3);
  await fastForward(browser, seeded, '1d');
  await reload(page);
  expect((await loyalties(page))['Kämmerer']).toBe(LOYALTY_START - 1);
  await fastForward(browser, seeded, '1d');
  await reload(page);
  expect((await loyalties(page))['Kämmerer']).toBe(LOYALTY_START);
});

/** Gives the seat world Aurelia a form in the tab „Welten“. */
async function seatForm(page: Page, form: string) {
  const worlds = await tab(page, 'politik:welten');
  const aurelia = worlds.locator('section').filter({
    has: page.getByRole('heading', { name: 'AURELIA', exact: true }),
  });
  await aurelia.getByRole('button', { name: form, exact: true }).click();
  await expect(
    (await tab(page, 'politik:welten'))
      .locator('section')
      .filter({ has: page.getByRole('heading', { name: 'AURELIA' }) }),
  ).toContainText(`Herrschaftsform: ${form}`);
}

/** The free laws and the cost of the n-th law, from „Gesetzesflut“. */
async function curve(page: Page): Promise<{ free: number; costs: number[] }> {
  await (
    await tab(page, 'politik:gesetze')
  )
    .locator('[data-a="gz:flut"]')
    .click();
  const flut = page.locator('[data-window="gz:flut"]');
  await expect(flut).toContainText(/ohne Unmut: \d+/);
  const text = await flut.innerText();
  const free = /ohne Unmut: (\d+)/.exec(text);
  expect(free, 'ohne Unmut: …').toBeTruthy();
  const costs = [...text.matchAll(/\d+\. Gesetz\s+[−+±]?(\d+) Haltung/g)].map(
    (found) => Number(found[1]),
  );
  return { free: Number(free![1]), costs };
}

test('Die Form am Herrschersitz bestimmt die Schwelle: unter Volksherrschaft kostet erst das vierte Gesetz, unter Ständerat schon das zweite', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-leer');
  await seatForm(page, 'Volksherrschaft');
  const people = await curve(page);
  expect(people.free).toBe(3);
  expect(people.costs[2]).toBe(0);
  expect(people.costs[3]).toBeGreaterThan(0);
  await seatForm(page, 'Ständerat');
  const estates = await curve(page);
  expect(estates.free).toBe(1);
  expect(estates.costs[0]).toBe(0);
  expect(estates.costs[1]).toBeGreaterThan(0);
});

test('Unter Volksherrschaft beruhigt ein Aufheben: ein Gesetz fällt aus der Zählung', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-volk');
  await enact(page, 'steuer', 2);
  await enact(page, 'wehr', 1);
  expect((await flood(page)).laws).toBe(2);
  await enact(page, 'steuer', 1);
  expect((await flood(page)).laws).toBe(1);
});

test('Unter Ständerat blockieren die Häuser Gesetze zu ihren Rechten, solange ihre Stimmung unter 50 liegt; Aufheben geht', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-staende');
  await (
    await tab(page, 'politik:gesetze')
  )
    .locator('[data-a="gz:steuer"]')
    .click();
  const taxes = page.locator('[data-window="gz:steuer"]');
  await expect(taxes.locator('[data-a="steuer:2"]')).toBeDisabled();
  await expect(taxes).toContainText(/Häuser im Ständerat .* blockieren/);
  await enact(page, 'recht', 1);
  await expect(await tab(page, 'politik:gesetze')).toContainText(
    'Recht der Völker: gleiches Recht',
  );
  await enact(page, 'zoll', 0);
  await expect(await tab(page, 'politik:gesetze')).toContainText(
    'Handel: frei',
  );
});

test('Unter Tyrannei blockiert der Rat aus Angst nicht; unter 15 Treue flieht der Kämmerer, die übrigen Berater laufen über', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-tyrannei');
  await enact(page, 'steuer', 2);
  const council = await tab(page, 'rat');
  await expect(council).toContainText('Kämmerer: Sitz leer');
  await expect(council).toContainText('Späherin: Sitz leer');
  await expect(page.locator('body')).toContainText(
    /Späherin.*(läuft|lief).*über|Späherin.*übergelaufen/,
  );
});

test('Unter Tyrannei zählt ein Aufheben doppelt', async ({ page, request }) => {
  await begin(page, request, 'tyrannei');
  await enact(page, 'steuer', 2);
  expect((await flood(page)).laws).toBe(1);
  await enact(page, 'steuer', 1);
  expect((await flood(page)).laws).toBe(3);
});

test('Unter Volksherrschaft merkt sich das Volk eine Flut länger: über fünf Gesetze zählen sie 12 statt 6 Wochen', async ({
  page,
  request,
}) => {
  await begin(page, request, 'volk-flut');
  expect(await flood(page)).toEqual({ weeks: 6, laws: 5 });
  await enact(page, 'steuer', 0);
  expect(await flood(page)).toEqual({ weeks: 12, laws: 6 });
});
