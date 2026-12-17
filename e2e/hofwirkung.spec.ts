// What the court does to the realm (ideas section 87, couplings Z45 to Z52 of
// studie-v3/metrik/zusammenspiel.js and Z42; the model is jsZ59 and jsZ60 in
// studie-v3/quellen): the form of the seat moves the mood of every world, and
// each seat of the council works in its own area: the marshal on flights,
// the spymaster on reports, the astronomer on research, the herald on
// feasts and gifts. Ported as a player sees it; written red first.
import {
  expect,
  test,
  type Browser,
  type Locator,
  type Page,
} from '@playwright/test';
import { enter, openWindow, seed, type Seeded } from './support';

type Request = Parameters<typeof seed>[0];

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

/** The loyalty of every seated advisor, from „Der Rat“. */
async function loyalties(page: Page): Promise<Record<string, number>> {
  const council = await tab(page, 'rat');
  await expect(council).toContainText('Treue');
  const seats: Record<string, number> = {};
  for (const line of await council.locator('li').allInnerTexts()) {
    const office =
      /^(Kämmerer|Marschall|Späherin|Astronomin|Sprecher des Herolds) /.exec(
        line,
      );
    const loyalty = /Treue (\d+)/.exec(line);
    if (office && loyalty && !line.includes('Sitz leer'))
      seats[office[1]!] = Number(loyalty[1]);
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

/** The section of a world in the tab „Welten“; the seat when `name` is null. */
async function worldSection(page: Page, name: string | null): Promise<Locator> {
  const worlds = await tab(page, 'politik:welten');
  return name
    ? worlds.locator('section').filter({
        has: page.getByRole('heading', { name, exact: true }),
      })
    : worlds.locator('section').filter({ hasText: /Herrschersitz: [+−]/ });
}

/** Gives the seat world a form in the tab „Welten“. */
async function seatForm(page: Page, form: string) {
  await (
    await worldSection(page, null)
  )
    .getByRole('button', { name: form, exact: true })
    .click();
  await expect(await worldSection(page, null)).toContainText(
    `Herrschaftsform: ${form}`,
  );
}

/** What the next law costs a seat, from the window „Gesetzesflut“. */
async function nextLoyalty(page: Page, office: string): Promise<number> {
  await (
    await tab(page, 'politik:gesetze')
  )
    .locator('[data-a="gz:flut"]')
    .click();
  const flut = page.locator('[data-window="gz:flut"]');
  await expect(flut).toContainText('Treue heute');
  for (const line of await flut.locator('li').allInnerTexts()) {
    const after = /heute -?\d+, danach (-?\d+)/.exec(line);
    if (after && line.startsWith(`Rat: ${office} `)) return Number(after[1]);
  }
  throw new Error(`Gesetzesflut nennt ${office} nicht`);
}

/** The laws of the realm a player can switch back and forth. */
const LAWS = ['zoll', 'steuer', 'recht', 'wehr'];

/** Passes some law of the realm (none of `avoid`) and waits until it counts. */
async function anyLaw(page: Page, avoid: string[]) {
  for (const code of LAWS.filter((law) => !avoid.includes(law))) {
    const laws = await tab(page, 'politik:gesetze');
    const before = await laws.innerText();
    await laws.locator(`[data-a="gz:${code}"]`).click();
    const detail = page.locator(`[data-window="gz:${code}"]`);
    await expect(detail).toContainText('DEINE MÖGLICHKEITEN');
    // The buttons render after the text: wait for them (enabled or not)
    // before counting the enabled ones, or a slow run sees none.
    const options = detail.locator(`[data-n="gesetz"][data-a^="${code}:"]`);
    await expect(options.first()).toBeVisible();
    const button = options.and(page.locator(':enabled')).first();
    if ((await button.count()) === 0) continue;
    await button.click();
    await expect
      .poll(async () => (await tab(page, 'politik:gesetze')).innerText())
      .not.toBe(before);
    return;
  }
  throw new Error('kein Gesetz lässt sich erlassen');
}

/** Passes laws until the loyalty of `office` is under `below`, never under
 * `floor` (the flood is the way a player loses a seat's favour). */
async function lower(
  page: Page,
  office: string,
  below: number,
  floor: number,
  avoid: string[],
): Promise<number> {
  for (let round = 0; round < 12; round++) {
    const now = (await loyalties(page))[office];
    expect(now, `${office} sitzt noch im Rat`).toBeDefined();
    if (now! < below) return now!;
    const next = await nextLoyalty(page, office);
    expect(next, `${office} fiele unter ${floor}`).toBeGreaterThanOrEqual(
      floor,
    );
    await anyLaw(page, avoid);
  }
  throw new Error(`${office} fällt nicht unter ${below}`);
}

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

/** „3 T“, „5 h“, „40 Min“ in minutes. */
function minutes(text: string): number {
  const found = /(\d+) (T|h|Min)\b/.exec(text);
  expect(found, `Dauer in „${text}“`).toBeTruthy();
  const unit = { T: 1440, h: 60, Min: 1 }[found![2] as 'T' | 'h' | 'Min'];
  return Number(found![1]) * unit;
}

test('Wird die Herrscherwelt eine Volksherrschaft, steigt die Stimmung der Volksherrschaft Nox dauerhaft; unter Tyrannei sinkt sie', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-rat');
  const start = (await moods(page))['NOX']!;
  await seatForm(page, 'Volksherrschaft');
  expect((await moods(page))['NOX']).toBeGreaterThan(start);
  await seatForm(page, 'Tyrannei');
  expect((await moods(page))['NOX']).toBeLessThan(start);
  await seatForm(page, 'Statthalter');
  expect((await moods(page))['NOX']).toBe(start);
});

test('Der Umzug des Sitzes nennt, wie die Form am neuen Sitz auf jede Welt wirkt, und genau das tritt ein', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-rat');
  const before = await moods(page);
  const nox = await worldSection(page, 'NOX');
  const note = await nox
    .locator('li')
    .filter({ hasText: 'Herrschersitz hierher verlegen' })
    .innerText();
  const bonus = Number(/Folge: Nox \+(\d+) Stimmung/.exec(note)?.[1]);
  const fit = /Herrschaftsform am Sitz wird Volksherrschaft: ([^.[]+)/.exec(
    note,
  );
  expect(fit, 'der Umzug nennt die Passung der Formen').toBeTruthy();
  const told: Record<string, number> = {};
  for (const [, world, sign, value] of fit![1]!.matchAll(
    /(\p{L}+) ([+−-])(\d+)/gu,
  ))
    told[world!.toUpperCase()] = (sign === '+' ? 1 : -1) * Number(value);
  expect(Object.keys(told).length).toBeGreaterThan(0);
  await nox.locator('[data-n="sitz"]').click();
  await expect(await worldSection(page, 'NOX')).toContainText(
    'Herrschersitz: +',
  );
  const after = await moods(page);
  for (const world of Object.keys(before)) {
    const seat = world === 'NOX' ? bonus : world === 'AURELIA' ? -bonus : 0;
    expect(after[world]! - before[world]!, world).toBe(
      seat + (told[world] ?? 0),
    );
  }
});

test('Fällt die Treue des Marschalls unter 50, dauert jeder Flug 10 % länger, und der Flugauftrag sagt es', async ({
  page,
  request,
}) => {
  test.setTimeout(60_000);
  await begin(page, request, 'angreifen');
  const order = async () => {
    await openWindow(page, 'ziele');
    await page.locator('[data-n="z45att"][data-a="1:29:7"]').click();
    const attack = page.locator('[data-window="angriff:1:29:7"]');
    await expect(attack).toContainText('Flugzeit');
    return attack
      .locator('li')
      .filter({ hasText: 'Flugzeit' })
      .first()
      .innerText();
  };
  const loyal = await order();
  expect(loyal).not.toContain('Marschall');
  await lower(page, 'Marschall', 50, 30, ['wehr']);
  const grumbling = await order();
  expect(grumbling).toMatch(/\+10 % Marschall, Treue \d+/);
  expect(minutes(grumbling)).toBeGreaterThanOrEqual(minutes(loyal));
});

/** The knowledge line of the Auspex report on Eisenfall. */
async function knowledge(page: Page): Promise<string> {
  await page.reload();
  await page.locator('[data-band-main]').click();
  await page
    .locator('[data-lage-tabs] button', { hasText: 'BERICHTE' })
    .click();
  await page
    .locator('[data-lage-body]')
    .getByText(/Auspex-Bericht .*Eisenfall/)
    .first()
    .click();
  const report = page.locator('[data-window^="report:"]');
  await expect(report).toContainText('■ Ausbau');
  return report
    .getByText(/■ Ausbau/)
    .first()
    .innerText();
}

/** The report of 1:29:7 is 20 hours old: building is fresh for 24 hours, a
 * quarter faster it is not, a tenth faster it still is. */
async function reportAt20Hours(
  page: Page,
  request: Request,
  browser: Browser,
): Promise<void> {
  const seeded = await begin(page, request, 'bericht-lesen');
  await fastForward(browser, seeded, '18h');
  await expect(await knowledge(page)).toMatch(
    /■ Ausbau frisch.*▲ Flotte und Lager altert/,
  );
}

test('Sabotiert die Späherin (Treue unter 30), altern Berichte um ein Viertel schneller', async ({
  page,
  request,
  browser,
}) => {
  test.setTimeout(90_000);
  await reportAt20Hours(page, request, browser);
  await lower(page, 'Späherin', 30, 0, []);
  expect(await knowledge(page)).toMatch(
    /■ Ausbau altert.*▲ Flotte und Lager veraltet/,
  );
});

test('Unter Tyrannei sabotiert kein Berater (drakonische Strafen): unter 30 Treue bleibt es bei −10 %', async ({
  page,
  request,
  browser,
}) => {
  test.setTimeout(90_000);
  await reportAt20Hours(page, request, browser);
  await lower(page, 'Späherin', 30, 15, []);
  expect(await knowledge(page)).toContain('■ Ausbau altert');
  await seatForm(page, 'Tyrannei');
  expect((await loyalties(page))['Späherin']).toBeLessThan(30);
  expect(await knowledge(page)).toMatch(
    /■ Ausbau frisch.*▲ Flotte und Lager altert/,
  );
});

test('Fällt die Treue der Astronomin unter 50, dauert neue Forschung 10 % länger', async ({
  page,
  request,
}) => {
  test.setTimeout(60_000);
  await begin(page, request, 'forschung');
  const step = async () => {
    await openWindow(page, 'research');
    const line = page
      .locator('[data-window="research"] li')
      .filter({ hasText: 'Nächster Schritt' })
      .first();
    await expect(line).toContainText('Dauer');
    return line.innerText();
  };
  const loyal = await step();
  await lower(page, 'Astronomin', 50, 0, ['recht']);
  const grumbling = await step();
  expect(grumbling.split('\n')[0]).toBe(loyal.split('\n')[0]);
  expect(
    minutes(grumbling.split('Dauer')[1]!) > minutes(loyal.split('Dauer')[1]!) ||
      /\+10 % Astronomin/.test(grumbling),
    `${loyal} → ${grumbling}`,
  ).toBe(true);
});

/** What a tax gift on Kestrel brings its mood. */
async function gift(page: Page): Promise<{ told: number; got: number }> {
  const kestrel = await worldSection(page, 'KESTREL');
  const told = Number(
    /Steuergeschenk: \+(\d+) Stimmung/.exec(await kestrel.innerText())?.[1],
  );
  const before = (await moods(page))['KESTREL']!;
  await (
    await worldSection(page, 'KESTREL')
  )
    .getByRole('button', { name: 'Steuergeschenk', exact: true })
    .click();
  await expect
    .poll(async () => (await moods(page))['KESTREL'])
    .not.toBe(before);
  return { told, got: (await moods(page))['KESTREL']! - before };
}

test('Fällt die Treue des Sprechers des Herolds unter 50, wirken Feste und Steuergeschenke schwächer', async ({
  page,
  request,
}) => {
  await begin(page, request, 'flut-leer');
  const loyal = await gift(page);
  expect(loyal.got).toBe(loyal.told);
  await begin(page, request, 'herold-murrt');
  expect((await loyalties(page))['Sprecher des Herolds']).toBeLessThan(50);
  const grumbling = await gift(page);
  expect(grumbling.got).toBeGreaterThan(0);
  expect(grumbling.got).toBeLessThan(loyal.got);
});

test('Fällt ein Berater (nicht der Kämmerer) unter 15, läuft er zu Kaltmark über und nimmt Wissen mit; sein Bereich leistet 25 % weniger, bis du neu besetzt', async ({
  page,
  request,
}) => {
  await begin(page, request, 'rat-ueberlauf');
  // the third law in eight weeks costs the marshal (loyalty 15) his seat
  await anyLaw(page, ['wehr', 'recht']);
  const council = await tab(page, 'rat');
  await expect(council).toContainText('Marschall: Sitz leer');
  await expect(council).toContainText('Flotten und Verteidigung: −250 ‰');
  await expect(
    page.getByText(/\(Marschall\) läuft zu Kaltmark über/).first(),
  ).toBeVisible();
  await council.locator('[data-n="besetzen"][data-a="mar"]').click();
  await expect(await tab(page, 'rat')).not.toContainText(
    'Marschall: Sitz leer',
  );
});

test('Unter Tyrannei lässt ein Kämmerer unter 30 die Steuern durch; unter 15 flieht er, die Späherin läuft über', async ({
  page,
  request,
}) => {
  await begin(page, request, 'tyrannei-ueberlauf');
  await (
    await tab(page, 'politik:gesetze')
  )
    .locator('[data-a="gz:steuer"]')
    .click();
  const taxes = page.locator('[data-window="gz:steuer"]');
  await expect(taxes).not.toContainText('Gesperrt');
  await taxes.locator('[data-n="gesetz"][data-a="steuer:2"]').click();
  await expect(await tab(page, 'politik:gesetze')).toContainText(
    'Steuern: hoch',
  );
  const council = await tab(page, 'rat');
  await expect(council).toContainText('Kämmerer: Sitz leer');
  await expect(council).toContainText('Späherin: Sitz leer');
  await expect(
    page.getByText(/\(Kämmerer\) (flieht|verlässt)/).first(),
  ).toBeVisible();
  await expect(
    page.getByText(/\(Späherin\) läuft zu Kaltmark über/).first(),
  ).toBeVisible();
});
