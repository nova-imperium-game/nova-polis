// Two players see the same world: what one does reaches the other without a
// reload (Reverb websockets, okf/architecture/system.md).
import { expect, test } from '@playwright/test';
import { enter, seed } from './support';

test('Ein Beitritt erscheint beim anderen Spieler ohne Neuladen', async ({
  browser,
  request,
}) => {
  const seeded = await seed(request, 'zwei-spieler');
  const lea = await (await browser.newContext()).newPage();
  const tom = await (await browser.newContext()).newPage();
  await enter(lea, seeded, 'lea');
  await enter(tom, seeded, 'tom');
  await expect(lea.getByText('Tom ist der Runde beigetreten')).toBeVisible();
});

test('Eine Zahl, die der Admin ändert, erreicht den Spieler ohne Neuladen', async ({
  browser,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  const player = await (await browser.newContext()).newPage();
  const admin = await (await browser.newContext()).newPage();
  await enter(player, seeded, 'spieler');
  await expect(
    player.getByRole('button', { name: /Mine bauen \(100 Erz\)/ }),
  ).toBeVisible();
  await enter(admin, seeded, 'admin');
  await admin.goto('/admin/zahlen');
  const row = admin.getByRole('row', { name: /Erz für die erste Mine/ });
  await row.getByRole('spinbutton').fill('80');
  await row.getByRole('button', { name: 'Speichern' }).click();
  await expect(row).toContainText(/gilt ab/);
  await expect(
    player.getByRole('button', { name: /Mine bauen \(80 Erz\)/ }),
  ).toBeVisible();
});
