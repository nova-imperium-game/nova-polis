// The game page itself: what exists today (green) and the first contact of a
// new player (red until accounts exist).
import { expect, test } from '@playwright/test';
import { enter, seed } from './support';

test('Die Spielseite nennt ehrlich, wie viele Systeme gebaut sind', async ({
  page,
}) => {
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Nova Polis' })).toBeVisible();
  await expect(page.getByText(/Gebaut: \d+ von \d+ Systemen/)).toBeVisible();
});

test('Ein neuer Spieler tritt der Runde bei', async ({ page, request }) => {
  const seeded = await seed(request, 'neuer-spieler');
  await enter(page, seeded, 'spieler');
  await page.getByLabel('Name im Spiel').fill('Lea');
  await page.getByRole('button', { name: 'Beitreten' }).click();
  await expect(page.getByText('Willkommen, Lea')).toBeVisible();
});

test('Die Heimatwelt fördert Erz je Takt, eine Mine kostet Erz und fördert mehr', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'spieler');
  await expect(page.getByText('Willkommen, Lea')).toBeVisible();
  const ore = page.getByTestId('erz');
  const start = Number(await ore.textContent());
  await page.getByRole('button', { name: /Mine bauen \(100 Erz\)/ }).click();
  await expect(page.getByTestId('minen')).toHaveText('1');
  await expect(
    page.getByText('Lea baut Mine (Stufe 1) für 100 Erz'),
  ).toBeVisible();
  await expect(page.getByText('5 Erz je Takt')).toBeVisible();
  await expect
    .poll(async () => Number(await ore.textContent()), { timeout: 5_000 })
    .toBeGreaterThan(start - 100);
});
