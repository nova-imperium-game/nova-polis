// Kat/L-16 of the study (issue #19): loads with hundreds of worlds (tick,
// network, display). The seed `szenario-hunderte-welten` (politics, written
// red first: tests/red-list.txt) gives Lea a realm of WORLDS worlds: the
// seat, three worlds outside every sector, and the rest in SECTORS sectors of
// at most politics.sector_max_worlds worlds, every sector under a governor
// with a free hand. Every world but the seat lies under the line of demands
// (routine for the governors). The exceptions, which no governor may decide,
// are EXCEPTIONS: each of the three worlds outside the sectors has a demand,
// and one world inside a sector has an uprising.
//
// What the tests expect (decided by Claude, [V], 2026-12-17):
// * the band and „Braucht dich“ name the exceptions, not the worlds;
// * „reich“, „reich:sektoren“ and „reich:meldungen“ are bundled per sector:
//   their lines and the worlds they name do not grow with the worlds of a
//   sector;
// * „tabellen“ holds one row per world, so it is paginated: the server sends
//   one page (`a=seite:<n>`, from 1) with `table.page`, `table.pages`,
//   `table.page_rows` (an admin number), `table.total` and `table.sums` (the
//   sums of the summed columns over every world, not over the page).
import {
  expect,
  test,
  type APIRequestContext,
  type Browser,
  type Page,
} from '@playwright/test';
import { enter, seed, type Seeded } from './support';

const SITUATION = 'szenario-hunderte-welten';
const WORLDS = 300;
const SECTORS = 6;
const EXCEPTIONS = 4;
/** The lines a sector may take in a bundled view (governor, hand, focus,
 * load and one spare); not one per world. */
const LINES_PER_SECTOR = 5;
/** The worlds a bundled view may name per sector („Nox, Vesper und 47
 * weitere“). */
const NAMED_PER_SECTOR = 3;
/** The largest page of the empire overview the network carries. */
const PAGE_ROWS_MAX = 100;

interface WindowView {
  sections?: { lines?: { text?: string; note?: string }[] }[];
  table?: {
    rows: { name: string; cells: Record<string, unknown> }[];
    page?: number;
    pages?: number;
    page_rows?: number;
    total?: number;
    sums?: Record<string, number>;
  };
}

interface Notice {
  key: string;
  title: string;
  category?: string | null;
}

async function begin(page: Page, request: APIRequestContext): Promise<Seeded> {
  const seeded = await seed(request, SITUATION);
  await enter(page, seeded, 'spieler');
  return seeded;
}

/** A window as JSON, as the browser fetches it, and its size in bytes. */
async function windowOf(
  page: Page,
  key: string,
  argument?: string,
): Promise<{ view: WindowView; bytes: number }> {
  const query = argument ? `?a=${encodeURIComponent(argument)}` : '';
  const response = await page.request.get(`/fenster/${key}${query}`);
  expect(response.ok(), `GET /fenster/${key}${query}`).toBe(true);
  const body = await response.text();
  return { view: JSON.parse(body) as WindowView, bytes: body.length };
}

/** The notices of the band, from the page data of the game page. */
async function notices(page: Page): Promise<Notice[]> {
  const html = await (await page.request.get('/')).text();
  const data =
    /<script data-page="[^"]*" type="application\/json">([\s\S]*?)<\/script>/.exec(
      html,
    );
  expect(data, 'die Seitendaten des Spiels').toBeTruthy();
  const parsed = JSON.parse(data![1]!) as { props: { notices: Notice[] } };
  return parsed.props.notices;
}

/** The notices that stand for one world each (a demand, an uprising). */
function perWorld(list: Notice[]): Notice[] {
  return list.filter(
    (notice) =>
      notice.key.startsWith('politik:forderung:') ||
      notice.key.startsWith('politik:aufstand:'),
  );
}

function lineCount(view: WindowView): number {
  return (view.sections ?? []).reduce(
    (sum, section) => sum + (section.lines ?? []).length,
    0,
  );
}

/** How many of `names` a text names as a whole name („Welt 1-2-3“ is not
 * „Welt 1-2-30“). */
function named(text: string, names: string[]): number {
  const escape = (name: string) => name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return names.filter((name) =>
    new RegExp(`${escape(name)}(?![\\w-])`).test(text),
  ).length;
}

/** Every page of the empire overview. */
async function allPages(page: Page): Promise<WindowView['table'][]> {
  const first = (await windowOf(page, 'tabellen')).view.table;
  expect(first, 'die Reichsübersicht').toBeTruthy();
  const pages = [first];
  for (let number = 2; number <= (first!.pages ?? 1); number++) {
    pages.push(
      (await windowOf(page, 'tabellen', `seite:${number}`)).view.table,
    );
  }
  return pages;
}

/**
 * Fast-forwards the clock as the admin in a context of its own: switching the
 * player's page to the admin login raced with requests of the player's page
 * still in flight, which set the player's session again (403 on /admin/uhr).
 */
async function advance(
  browser: Browser,
  page: Page,
  seeded: Seeded,
  by: string,
): Promise<void> {
  const context = await browser.newContext();
  const admin = await context.newPage();
  await enter(admin, seeded, 'admin');
  await admin.goto('/admin/uhr');
  const before = await admin.getByTestId('spielzeit').textContent();
  await admin.getByLabel('Vorspulen um').fill(by);
  await admin.getByRole('button', { name: 'Vorspulen' }).click();
  await expect(admin.getByTestId('spielzeit')).not.toHaveText(before ?? '');
  await context.close();
  await page.reload();
}

test('Hunderte Welten: das Band zeigt nur die Ausnahmen, nicht jede Welt', async ({
  browser,
  page,
  request,
}) => {
  const seeded = await begin(page, request);
  const reich = (await windowOf(page, 'reich')).view;
  expect(JSON.stringify(reich)).toContain(
    `${WORLDS} Welten, ${SECTORS} Sektoren`,
  );
  expect(perWorld(await notices(page))).toHaveLength(EXCEPTIONS);
  // Three game days: every routine demand passes its deadline; the governors
  // settle them, no world of a sector with a free hand rises one by one.
  await advance(browser, page, seeded, '72h');
  const after = perWorld(await notices(page));
  // the seat may hear of an uprising and ask too
  expect(after.length).toBeLessThanOrEqual(EXCEPTIONS + 1);
  const politics = (await notices(page)).filter(
    (notice) => notice.category === 'Politik',
  );
  // plus at most the bundles: the reports of the sectors and the council
  expect(politics.length).toBeLessThanOrEqual(EXCEPTIONS + 1 + 2);
});

test('Hunderte Welten: Reich, Sektoren und Meldungen bleiben je Sektor gebündelt', async ({
  page,
  request,
}) => {
  await begin(page, request);
  const names = (await allPages(page)).flatMap((table) =>
    (table?.rows ?? []).map((row) => row.name),
  );
  expect(new Set(names).size).toBe(WORLDS);
  const sectors = await windowOf(page, 'reich:sektoren');
  // one section per sector and the worlds outside the sectors
  expect(sectors.view.sections ?? []).toHaveLength(SECTORS + 1);
  expect(lineCount(sectors.view)).toBeLessThanOrEqual(
    (SECTORS + 1) * LINES_PER_SECTOR,
  );
  expect(named(JSON.stringify(sectors.view), names)).toBeLessThanOrEqual(
    (SECTORS + 1) * NAMED_PER_SECTOR,
  );
  for (const key of ['reich', 'reich:meldungen']) {
    const { view } = await windowOf(page, key);
    expect(lineCount(view), key).toBeLessThanOrEqual(
      LINES_PER_SECTOR + EXCEPTIONS,
    );
    expect(named(JSON.stringify(view), names), key).toBeLessThanOrEqual(
      EXCEPTIONS,
    );
  }
});

test('Hunderte Welten: die Reichsübersicht schickt eine Seite, die Summen über alle Welten', async ({
  page,
  request,
}) => {
  await begin(page, request);
  const pages = await allPages(page);
  const first = pages[0]!;
  expect(first.total).toBe(WORLDS);
  expect(first.page).toBe(1);
  expect(first.page_rows ?? WORLDS).toBeLessThanOrEqual(PAGE_ROWS_MAX);
  expect(first.pages).toBe(Math.ceil(WORLDS / first.page_rows!));
  for (const table of pages) {
    expect(table!.rows.length).toBeLessThanOrEqual(first.page_rows!);
  }
  const people = pages
    .flatMap((table) => table!.rows)
    .reduce((sum, row) => sum + Number(row.cells['einwohner'] ?? 0), 0);
  expect(first.sums?.['einwohner']).toBe(people);
  await page.getByRole('button', { name: 'Menü' }).click();
  await page.locator('[data-open="tabellen"]').click();
  const window = page.locator('[data-window="tabellen"]');
  await expect(window).toBeVisible();
  await expect(window.locator('tbody tr')).toHaveCount(first.rows.length);
  await expect(window).toContainText(`Seite 1 von ${first.pages}`);
});
