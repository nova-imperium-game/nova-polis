// The game clock as in nova-imperium (okf/features/game-clock.md there):
// pause and resume everywhere, fast-forward on demo and test only, never back.
import { expect, test } from '@playwright/test';
import { enter, seed } from './support';

test('Die Spieluhr steht still und läuft weiter', async ({ page, request }) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/uhr');
  await page.getByRole('button', { name: 'Anhalten' }).click();
  await expect(page.getByRole('status')).toContainText('Die Spieluhr steht');
  await page.getByRole('button', { name: 'Fortsetzen' }).click();
  await expect(page.getByRole('status')).toContainText('Die Spieluhr läuft');
});

test('Vorspulen bewegt die Spielzeit auf einer Testinstanz', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/uhr');
  const before = await page.getByTestId('spielzeit').textContent();
  await page.getByLabel('Vorspulen um').fill('1h');
  await page.getByRole('button', { name: 'Vorspulen' }).click();
  await expect(page.getByTestId('spielzeit')).not.toHaveText(before ?? '');
  await expect(page.getByRole('button', { name: /Zurück/ })).toHaveCount(0);
});
