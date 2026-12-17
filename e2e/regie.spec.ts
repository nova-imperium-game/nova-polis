// The director and the ledger of causes (V3 study, part 1;
// okf/features/v3-systemic-interplay.md sections 1-6, okf/features/v3-gaps.md
// G3, G4, L13, A2, catalogue L-05). Written red before the system
// (okf/architecture/testing.md).
//
// Contract for the implementer (the names are proposals that a system thread
// may rename together with this test):
//
// * Window `data-window="chronik"`, opened from the menu with
//   `data-open="chronik"`: the facts of the viewer's realm, newest first.
//   Nothing of another realm's subjects appears, neither in the page nor in
//   `GET /fenster/chronik`.
// * Every fact, as a row of the Chronik and as a step of a chain, is one
//   element with
//     data-fact="<id>"        the id of the fact
//     data-kind="<kind>"      law, build, gift, raid … (the open list of kinds)
//     data-actor="spieler:<seat>" | "regie"   the director is no player
//     data-weight="<signed whole number>"     before the traits of the reader
//     data-place="<key>"      the place (a world key, a system, the realm)
//     data-time="<GameMs>"    game time in ms since the round started
//     data-cause="fact:<id>" | "law:<code>" | "act:<seat>" | "rule:<name>"
//     data-major="true"       on a major event of the director only
//   and a button „Warum?“.
// * „Warum?“ opens `data-window="warum:<id>"`: the steps of the chain as
//   elements with `data-fact` (the fact itself first, then each cause fact),
//   where each step's `data-cause` is `fact:<id of the next step>`, and at
//   the end one element `data-origin="<the last step's data-cause>"` that
//   names the act, the law (with the player) or the rule of the director.
//   A director event names the inputs of its threat there: „Schwäche des
//   Reiches“ and „Stärke der Gruppe“ (never the day or the clock).
// * Admin „Runden“: a select „Tempo der Regie“ with the options ruhig, stetig
//   (the default), hart, whose values are the codes calm, steady, harsh, and a
//   button „Tempo speichern“; the change stands in the Protokoll as
//   `director.pace` with „stetig → hart“.
// * Numbers in crates/polis-config/params.toml (admin „Zahlen“):
//   ledger.facts_per_subject (200), director.major_per_day (1), and per pace
//   (calm, steady, harsh) director.<pace>.rest_ms and
//   director.<pace>.chance_per_day (‰); calm rests longest and strikes least
//   often, harsh the other way round.
//
// New situations of POST /api/test/seed (server/src/game/seeds, module
// `regie`):
// * `szenario-regie-chronik`: Lea (seat 1, home world Aurelia) built a mine
//   and set the law „Steuern“ to „hoch“; a rule of the ledger wrote at least
//   one consequence on Aurelia whose cause is that law fact, and these
//   consequences are the only facts of her Chronik whose cause is a fact. The
//   director struck Lea's realm with one bad major event (cause a named
//   rule). A second realm, Tom (seat 2, home world Dornhall, no login), holds
//   a secret fact of its own about Dornhall.
// * `szenario-regie-ruhe`: Lea's realm, pace „stetig“, a fixed director
//   seed, and one bad major event of the director at the moment of the seed;
//   the numbers of e2e/support.ts (chance 1000 ‰, rest two days) make the
//   director strike every day it may.
import { expect, test, type Locator, type Page } from '@playwright/test';
import { enter, openWindow, seed, type Seeded } from './support';

const DAY_MS = 86_400_000;
const CHRONIK = '[data-window="chronik"]';

/** The rows of the Chronik. */
function facts(page: Page): Locator {
  return page.locator(`${CHRONIK} [data-fact]`);
}

/** Opens „Warum?“ on a row and returns its window. */
async function why(page: Page, row: Locator): Promise<Locator> {
  const id = (await row.getAttribute('data-fact'))!;
  await row.getByRole('button', { name: 'Warum?' }).click();
  const window = page.locator(`[data-window="warum:${id}"]`);
  await expect(window).toBeVisible();
  return window;
}

/** Checks that the steps of a „Warum?“ window form one chain and returns the
 * cause of its last step (the origin). */
async function chain(window: Locator, first: string): Promise<string> {
  const steps = window.locator('[data-fact]');
  // The window opens before its view has arrived.
  await expect(steps.first()).toBeVisible();
  const count = await steps.count();
  expect(count, 'Schritte der Kette').toBeGreaterThan(0);
  expect(await steps.first().getAttribute('data-fact')).toBe(first);
  for (let step = 0; step + 1 < count; step++) {
    const next = await steps.nth(step + 1).getAttribute('data-fact');
    expect(await steps.nth(step).getAttribute('data-cause')).toBe(
      `fact:${next}`,
    );
  }
  const origin = (await steps.nth(count - 1).getAttribute('data-cause'))!;
  expect(origin).not.toMatch(/^fact:/);
  await expect(window.locator(`[data-origin="${origin}"]`)).toBeVisible();
  return origin;
}

/** Fast-forwards the game clock as the admin, then returns to Lea. */
async function vorspulen(
  page: Page,
  seeded: Seeded,
  by: string,
): Promise<void> {
  await enter(page, seeded, 'admin');
  await page.goto('/admin/uhr');
  const before = await page.getByTestId('spielzeit').textContent();
  await page.getByLabel('Vorspulen um').fill(by);
  await page.getByRole('button', { name: 'Vorspulen' }).click();
  await expect(page.getByTestId('spielzeit')).not.toHaveText(before ?? '');
  await enter(page, seeded, 'spieler');
}

/** The major events of the director in Lea's Chronik: day, kind and rule. */
async function majorEvents(page: Page): Promise<string[]> {
  await openWindow(page, 'chronik');
  const rows = page.locator(
    `${CHRONIK} [data-fact][data-actor="regie"][data-major="true"]`,
  );
  const events: string[] = [];
  // The window opens before its view has arrived.
  await expect(page.locator(`${CHRONIK} [data-fact]`).first()).toBeVisible();
  for (const row of await rows.all()) {
    const time = Number(await row.getAttribute('data-time'));
    const kind = await row.getAttribute('data-kind');
    const cause = await row.getAttribute('data-cause');
    events.push(`${Math.floor(time / DAY_MS)}:${kind}:${cause}`);
  }
  return events.sort();
}

test('Die Chronik listet die Fakten des eigenen Reiches aus allen Systemen in einem Rahmen', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-regie-chronik');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'chronik');
  const rows = facts(page);
  await expect(rows.first()).toBeVisible();
  await expect(
    page.locator(`${CHRONIK} [data-fact][data-kind="build"]`),
  ).not.toHaveCount(0);
  await expect(
    page.locator(`${CHRONIK} [data-fact][data-kind="law"]`),
  ).not.toHaveCount(0);
  await expect(
    page.locator(`${CHRONIK} [data-fact][data-actor="regie"]`),
  ).not.toHaveCount(0);
  for (const row of await rows.all()) {
    for (const field of [
      'data-kind',
      'data-actor',
      'data-weight',
      'data-place',
      'data-time',
      'data-cause',
    ])
      expect(await row.getAttribute(field), field).toBeTruthy();
    expect(await row.getAttribute('data-weight')).toMatch(/^-?\d+$/);
    expect(await row.getAttribute('data-actor')).toMatch(
      /^(spieler:\d+|regie)$/,
    );
    await expect(row.getByRole('button', { name: 'Warum?' })).toBeVisible();
  }
});

test('Die Chronik zeigt nichts aus dem Reich eines anderen, auch nicht in ihren Daten', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-regie-chronik');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'chronik');
  await expect(facts(page).first()).toBeVisible();
  await expect(page.locator(CHRONIK)).not.toContainText('Dornhall');
  const data = await page.request.get('/fenster/chronik');
  expect(data.ok(), 'GET /fenster/chronik').toBe(true);
  expect(await data.text()).not.toContain('Dornhall');
});

test('Warum? führt eine Folge Schritt für Schritt bis zum Gesetz des Spielers zurück', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-regie-chronik');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'chronik');
  const consequence = page
    .locator(`${CHRONIK} [data-fact][data-cause^="fact:"]`)
    .first();
  await expect(consequence).toBeVisible();
  const id = (await consequence.getAttribute('data-fact'))!;
  const window = await why(page, consequence);
  await expect(window.locator('[data-fact]')).not.toHaveCount(1);
  const origin = await chain(window, id);
  expect(origin).toBe('law:steuer');
  const act = window.locator(`[data-origin="${origin}"]`);
  await expect(act).toContainText('Steuern');
  await expect(act).toContainText('Lea');
});

test('Ein Ereignis der Regie hat die Regie als Täter und eine benannte Regel als Ursache', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-regie-chronik');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'chronik');
  const event = page
    .locator(`${CHRONIK} [data-fact][data-actor="regie"][data-major="true"]`)
    .first();
  await expect(event).toBeVisible();
  expect(Number(await event.getAttribute('data-weight'))).toBeLessThan(0);
  const id = (await event.getAttribute('data-fact'))!;
  const window = await why(page, event);
  const origin = await chain(window, id);
  expect(origin).toMatch(/^rule:[a-z0-9-]+$/);
  const rule = window.locator(`[data-origin="${origin}"]`);
  await expect(rule).toContainText('Regie');
  await expect(rule).not.toContainText('Lea');
});

test('Die Bedrohung der Regie folgt der Schwäche des Reiches und der Stärke der Gruppe, nicht der Uhr', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-regie-chronik');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'chronik');
  const event = page
    .locator(`${CHRONIK} [data-fact][data-actor="regie"][data-major="true"]`)
    .first();
  const window = await why(page, event);
  const origin = window.locator('[data-origin^="rule:"]');
  await expect(origin).toContainText('Schwäche des Reiches');
  await expect(origin).toContainText('Stärke der Gruppe');
  await expect(origin).not.toContainText(/Spieltag|Tag \d+ der Runde|Uhr/);
});

test('Nach einem schweren Ereignis hat das Reich Ruhe, danach höchstens ein großes Ereignis je Spieltag', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-regie-ruhe');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'chronik');
  const majors = page.locator(
    `${CHRONIK} [data-fact][data-actor="regie"][data-major="true"]`,
  );
  await expect(majors).toHaveCount(1);
  const bad = Number(await majors.first().getAttribute('data-time'));
  await vorspulen(page, seeded, '24h');
  await openWindow(page, 'chronik');
  await expect(majors, 'in der Ruhe kommt nichts Großes').toHaveCount(1);
  await vorspulen(page, seeded, '72h');
  await openWindow(page, 'chronik');
  await expect(
    majors.nth(1),
    'nach der Ruhe schlägt die Regie zu',
  ).toBeVisible();
  const days = new Set<number>();
  for (const row of await majors.all()) {
    const time = Number(await row.getAttribute('data-time'));
    if (time !== bad)
      expect(time, 'nicht vor dem Ende der Ruhe').toBeGreaterThanOrEqual(
        bad + 2 * DAY_MS,
      );
    const day = Math.floor(time / DAY_MS);
    expect(days.has(day), `zwei große Ereignisse an Tag ${day}`).toBe(false);
    days.add(day);
  }
});

test('Vorspulen in einem Sprung oder in zweien bringt dieselben Ereignisse der Regie', async ({
  browser,
  request,
}) => {
  const once = await seed(request, 'szenario-regie-ruhe');
  const twice = await seed(request, 'szenario-regie-ruhe');
  const first = await browser.newPage();
  await vorspulen(first, once, '96h');
  const second = await browser.newPage();
  await vorspulen(second, twice, '48h');
  await vorspulen(second, twice, '48h');
  const jumped = await majorEvents(first);
  expect(jumped.length, 'die Regie hat zugeschlagen').toBeGreaterThan(1);
  expect(await majorEvents(second)).toEqual(jumped);
});

test('Der Admin stellt das Tempo der Regie für die Runde ein: ruhig, stetig, hart', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/runden');
  const pace = page.getByLabel('Tempo der Regie');
  await expect(pace.locator('option')).toHaveText(['ruhig', 'stetig', 'hart']);
  await expect(pace).toHaveValue('steady');
  await pace.selectOption({ label: 'hart' });
  // The select already shows „hart“; wait until the server has saved it.
  await Promise.all([
    page.waitForResponse(/\/admin\/runden\/tempo/),
    page.getByRole('button', { name: 'Tempo speichern' }).click(),
  ]);
  await expect(page.getByLabel('Tempo der Regie')).toHaveValue('harsh');
  await page.goto('/admin/protokoll');
  await expect(
    page.getByRole('row', { name: /director\.pace/ }).first(),
  ).toContainText('stetig → hart');
});

test('Die Zahlen der Regie und des Gedächtnisses der Fakten stehen im Reiter Zahlen', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/zahlen');
  const value = (code: string): Locator =>
    page
      .getByRole('row', { name: new RegExp(code.replace(/\./g, '\\.')) })
      .getByTestId('wert');
  await expect(value('ledger.facts_per_subject')).toHaveText('200');
  await expect(value('director.major_per_day')).toHaveText('1');
  for (const pace of ['calm', 'steady', 'harsh']) {
    await expect(value(`director.${pace}.rest_ms`)).toBeVisible();
    await expect(value(`director.${pace}.chance_per_day`)).toBeVisible();
  }
  const rest = async (pace: string): Promise<number> =>
    Number(await value(`director.${pace}.rest_ms`).textContent());
  expect(await rest('calm')).toBeGreaterThan(await rest('steady'));
  expect(await rest('steady')).toBeGreaterThan(await rest('harsh'));
  const chance = async (pace: string): Promise<number> =>
    Number(await value(`director.${pace}.chance_per_day`).textContent());
  expect(await chance('calm')).toBeLessThan(await chance('steady'));
  expect(await chance('steady')).toBeLessThan(await chance('harsh'));
});
