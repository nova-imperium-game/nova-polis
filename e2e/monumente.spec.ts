// The release of a Dyson swarm to friends and the sale of shares (§12,
// okf/features/monuments.md, okf/features/friends.md): a neighbour becomes a
// friend in „Soziales“ and gets the energy; a realm buys a share of a
// foreign swarm on the map.
import { expect, test } from '@playwright/test';
import { enter, openWindow, seed } from './support';
import { fliege, karte, triff } from './karte';

test('Ein Nachbar wird Freund und bekommt die freigegebene Energie', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-freunde');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'soziales');
  const social = page.locator('[data-window="soziales"]');
  await expect(social).toContainText('Nox möchte dein Freund sein');
  await social.getByRole('button', { name: 'Annehmen' }).click();
  await expect(social).toContainText('FREUNDE (1)');
  await expect(social).toContainText('Freundschaft beenden');
  await page.getByRole('button', { name: 'Horizont' }).click();
  await page.locator('[data-n="open"][data-a="astro"]').first().click();
  await expect(page.locator('[data-window="astro"]')).toContainText(
    /Empfänger: [^.]*Brandstatt \(Nox\)/,
  );
});

test('Ein Reich kauft einen Anteil am fremden Schwarm auf der Karte', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-schwarm-anteil');
  await enter(page, seeded, 'spieler');
  const home = (await karte(page).getAttribute('data-heim'))!;
  const key = `monument:${home.split(':').slice(0, 2).join(':')}`;
  await fliege(page, key, 'system');
  await triff(page, key);
  const card = page.locator('[data-window="auswahl"]');
  await expect(card).toContainText('Gebaut von Kaltmark, Stufe 2.');
  await expect(card).toContainText(/Anteil: [\d.]+ Adamant für/);
  await card.getByRole('button', { name: 'Anteil kaufen' }).click();
  await expect(card).toContainText('Dein Anteil läuft noch');
  await expect(card).toContainText(/\(Lea\): \+\d+ % Energie/);
});
