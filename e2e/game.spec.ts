// The game page itself: what exists today (green) and the first contact of a
// new player (red until accounts exist).
import { expect, test } from '@playwright/test';
import { enter, seed } from './support';

test('Die Spielseite nennt ehrlich, wie viele Systeme gebaut sind', async ({
  page,
}) => {
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Nova Polis' })).toBeVisible();
  await expect(page.getByText(/Gebaut: \d+ von 14 Systemen/)).toBeVisible();
});

test('Ein neuer Spieler tritt der Runde bei', async ({ page, request }) => {
  const seeded = await seed(request, 'neuer-spieler');
  await enter(page, seeded, 'spieler');
  await page.getByLabel('Name im Spiel').fill('Lea');
  await page.getByRole('button', { name: 'Beitreten' }).click();
  await expect(page.getByText('Willkommen, Lea')).toBeVisible();
});
