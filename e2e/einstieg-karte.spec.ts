// Einstieg und Tutorial, part 2 (okf/features/v3-first-hours.md,
// E/v3-first-hours/7 and /8): the star map starts in the own system, the
// other worlds there are grey, some with a question mark; the first world
// takes every workshop.
//
// Contract with the frontend, written red before the system:
// * the prop `chart` of the game page (the Inertia page in
//   `script[data-page]`) holds at the landing only the own system, its
//   galaxy and what lies in the system; from Koordinaten on the systems of
//   the fog again;
// * below the first flight the other worlds of the own system are
//   `known: false`, named „Unbekannte Welt“ or „?“ (the outermost); a target
//   of the map carries `data-bekannt="true|false"` and its name as text;
// * the first world (window `world:<handle>:bauen`, reached by the next step
//   of the landing) offers an enabled workshop `[data-n="werkstatt"]` of
//   every made good, whatever its kind.
import { expect, test, type Page } from '@playwright/test';
import { fliege, karte, ziel } from './karte';
import { enter, seed } from './support';

/** The names a world of the own system has while it is unknown. */
const GREY_NAMES = ['Unbekannte Welt', '?'];

/** The codes of every made good (polis_core::universe::Good, not raw). */
const WORKSHOP_GOODS = [
  'nahrung',
  'stahl',
  'linsen',
  'zellen',
  'werkzeug',
  'kogitatoren',
  'arznei',
  'wein',
  'reliquien',
];

interface ChartObject {
  kind: string;
  path: string;
  parent: string | null;
  name: string;
  owned: boolean;
  known: boolean;
}

interface ChartProp {
  objects: ChartObject[];
  home: string | null;
}

/** The prop `chart` as the server sent it with the page. */
async function chartProp(page: Page): Promise<ChartProp> {
  const text = await page.locator('script[data-page]').textContent();
  const data = JSON.parse(text ?? '{}') as { props: { chart: ChartProp } };
  return data.props.chart;
}

/** The admin of the seed sets the stage floor of the round. */
async function jump(admin: Page, stage: number): Promise<void> {
  await admin.goto('/admin/stufen');
  await admin.getByLabel('Stufe-Boden').selectOption(String(stage));
  const jumped = admin.waitForResponse(
    (response) =>
      response.url().includes('/admin/stufen') &&
      response.request().method() === 'POST',
  );
  await admin.getByRole('button', { name: 'Springen' }).click();
  await jumped;
}

test('Die Sternkarte beginnt im eigenen System, die anderen Welten sind grau', async ({
  page,
  request,
  browser,
}) => {
  const seeded = await seed(request, 'szenario-einstieg-start');
  await enter(page, seeded, 'spieler');
  const landing = await chartProp(page);
  const home = landing.home ?? '';
  expect(home, 'die eigene Welt').not.toBe('');
  const system = home.split(':').slice(0, 2).join(':');
  const galaxy = home.split(':')[0];
  const outside = landing.objects.filter(
    (object) =>
      object.path !== galaxy &&
      object.path !== system &&
      object.parent !== system,
  );
  expect(
    outside.map((object) => object.path),
    'nichts außerhalb des eigenen Systems in den Daten der Seite',
  ).toEqual([]);
  const own = landing.objects.find((object) => object.path === home);
  expect(own?.owned).toBe(true);
  const neighbours = landing.objects.filter(
    (object) => object.kind === 'planet' && object.path !== home,
  );
  expect(neighbours.length, 'andere Welten im eigenen System').toBeGreaterThan(
    0,
  );
  for (const other of neighbours) {
    expect(other.known, `${other.path} ist grau`).toBe(false);
    expect(GREY_NAMES, `${other.path} ohne echten Namen`).toContain(other.name);
  }

  const context = await browser.newContext();
  const admin = await context.newPage();
  await enter(admin, seeded, 'admin');
  await jump(admin, 1);
  await page.reload();
  const coordinates = await chartProp(page);
  expect(
    coordinates.objects.filter((object) => object.kind === 'sys').length,
    'mit den Koordinaten kommen die Systeme im Nebel',
  ).toBeGreaterThan(1);
  await expect(karte(page)).toBeVisible();
  await fliege(page, `sys:${system}`, 'system');
  await expect(ziel(page, `planet:${home}`)).toHaveAttribute(
    'data-bekannt',
    'true',
  );
  const greyWorlds = coordinates.objects.filter(
    (object) =>
      object.kind === 'planet' &&
      object.parent === system &&
      object.path !== home,
  );
  expect(greyWorlds.length, 'graue Welten').toBeGreaterThan(0);
  for (const other of greyWorlds) {
    expect(other.known, `${other.path} bleibt grau`).toBe(false);
    const target = ziel(page, `planet:${other.path}`);
    await expect(target).toHaveAttribute('data-bekannt', 'false');
    await expect(target).toHaveText(other.name);
  }

  await jump(admin, 2);
  await page.reload();
  const flight = await chartProp(page);
  const known = flight.objects.filter(
    (object) =>
      object.kind === 'planet' &&
      object.parent === system &&
      object.path !== home,
  );
  expect(known.length, 'Welten nach dem ersten Flug').toBeGreaterThan(0);
  for (const other of known) {
    expect(other.known, `${other.path} nach dem ersten Flug`).toBe(true);
    expect(GREY_NAMES).not.toContain(other.name);
  }
});

test('Die erste Welt nimmt jede Werkstatt auf', async ({ page, request }) => {
  const seeded = await seed(request, 'szenario-einstieg-start');
  await enter(page, seeded, 'spieler');
  await page.locator('[data-next-step]').click();
  const build = page.locator('[data-window^="world:"][data-window$=":bauen"]');
  await expect(build).toBeVisible();
  for (const good of WORKSHOP_GOODS) {
    const workshop = build.locator(`[data-n="werkstatt"][data-a="${good}"]`);
    await expect(workshop, `Werkstatt für ${good}`).toBeVisible();
    await expect(workshop, `Werkstatt für ${good} frei`).toBeEnabled();
  }
});
