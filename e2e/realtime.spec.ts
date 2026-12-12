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
