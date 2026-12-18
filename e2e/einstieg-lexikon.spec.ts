// Einstieg und Tutorial, part 3 (okf/features/v3-lexicanum-concept.md §3,
// catalogue Q-08, S-16, L-14, L11, A4): the Lexikon has one article per window
// of the menu, made from the menu itself. Articles of windows the player has
// not reached are stubs: what it is for and what opens it. Without „Alles
// zeigen“ they are not listed.
//
// Contract with the frontend, written red before the window:
// * the window `lex` lists `[data-article=<window key>]` with
//   `data-state` open, locked or hidden (hidden ones are not listed);
// * a click opens the window `lex:<key>`, whose `[data-article-of=<key>]`
//   carries the same state; a stub names its reason in a `role="note"`.
import { readFileSync } from 'node:fs';
import { expect, test, type Browser, type Page } from '@playwright/test';
import { enter, seed, type Seeded } from './support';

const MENU = readFileSync(
  new URL('../server/resources/js/shell/menu.ts', import.meta.url),
  'utf8',
);
/** Every window key of the menu: each has an article. */
const KEYS = [...MENU.matchAll(/key: '([^']+)',\s*title: '/g)].map(
  (match) => match[1] ?? '',
);

/** The stage of the first window the Lexikon itself belongs to. */
const COORDINATES = 1;
/** The stage of the Börse. */
const COLONIES = 4;

async function openWindow(page: Page, key: string): Promise<void> {
  const panel = page.locator('[data-menu-panel]');
  if (!(await panel.isVisible())) {
    await page.getByRole('button', { name: 'Menü' }).click();
  }
  await expect(panel).toBeVisible();
  await page.locator(`[data-open="${key}"]`).click();
  await expect(page.locator(`[data-window="${key}"]`)).toBeVisible();
}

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

async function adminPage(browser: Browser, seeded: Seeded): Promise<Page> {
  const context = await browser.newContext();
  const page = await context.newPage();
  await enter(page, seeded, 'admin');
  return page;
}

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

test('Das Lexikon hat zu jedem Fenster einen Artikel, gesperrte sind Stummel', async ({
  page,
  request,
  browser,
}) => {
  expect(KEYS.length, 'Fenster im Menü').toBeGreaterThan(30);
  const seeded = await seed(request, 'szenario-einstieg-start');
  await enter(page, seeded, 'spieler');
  const admin = await adminPage(browser, seeded);
  await jump(admin, COORDINATES);
  await page.reload();

  await openWindow(page, 'lex');
  const lexikon = page.locator('[data-window="lex"]');
  const listed = await lexikon
    .locator('[data-article]')
    .evaluateAll((elements) =>
      elements.map((element) => element.getAttribute('data-article')),
    );
  expect(listed, 'ohne „Alles zeigen“ nur, was offen ist').toContain('cmd');
  expect(listed).toContain('lex');
  expect(listed).not.toContain('boerse');
  expect(new Set(listed).size, 'jeder Artikel einmal').toBe(listed.length);
  await expect(lexikon.locator('[data-state="locked"]')).toHaveCount(0);

  await showAll(page, true);
  await openWindow(page, 'lex');
  const everything = await page
    .locator('[data-window="lex"] [data-article]')
    .evaluateAll((elements) =>
      elements.map((element) => element.getAttribute('data-article')),
    );
  expect([...everything].sort(), 'ein Artikel je Fenster des Menüs').toEqual(
    [...KEYS].sort(),
  );
  const stub = page.locator('[data-window="lex"] [data-article="boerse"]');
  await expect(stub).toHaveAttribute('data-state', 'locked');
  await stub.click();
  const article = page.locator('[data-article-of="boerse"]');
  await expect(article).toHaveAttribute('data-state', 'locked');
  await expect(article.getByRole('note')).toContainText('Öffnet');
  await expect(article.getByRole('button')).toHaveCount(0);

  const open = page.locator('[data-window="lex"] [data-article="cmd"]');
  await open.click();
  const own = page.locator('[data-article-of="cmd"]');
  await expect(own).toHaveAttribute('data-state', 'open');
  await own.getByRole('button', { name: 'Fenster öffnen' }).click();
  await expect(page.locator('[data-window="cmd"]')).toBeVisible();

  await showAll(page, false);
  await jump(admin, COLONIES);
  await page.reload();
  await openWindow(page, 'lex');
  await expect(
    page.locator('[data-window="lex"] [data-article="boerse"]'),
  ).toHaveAttribute('data-state', 'open');
  await admin.context().close();
});
