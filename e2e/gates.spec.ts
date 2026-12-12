// The jump gates and Ordal in play (okf/features/gates-ordal.md): beyond the
// scenarios, a press of a button changes the round and the window shows it.
import { expect, test, type Page } from '@playwright/test';
import { enter, openWindow, seed } from './support';

async function start(
  page: Page,
  request: Parameters<typeof seed>[0],
  situation: string,
  key: string,
) {
  const seeded = await seed(request, `szenario-${situation}`);
  await enter(page, seeded, 'spieler');
  await openWindow(page, key);
  return page.locator(`[data-window="${key}"]`);
}

test('Ordal besetzen macht Lea zum Herrn der Welt und die Schürfer unruhiger', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'ordal', 'ord');
  await expect(window).toContainText('Herr der Welt: niemand');
  await window.getByRole('button', { name: 'Besetzen' }).click();
  await expect(window).toContainText('Herr der Welt: Lea');
  await expect(window).toContainText(/Unruhe der Schürfer 57 von 100/);
  await expect(window).toContainText('Förderung üblich');
});

test('Ein Preis über dem gerechten bringt ein Gegenangebot, das sich annehmen lässt', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'ordal-preis', 'ord');
  await window.getByRole('button', { name: '32.000', exact: true }).click();
  await expect(window).toContainText(
    'Gegenangebot der Gilde: 27.500 Adamant je Einheit',
  );
  await window.getByRole('button', { name: 'Annehmen' }).click();
  await expect(window).toContainText('Vertrag: 27.500 Adamant je Einheit');
});

test('Hilfe bei der Wartung bringt eine Seite der Brücke um 10 zurück', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'tor-verschleiss', 'tore');
  await expect(window).toContainText(
    'Seite 1:27 (Richtung 2:11): verschlissen (52 von 100)',
  );
  await window.getByRole('button', { name: /^Bei 1:27 helfen/ }).click();
  await expect(window).toContainText(
    'Seite 1:27 (Richtung 2:11): gewartet (62 von 100)',
  );
  await expect(
    window.getByRole('button', { name: /^Bei 1:27 helfen/ }),
  ).toBeDisabled();
});

test('Wer die Wartung übernimmt, wartet das Tor und ist Raumfahrer', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'tor-wartung', 'tore');
  await window
    .getByRole('button', { name: /^Tor nach 1:39/ })
    .first()
    .click();
  const pick = page.locator('[data-window="auswahl"]');
  await pick.getByRole('button', { name: 'Wartung übernehmen' }).click();
  await expect(pick).toContainText('Wartung: Lea');
  await expect(
    pick.getByRole('button', { name: 'Wartung übernehmen' }),
  ).toBeDisabled();
});
