// One process, two ports (#170, owner 2026-12-16): the players' subdomain
// shows only the game, the administration's subdomain admin and game master.
import { expect, test } from '@playwright/test';
import { SPLIT_PORTS } from './playwright.config';
import { seed } from './support';

const GAME = `http://127.0.0.1:${SPLIT_PORTS.game}`;
const ADMIN = `http://127.0.0.1:${SPLIT_PORTS.admin}`;

test('Die Verwaltung gibt es nur auf ihrem eigenen Port', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  const missing = await page.goto(`${GAME}/admin`);
  expect(missing?.status()).toBe(404);
  await page.goto(`${ADMIN}${seeded.logins.admin}`);
  const shown = await page.goto(`${ADMIN}/admin`);
  expect(shown?.headers()['x-robots-tag']).toBe('noindex, nofollow');
  await expect(page.getByRole('heading', { name: 'Übersicht' })).toBeVisible();
});

test('Ein Spieler kommt nicht auf den Port der Verwaltung', async ({
  browser,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  const page = await (await browser.newContext()).newPage();
  await page.goto(`${ADMIN}${seeded.logins.spieler}`);
  const refused = await page.goto(`${ADMIN}/`);
  expect(refused?.status()).toBe(403);
  await page.goto(`${GAME}${seeded.logins.spieler}`);
  await expect(page.getByText('Willkommen, Lea')).toBeVisible();
});

test('Ein Admin auf dem Spieler-Port wird zur Verwaltung geschickt', async ({
  browser,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  const page = await (await browser.newContext()).newPage();
  await page.goto(`${GAME}${seeded.logins.admin}`);
  await expect(page).toHaveURL(new RegExp(`^${ADMIN}`));
});
