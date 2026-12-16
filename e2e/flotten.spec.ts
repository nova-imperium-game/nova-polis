// The letters of marque and the free captains of the fleets
// (okf/features/fleets-battle.md): a realm issues a letter against a rival
// whose route flies through a pirate area, sees the letter of a rival against
// itself, and hires a free captain while it has room.
import { expect, test } from '@playwright/test';
import { enter, openWindow, seed } from './support';

test('Ein Kaperbrief richtet ein Piratengebiet gegen einen Gegner', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-kaperbrief');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'kaperbriefe');
  const window = page.locator('[data-window="kaperbriefe"]');
  await expect(window).toContainText(
    /Haus Kaltmark lässt in Rostgürtel deine Routen kapern/,
  );
  await expect(window).toContainText('Kaperbriefe 0 von 2');
  await window
    .getByRole('button', {
      name: /^Kaperbrief gegen Haus Kaltmark: Aschennest/,
    })
    .click();
  await expect(window).toContainText('Kaperbriefe 1 von 2');
  await expect(window).toContainText(
    /Gegen Haus Kaltmark in Aschennest: noch \d+ T, erbeutet 0/,
  );
});

test('Ein freier Kapitän wird angeheuert, solange das Reich Platz hat', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-flotte-haltung');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'flotten');
  const window = page.locator('[data-window="flotten"]');
  await expect(window).toContainText(/Freie Kapitäne 0 von \d+/);
  await window.getByRole('button', { name: /^Kapitän anheuern/ }).click();
  await expect(window).toContainText(/Freie Kapitäne 1 von \d+/);
  await expect(window).toContainText(
    /Freier Kapitän: Vask Orrin, Vertrag noch \d+ T/,
  );
});
