// Prices of standing mechanics scale with the economy (#167,
// okf/features/pricing.md): base × inflation index × realm factor, never below
// the base; the admin sees the factors and turns the knobs during the round.
import { expect, test } from '@playwright/test';
import { enter, openWindow, seed } from './support';

test('Admin sieht Inflationsindex, Reichsfaktor und Preise der Dauermechaniken', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-preise-skaliert');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/preise');
  await expect(page.getByTestId('inflationsindex')).toHaveText('×3,00');
  const lea = page.getByRole('row', { name: /^Lea ×/ });
  await expect(lea).toContainText('×1,50');
  const guard = page.getByRole('row', {
    name: /Abwehr einrichten oder umstellen/,
  });
  await expect(guard).toContainText('2.000');
  await expect(guard).toContainText('9.000');
});

test('Lea zahlt für die Abwehr den skalierten Preis', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-preise-skaliert');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'aufklaerung');
  const window = page.locator('[data-window="aufklaerung"]');
  await expect(window).toContainText('Umstellen kostet 9.000 Adamant.');
});

test('Der Spielleiter schaltet den Reichsfaktor in der laufenden Runde ab', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-preise-skaliert');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/zahlen');
  const knob = page.getByRole('row', { name: /Wirkung des Reichsfaktors/ });
  await knob.getByRole('spinbutton').fill('0');
  await knob.getByRole('button', { name: 'Speichern' }).click();
  await expect(knob).toContainText(/gilt ab/);
  await page.goto('/admin/preise');
  const guard = page.getByRole('row', {
    name: /Abwehr einrichten oder umstellen/,
  });
  await expect(guard).toContainText('6.000');
});
