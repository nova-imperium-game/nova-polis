// Round end, archive and Runden-Rewind as in nova-imperium
// (okf/features/round-archive.md there; owner, 2026-12-11, #94).
import { expect, test } from '@playwright/test';
import { enter, seed } from './support';

test('„Runde abschließen“ archiviert die Runde, das Spiel läuft bis „Neue Runde“', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/runden');
  await page.getByRole('button', { name: 'Runde abschließen' }).click();
  await page.getByRole('button', { name: 'Abschließen bestätigen' }).click();
  await expect(page.getByRole('row', { name: /Runde 1/ })).toContainText(
    'abgeschlossen',
  );
  await enter(page, seeded, 'spieler');
  await expect(page.getByRole('main')).toBeVisible();
});

test('„Neue Runde“ schließt die alte automatisch ab', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/runden');
  await page.getByRole('button', { name: 'Neue Runde' }).click();
  await page.getByRole('button', { name: 'Neue Runde bestätigen' }).click();
  await expect(page.getByRole('row', { name: /Runde 1/ })).toContainText(
    'abgeschlossen',
  );
  await expect(page.getByRole('row', { name: /Runde 2/ })).toContainText(
    'läuft',
  );
});

test('Ein Spieler sieht den Runden-Rewind einer beendeten Runde', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'runde-beendet');
  await enter(page, seeded, 'spieler');
  await page.goto('/archiv');
  await page.getByRole('button', { name: 'Rewind ansehen' }).first().click();
  await expect(
    page.getByRole('heading', { name: 'Dein Runden-Rewind' }),
  ).toBeVisible();
  await page.getByRole('button', { name: 'Weiter' }).click();
  await expect(page.getByText(/Karte 2 von/)).toBeAttached();
});

test('Die laufende Runde hat keinen Rewind', async ({ page, request }) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'spieler');
  await page.goto('/archiv');
  await expect(page.getByText('Nach Rundenende verfügbar')).toBeVisible();
  await expect(
    page.getByRole('button', { name: 'Rewind ansehen' }),
  ).toHaveCount(0);
});
