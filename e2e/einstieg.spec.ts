// Einstieg und Tutorial, part 1 (okf/features/v3-first-hours.md,
// v3-progressive-disclosure.md; catalogue A1, A3, Q-02, L-01): the interface
// starts small, the Kommando names one next step, „Alles zeigen“ greys out
// what is locked with its reason, research and the admin's jump open more.
//
// Contract with the frontend, written red before the system:
// * the Kommando (window `cmd`) carries exactly one `[data-next-step]`
//   button; at the first start it is on the page without a click;
// * a locked entry under „Alles zeigen“ is `[data-open=<key>]` with
//   `aria-disabled="true"` and its reason as `title`; a click opens no
//   window but a `role="status"` message with the reason;
// * the option is a checkbox „Alles zeigen“ in the window `konto`;
// * the admin page `/admin/stufen` has a select „Stufe-Boden“ and a button
//   „Springen“.
import { expect, test, type Browser, type Page } from '@playwright/test';
import { enter, seed, type Seeded } from './support';

/** Catalogue A1: at most this many operating elements at the first start. */
const FIRST_START_ELEMENTS = 5;

/** The visible operating elements of the page: buttons, links, fields and
 * actions (`data-n`), an element inside another counted once. */
async function operatingElements(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const selector =
      'button, a[href], input, select, textarea, [data-n], [role="button"]';
    return [...document.querySelectorAll<HTMLElement>(selector)]
      .filter((element) => element.checkVisibility())
      .filter((element) => !element.parentElement?.closest(selector))
      .map(
        (element) =>
          element.getAttribute('data-open') ??
          element.getAttribute('data-n') ??
          (element.textContent ?? '').trim(),
      );
  });
}

/** The keys of the menu entries shown, with whether they are greyed out. */
async function menuEntries(
  page: Page,
): Promise<{ key: string; locked: boolean; reason: string }[]> {
  const panel = page.locator('[data-menu-panel]');
  if (!(await panel.isVisible())) {
    await page.getByRole('button', { name: 'Menü' }).click();
  }
  await expect(panel).toBeVisible();
  return panel.locator('[data-open]').evaluateAll((elements) =>
    elements
      .filter((element) => (element as HTMLElement).checkVisibility())
      .map((element) => ({
        key: element.getAttribute('data-open') ?? '',
        locked: element.getAttribute('aria-disabled') === 'true',
        reason: element.getAttribute('title') ?? '',
      })),
  );
}

/** Opens a window through the menu, opening the menu panel only if it is not
 * open already (support.openWindow toggles it). */
async function openWindow(page: Page, key: string): Promise<void> {
  const panel = page.locator('[data-menu-panel]');
  if (!(await panel.isVisible())) {
    await page.getByRole('button', { name: 'Menü' }).click();
  }
  await expect(panel).toBeVisible();
  await page.locator(`[data-open="${key}"]`).click();
  await expect(page.locator(`[data-window="${key}"]`)).toBeVisible();
}

/** Turns the option „Alles zeigen“ of the window konto on or off. */
async function showAll(page: Page, on: boolean): Promise<void> {
  await openWindow(page, 'konto');
  const option = page
    .locator('[data-window="konto"]')
    .getByLabel('Alles zeigen');
  const stored = page.waitForResponse(
    (response) =>
      response.url().includes('/konto/alles-zeigen') &&
      response.request().method() === 'POST',
  );
  await option.setChecked(on);
  await stored;
  await page.reload();
}

/** The admin of the seed in a page of its own. */
async function adminPage(browser: Browser, seeded: Seeded): Promise<Page> {
  const context = await browser.newContext();
  const page = await context.newPage();
  await enter(page, seeded, 'admin');
  return page;
}

test('Beim ersten Start höchstens fünf Bedienelemente und genau ein nächster Schritt', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-einstieg-start');
  await enter(page, seeded, 'spieler');
  await expect(page.locator('[data-next-step]')).toHaveCount(1);
  await expect(page.locator('[data-next-step]')).toBeVisible();
  await page.getByRole('button', { name: 'Menü' }).click();
  await expect(page.locator('[data-menu-panel]')).toBeVisible();
  const elements = await operatingElements(page);
  expect(
    elements.length,
    `Bedienelemente beim ersten Start: ${elements.join(', ')}`,
  ).toBeLessThanOrEqual(FIRST_START_ELEMENTS);
  const entries = await menuEntries(page);
  expect(entries.map((entry) => entry.key)).toContain('cmd');
  expect(entries.filter((entry) => entry.locked)).toEqual([]);
  await expect(page.locator('[data-open="boerse"]')).toHaveCount(0);
});

test('Der nächste Schritt führt mit einem Knopf zu seinem Fenster', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-einstieg-start');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'cmd');
  const command = page.locator('[data-window="cmd"]');
  await expect(command.locator('[data-next-step]')).toHaveCount(1);
  await command.locator('[data-next-step]').click();
  await expect(page.locator('[data-window]').last()).not.toHaveAttribute(
    'data-window',
    'cmd',
  );
});

test('Alles zeigen: ein gesperrter Menüpunkt ist grau und nennt den Grund', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-einstieg-start');
  await enter(page, seeded, 'spieler');
  await showAll(page, true);
  const entries = await menuEntries(page);
  const locked = entries.filter((entry) => entry.locked);
  expect(locked.length, 'gesperrte Menüpunkte sichtbar').toBeGreaterThan(0);
  for (const entry of locked) {
    expect(entry.reason, `Grund von ${entry.key}`).toMatch(/^Öffnet mit /);
  }
  const exchange = page.locator('[data-open="boerse"]');
  await expect(exchange).toHaveAttribute('aria-disabled', 'true');
  await expect(exchange).toHaveAttribute('title', /^Öffnet mit /);
  const reason = (await exchange.getAttribute('title')) ?? '';
  // force: a locked entry is aria-disabled, which Playwright's actionability
  // check refuses; the contract says the click itself shows the reason.
  await exchange.click({ force: true });
  await expect(page.locator('[data-window="boerse"]')).toHaveCount(0);
  await expect(
    page.getByRole('status').filter({ hasText: reason }),
  ).toBeVisible();
});

test('Der Admin springt zwischen den Stufen, das Menü wächst mit', async ({
  page,
  request,
  browser,
}) => {
  const seeded = await seed(request, 'szenario-einstieg-start');
  await enter(page, seeded, 'spieler');
  const before = (await menuEntries(page)).map((entry) => entry.key);
  const admin = await adminPage(browser, seeded);
  await admin.goto('/admin/stufen');
  await admin.getByLabel('Stufe-Boden').selectOption('4');
  const jumped = admin.waitForResponse(
    (response) =>
      response.url().includes('/admin/stufen') &&
      response.request().method() === 'POST',
  );
  await admin.getByRole('button', { name: 'Springen' }).click();
  await jumped;
  await page.reload();
  const after = (await menuEntries(page)).map((entry) => entry.key);
  expect(after.length).toBeGreaterThan(before.length);
  expect(after).toEqual(expect.arrayContaining([...before, 'boerse', 'gilde']));
  await admin.goto('/admin/protokoll');
  await expect(admin.getByRole('row', { name: /0 → 4/ })).toBeVisible();
});

test('Astronomie 1 öffnet die Menüpunkte der Koordinaten', async ({
  page,
  request,
  browser,
}) => {
  const seeded = await seed(request, 'szenario-einstieg-astronomie');
  await enter(page, seeded, 'spieler');
  await showAll(page, true);
  const waiting = (await menuEntries(page))
    .filter((entry) => entry.locked && /Astronomie 1/.test(entry.reason))
    .map((entry) => entry.key);
  expect(
    waiting.length,
    'Menüpunkte, die mit Astronomie 1 öffnen',
  ).toBeGreaterThan(0);
  await showAll(page, false);
  for (const key of waiting) {
    await expect(page.locator(`[data-open="${key}"]`)).toHaveCount(0);
  }
  await expect(page.locator('[data-next-step]')).toHaveCount(1);
  await page.locator('[data-next-step]').click();
  const astro = page.locator('[data-window="astro"]');
  await expect(astro).toBeVisible();
  await astro.locator('[data-n="astro-erforschen"][data-a="1"]').click();
  const admin = await adminPage(browser, seeded);
  await admin.goto('/admin/uhr');
  await admin.getByLabel('Vorspulen um').fill('1h');
  const before = await admin.getByTestId('spielzeit').textContent();
  await admin.getByRole('button', { name: 'Vorspulen' }).click();
  // the request must be through before the player's page reloads
  await expect(admin.getByTestId('spielzeit')).not.toHaveText(before ?? '');
  await page.reload();
  const opened = await menuEntries(page);
  for (const key of waiting) {
    const entry = opened.find((candidate) => candidate.key === key);
    expect(entry, `${key} nach Astronomie 1`).toBeDefined();
    expect(entry?.locked, `${key} nicht mehr grau`).toBe(false);
  }
});
