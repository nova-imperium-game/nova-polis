// Keeping complexity small after „Silk & Silver“ (ideas section 91, #144):
// markets per system, one competitiveness, binary rights, contracts with a
// term, one of three, expertise on the realm, the league, the trading house,
// the republic, the festival and the cap on free captains. Written red first
// (tests/red-list/e2e-hanse.txt); each turns green with its part of the game.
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

/** Opens a tab of „Hof und Politik“: the menu holds only the window itself. */
async function politics(
  page: Page,
  request: Parameters<typeof seed>[0],
  situation: string,
  key: string,
) {
  const politik = await start(page, request, situation, 'politik');
  await politik
    .getByRole('navigation', { name: 'Reiter' })
    .locator(`[data-a="${key}"]`)
    .click();
  const window = page.locator(`[data-window="${key}"]`);
  await expect(window).toBeVisible();
  return window;
}

test('Ein System mit zwei fremden Welten ist ein Markt mit einer Zeile', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'markt-system', 'handel');
  await expect(
    window.getByText(/^Markt \d+:\d+ · Zoll \d+ % · Eisenfall/),
  ).toHaveCount(1);
  await expect(window.getByText(/Eisenhafen/)).toHaveCount(0);
});

test('Die Versorgung eigener Welten geht vor Gewinnrouten', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'versorgung-zuerst', 'verwalt');
  await expect(window).toContainText('Versorgung geht vor Gewinn');
  await expect(window).toContainText(/wartet: Ware geht in die Versorgung/);
});

test('Zwei Routen in einem Markt teilen die Menge nach Wettbewerbskraft', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'wettbewerb', 'handel');
  await expect(window).toContainText(/Anteil \d+ % gegen Voss \d+ %/);
  await expect(window).toContainText(
    /Wettbewerbskraft \d+ = Expertise \d+ \+ Posten \d+ \+ Ansehen \d+/,
  );
});

test('Ein Exklusivrecht sperrt fremde Routen für eine Ware', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'exklusivrecht', 'handel');
  await window
    .getByRole('button', { name: /^Exklusivrecht vergeben an Kaltmark/ })
    .first()
    .click();
  await expect(window).toContainText(
    /Exklusivrecht Adamant in \d+:\d+: Kaltmark, noch/,
  );
  await expect(window).toContainText(/Voss .*gesperrt: Exklusivrecht/);
});

test('Ein Monopol in mehreren Märkten macht die berührten Welten unruhig', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'monopol', 'handel');
  await expect(window).toContainText(/Dein Monopol auf Adamant in \d+ Märkten/);
  await expect(window).toContainText(/Unruhe \+\d+ auf \d+ fremden Welten/);
});

test('Ein Handelsposten wählt eine von drei Wirkungen', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'handelsposten', 'handel');
  for (const effect of ['Besserer Preis', 'Ansehen beim Besitzer', 'Nachschub'])
    await expect(
      window.getByRole('button', {
        name: new RegExp(`^Handelsposten in \\d+:\\d+: ${effect}`),
      }),
    ).toBeVisible();
  await window
    .getByRole('button', { name: /^Handelsposten in \d+:\d+: Besserer Preis/ })
    .click();
  await expect(window).toContainText(/Handelsposten \d+:\d+: Besserer Preis/);
});

test('Eine Auftragsroute zahlt voraus und ihr Bruch wird vermerkt', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'auftragsroute', 'handel');
  await window.getByRole('button', { name: /^Auftrag annehmen/ }).click();
  await expect(window).toContainText(/Vorschuss \d[\d.]* Adamant erhalten/);
  await expect(window).toContainText(/Auftrag läuft noch \d+/);
  await window.getByRole('button', { name: /^Auftrag brechen/ }).click();
  await expect(window).toContainText(/Vertragsbruch vermerkt/);
});

test('Expertise in einer Ware überdauert den Herrscher', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'expertise-erbe', 'handel');
  await expect(window).toContainText(
    /Expertise Adamant \d+ \(bleibt beim Reich\)/,
  );
});

test('Eine Hanse-Gilde ist eine Liga mit Zusammenhalt', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'liga', 'gilde');
  await expect(window).toContainText(/Zusammenhalt \d+ von 100/);
  await expect(window).toContainText(/geteilte Exklusivrechte \d+/);
});

test('Ein Handelshaus wählt eine von drei Ausrichtungen', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'handelshaus', 'handelshaus');
  for (const kind of ['Frachtführer', 'Kreditgeber', 'Kunsthandwerk'])
    await expect(window.getByRole('button', { name: kind })).toBeVisible();
  await window.getByRole('button', { name: 'Frachtführer' }).click();
  await expect(window).toContainText(
    /Ausrichtung Frachtführer, wechselbar in \d+/,
  );
});

test('Ein Kreditgeber-Haus leiht statt der Hanse', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'kreditgeber', 'hanse');
  await expect(window).toContainText(/Kaltmark leiht als Kreditgeber bis/);
  await window.getByRole('button', { name: 'Bei Kaltmark leihen' }).click();
  await expect(window).toContainText(/Schuld bei Kaltmark: [\d.]+ Adamant/);
});

test('Eine Welt als Republik: die Häuser wählen den Statthalter', async ({
  page,
  request,
}) => {
  const window = await politics(
    page,
    request,
    'republik-welt',
    'politik:welten',
  );
  await expect(window).toContainText(/Republik/);
  await expect(window).toContainText(
    /Statthalter gewählt von .* \(\d+ Stimmen\)/,
  );
});

test('Unter dem Gesetz Republik wählen die Häuser den nächsten Herrscher', async ({
  page,
  request,
}) => {
  const window = await politics(
    page,
    request,
    'republik-reich',
    'politik:thron',
  );
  await expect(window).toContainText('Nachfolge: Wahl der Häuser');
  await expect(window).toContainText(/Vorn liegt .* mit \d+ Stimmen/);
});

test('Ein Fest hebt die Stimmung einer Welt, in einer Republik mehr', async ({
  page,
  request,
}) => {
  const window = await politics(page, request, 'fest', 'politik:welten');
  await window
    .getByRole('button', { name: /^Fest auf .* ausrichten/ })
    .first()
    .click();
  await expect(window).toContainText(/Fest: Stimmung \+\d+, klingt ab in \d+/);
});

test('Freie Kapitäne sind je Reich begrenzt', async ({ page, request }) => {
  const window = await start(page, request, 'freie-kapitaene', 'flotten');
  await expect(window).toContainText(/Freie Kapitäne \d+ von \d+/);
  await expect(
    window.getByRole('button', { name: /^Kapitän anheuern/ }),
  ).toBeDisabled();
});

test('Eine Republik handelt besser: weniger Zoll, billigerer Handelsposten', async ({
  page,
  request,
}) => {
  const window = await start(page, request, 'republik-handel', 'handel');
  await expect(window).toContainText(
    /als Republik zahlt die Route \d+ ‰ des Zolls/,
  );
  await expect(window).toContainText(
    /Kostet [\d.]+ Adamant \(Republik: statt [\d.]+\)/,
  );
});
