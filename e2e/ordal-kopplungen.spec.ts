// The couplings of Ordal, Richtquarz and the bridges (section 89, Z53 to Z71
// of studie-v3/metrik/zusammenspiel.js) and two ideas of the guild and the
// drift (okf/features/v3-study-ideas.md: guild strike, drift conjunctions),
// as a player sees them in the windows „ord“ (Ordal), „tore“ (Sprungtore)
// and „Hof und Politik“. Written red first (okf/architecture/testing.md).
//
// The numbers are those of crates/polis-config/params.toml, not the study.
// The situations `kopplung-*` are new scenarios of server/seeds/gates.json
// (seeded as `szenario-kopplung-*`); they need these new keys besides the
// existing ones: ordal.holder ("bund"), ordal.contract, ordal.rising_days_ago,
// ordal.contract_since_days, gate.locked, streams, capital_mood,
// capital_form, houses, exit_target, strike_members.
// Time moves only by the admin's „Vorspulen“ (/admin/uhr), as in
// e2e/clock.spec.ts; a gates pulse is a game day, a gates week seven.
import { expect, test, type Locator, type Page } from '@playwright/test';
import { enter, openWindow, seed, type Seeded } from './support';

type Request = Parameters<typeof seed>[0];

async function begin(page: Page, request: Request, situation: string) {
  const seeded = await seed(request, `szenario-${situation}`);
  await enter(page, seeded, 'spieler');
  return seeded;
}

async function view(page: Page, key: string) {
  await openWindow(page, key);
  return page.locator(`[data-window="${key}"]`);
}

/** A tab of „Hof und Politik“: the menu holds only the window itself. */
async function politics(page: Page, key: string) {
  const politik = await view(page, 'politik');
  await politik
    .getByRole('navigation', { name: 'Reiter' })
    .locator(`[data-a="${key}"]`)
    .click();
  const window = page.locator(`[data-window="${key}"]`);
  await expect(window).toBeVisible();
  return window;
}

/** The admin fast-forwards the game clock by `by` (`7d`), then Lea is back. */
async function forward(page: Page, seeded: Seeded, by: string) {
  await enter(page, seeded, 'admin');
  await page.goto('/admin/uhr');
  if (!(await page.getByTestId('spielzeit').isVisible())) {
    // the session cookie of the login may not be set yet under load: once more
    await enter(page, seeded, 'admin');
    await page.goto('/admin/uhr');
  }
  const before = await page.getByTestId('spielzeit').textContent();
  await page.getByLabel('Vorspulen um').fill(by);
  await page.getByRole('button', { name: 'Vorspulen' }).click();
  await expect(page.getByTestId('spielzeit')).not.toHaveText(before ?? '');
  await enter(page, seeded, 'spieler');
}

/** The line of the flight order between two galaxies in „tore“ (`1 → 2`). */
function route(window: Locator, pair: string): Locator {
  return window.getByText(new RegExp(`^Flugauftrag Galaxie ${pair}:`));
}

/** The first number of the text that `pattern` captures („4.000“ → 4000). */
async function captured(window: Locator, pattern: RegExp): Promise<number> {
  await expect(window).toContainText(pattern);
  const found = pattern.exec((await window.textContent()) ?? '');
  expect(found, `${pattern}`).toBeTruthy();
  return Number(found![1]!.replaceAll('.', ''));
}

test('Z53: Harter Abbau auf Ordal treibt die Unruhe der Schürfer und macht jede Einheit teurer', async ({
  page,
  request,
}) => {
  const seeded = await begin(page, request, 'ordal-preis');
  let window = await view(page, 'ord');
  await expect(window).toContainText('zu 32.000 Adamant je Einheit');
  await window.getByRole('button', { name: 'hart (18 je Woche)' }).click();
  await expect(window).toContainText(
    'Förderung hart: 18 je Woche zu 56.000 Adamant je Einheit (Raubbau 0 %)',
  );
  await expect(window).toContainText(
    'Unruhe der Schürfer 42 von 100 · +6 je Woche',
  );
  await forward(page, seeded, '7d');
  window = await view(page, 'ord');
  await expect(window).toContainText('Unruhe der Schürfer 47 von 100');
  await expect(window).toContainText(
    'zu 58.744 Adamant je Einheit (Raubbau 4 %)',
  );
});

test('Z54: Im Aufstand fließt kein Richtquarz, die Brücke zwischen den Galaxien verliert ihre Ausrichtung', async ({
  page,
  request,
}) => {
  const seeded = await begin(page, request, 'kopplung-z54');
  let window = await view(page, 'ord');
  await expect(window).toContainText('Die Schürfer haben sich erhoben.');
  await expect(window).toContainText(
    'Kein Richtquarz fließt; die Brücken verlieren ihre Ausrichtung.',
  );
  await forward(page, seeded, '7d');
  window = await view(page, 'ord');
  await expect(window).toContainText('Dein Lager: 0 Richtquarz');
  await expect(await view(page, 'tore')).toContainText(
    'Seite 1:27 (Richtung 2:11): gewartet (65 von 100)',
  );
});

test('Z55: Siegt der Aufstand, trifft eine Welle jede unzufriedene Welt', async ({
  page,
  request,
}) => {
  const seeded = await begin(page, request, 'kopplung-aufstand-siegt');
  await expect(await politics(page, 'politik:welten')).not.toContainText(
    'Welle aus Ordal',
  );
  await forward(page, seeded, '2d');
  await expect(await view(page, 'ord')).toContainText(
    'Herr der Welt: Schürferbund von Ordal',
  );
  await expect(await politics(page, 'politik:welten')).toContainText(
    /Welle aus Ordal: Stimmung −\d+/,
  );
});

test('Z56: Ein siegreicher Aufstand bringt ein sechstes Haus hervor', async ({
  page,
  request,
}) => {
  const seeded = await begin(page, request, 'kopplung-aufstand-siegt');
  await expect(await politics(page, 'politik:haeuser')).not.toContainText(
    'Schürferbund von Ordal',
  );
  await forward(page, seeded, '2d');
  await expect(await politics(page, 'politik:haeuser')).toContainText(
    'Schürferbund von Ordal',
  );
});

test('Z57: Die Gilde zu Hilfe rufen beendet den Aufstand und kostet Adamant', async ({
  page,
  request,
}) => {
  await begin(page, request, 'kopplung-z57');
  const window = await view(page, 'ord');
  await expect(window).toContainText('Die Schürfer haben sich erhoben.');
  await expect(window).toContainText('Unruhe −40, 100.000 Adamant');
  await window.getByRole('button', { name: 'Mission der Gilde' }).click();
  await expect(window).toContainText('Unruhe der Schürfer 46 von 100');
  await expect(window).not.toContainText('Die Schürfer haben sich erhoben.');
});

test('Z58: Ist der Dunkle-Materie-Strom leer geschürft, bricht er zusammen', async ({
  page,
  request,
}) => {
  const seeded = await begin(page, request, 'kopplung-strom');
  await expect(await view(page, 'tore')).toContainText(
    'Dunkle-Materie-Strom Galaxie 1–2: noch 2 Dunkle Materie',
  );
  await forward(page, seeded, '7d');
  const window = await view(page, 'tore');
  await expect(window).toContainText(
    'Dunkle-Materie-Strom Galaxie 1–2: versiegt',
  );
  await expect(window).toContainText('Er trägt keinen Weg mehr');
});

test('Z59: Ohne Vertrag mit der Gilde fließt kein Richtquarz; ein angenommener Preis bringt Adamant und hält die Brücke', async ({
  page,
  request,
}) => {
  const seeded = await begin(page, request, 'kopplung-z59');
  await forward(page, seeded, '7d');
  await expect(await view(page, 'tore')).toContainText(
    'Seite 1:27 (Richtung 2:11): gewartet (73 von 100)',
  );
  const window = await view(page, 'ord');
  await window.getByRole('button', { name: '20.000', exact: true }).click();
  await expect(window).toContainText('Vertrag: 20.000 Adamant je Einheit');
  await forward(page, seeded, '1d');
  await expect(await view(page, 'ord')).toContainText(
    /Letzte Lieferung an die Gilde: [\d,]+ Richtquarz für [\d.]+ Adamant/,
  );
  await expect(await view(page, 'tore')).toContainText(
    'Seite 1:27 (Richtung 2:11): gewartet (100 von 100)',
  );
});

test('Z60: Wer Richtquarz an Kaltmark verkauft, damit es ihn hortet, verliert Ansehen bei der Raumfahrergilde', async ({
  page,
  request,
}) => {
  await begin(page, request, 'ordal-preis');
  await expect(await view(page, 'tore')).toContainText(
    'Dein Ansehen bei ihr: 50',
  );
  const window = await view(page, 'ord');
  await window.getByRole('button', { name: 'An Kaltmark verkaufen' }).click();
  await expect(window).toContainText('Dein Lager: 4 Richtquarz');
  await expect(await view(page, 'tore')).toContainText(
    'Dein Ansehen bei ihr: 46',
  );
});

test('Z61: Gehorteter Richtquarz verliert 5 % je Woche, solange er in keinem Tor steckt', async ({
  page,
  request,
}) => {
  const seeded = await begin(page, request, 'kopplung-z61');
  let window = await view(page, 'ord');
  await expect(window).toContainText('Dein Lager: 100 Richtquarz');
  await expect(window).toContainText('gehortet verliert er 5 % je Woche');
  await forward(page, seeded, '7d');
  window = await view(page, 'ord');
  await expect(window).toContainText('Dein Lager: 95 Richtquarz');
});

test('Z62: Wer Ordal dem Schürferbund wieder abnimmt, verliert bei jedem Haus Ansehen und beginnt mit 60 Unruhe', async ({
  page,
  request,
}) => {
  test.slow();
  const seeded = await begin(page, request, 'kopplung-z62');
  const window = await view(page, 'ord');
  await expect(window).toContainText('Herr der Welt: Schürferbund von Ordal');
  await window.getByRole('button', { name: 'Besetzen' }).click();
  await forward(page, seeded, '3d');
  const ordal = await view(page, 'ord');
  await expect(ordal).toContainText('Herr der Welt: Lea');
  await expect(ordal).toContainText('Unruhe der Schürfer 60 von 100');
  const houses = await politics(page, 'politik:haeuser');
  await expect(houses).toContainText(/Schürferbund von Ordal\s*Gegenspieler/);
  // the retake costs 10 with every house (ordal.retake_standing), nothing else
  expect(await captured(houses, /Haus Veyr[^]*?Ansehen (\d+)/)).toBe(40);
  expect(await captured(houses, /Glutsippe Askar[^]*?Ansehen (\d+)/)).toBe(46);
});

test('Z63: Unter der Tyrannei gibt es auf Ordal keinen Ältestenrat; unter der Volksherrschaft kostet die Garnison das Doppelte', async ({
  page,
  request,
}) => {
  await begin(page, request, 'kopplung-z63-tyrannei');
  let window = await view(page, 'ord');
  await expect(
    window.getByRole('button', { name: 'Ältestenrat' }),
  ).toBeDisabled();
  await expect(window).toContainText(
    'Unter der Tyrannei gibt es keinen Ältestenrat',
  );
  await begin(page, request, 'kopplung-z63-volk');
  window = await view(page, 'ord');
  await expect(window).toContainText('Unruhe −20, 120.000 Adamant');
  await expect(window.getByRole('button', { name: 'Garnison' })).toBeEnabled();
});

test('Z64: Ein zusammengebrochener Strom fehlt im Flugauftrag zwischen den Galaxien', async ({
  page,
  request,
}) => {
  const seeded = await begin(page, request, 'kopplung-strom');
  await expect(route(await view(page, 'tore'), '1 → 2')).toContainText(
    'Dunkle-Materie-Strom',
  );
  await forward(page, seeded, '7d');
  const flight = route(await view(page, 'tore'), '1 → 2');
  await expect(flight).toContainText('Marschflug');
  await expect(flight).not.toContainText('Dunkle-Materie-Strom');
});

test('Z65: Jede Seite einer Brücke verschleißt nach der Fracht, die von ihr abfliegt', async ({
  page,
  request,
}) => {
  await begin(page, request, 'kopplung-z65');
  const window = await view(page, 'tore');
  const heavy = window.getByText(/^Seite 1:27 \(Richtung 2:11\)/);
  await expect(heavy).toContainText('gewartet (100 von 100)');
  await expect(heavy).toContainText('Fracht 35.000 t je Woche, −55 je Woche');
  const idle = window.getByText(/^Seite 2:11 \(Richtung 1:27\)/);
  await expect(idle).toContainText('gewartet (100 von 100)');
  await expect(idle).toContainText('Fracht 0 t je Woche, −5 je Woche');
});

test('Z66: Unter 60 springen Flotten langsamer durch die Brücke, unter 30 droht Verlust', async ({
  page,
  request,
}) => {
  await begin(page, request, 'kopplung-z66');
  const window = await view(page, 'tore');
  const slow = window.getByText(/^Seite 1:27 \(Richtung 2:11\)/);
  await expect(slow).toContainText('verschlissen (50 von 100)');
  await expect(slow).toContainText('Sprünge werden langsamer');
  await expect(slow).not.toContainText('Sprünge können Schiffe kosten');
  const risky = window.getByText(/^Seite 2:11 \(Richtung 1:27\)/);
  await expect(risky).toContainText('riskant (20 von 100)');
  await expect(risky).toContainText('Sprünge können Schiffe kosten (10 %)');
});

test('Z67: Erreicht eine Seite 0, bricht die ganze Brücke zusammen und fehlt im Flugauftrag', async ({
  page,
  request,
}) => {
  const seeded = await begin(page, request, 'kopplung-z67');
  await expect(route(await view(page, 'tore'), '1 → 2')).toContainText(
    'Brücke 1:27–2:11',
  );
  await forward(page, seeded, '7d');
  const window = await view(page, 'tore');
  await expect(window).toContainText(
    'Die Brücke ist zusammengebrochen und trägt keinen Weg mehr.',
  );
  await expect(window).not.toContainText('Seite 2:11 (Richtung 1:27)');
  await expect(route(window, '1 → 2')).not.toContainText('Brücke 1:27–2:11');
});

test('Z68: Die Gilde wartet mit Richtquarz nach Verschleiß: mehr Fracht, mehr Quarz', async ({
  page,
  request,
}) => {
  await begin(page, request, 'kopplung-z68');
  const window = await view(page, 'tore');
  await expect(window).toContainText(
    'Brücke 1:27–2:11: Wartung braucht 1 Richtquarz je Woche',
  );
  await expect(window).toContainText(
    'Brücke 1:30–2:20: Wartung braucht 4 Richtquarz je Woche',
  );
});

test('Z69: Andere helfen mit Adamant um höchstens 10 je Woche; ohne Quarz verdoppelt sich der Preis alle zwei Wochen', async ({
  page,
  request,
}) => {
  await begin(page, request, 'kopplung-z69');
  const window = await view(page, 'tore');
  const help = window.getByRole('button', {
    name: 'Bei 1:27 helfen (50.000 Adamant)',
  });
  await help.click();
  await expect(window).toContainText(
    'Seite 1:27 (Richtung 2:11): gewartet (60 von 100)',
  );
  await expect(help).toBeDisabled();
  await expect(
    window.getByRole('button', { name: 'Bei 1:30 helfen (200.000 Adamant)' }),
  ).toBeEnabled();
});

test('Z70: Wer die Sperre der Gilde hackt, verliert 10 Ansehen und fliegt langsamer', async ({
  page,
  request,
}) => {
  await begin(page, request, 'kopplung-z70');
  const window = await view(page, 'tore');
  await expect(window).toContainText('Dein Ansehen bei ihr: 50');
  await expect(route(window, '1 → 2')).not.toContainText('Brücke 1:27–2:11');
  await window.getByRole('button', { name: 'Sperre hacken' }).click();
  await expect(window).toContainText('Dein Ansehen bei ihr: 40');
  await expect(window).toContainText('Gehackt: Sprünge dauern doppelt so lang');
  await expect(route(window, '1 → 2')).toContainText('Brücke 1:27–2:11');
});

test('Z71: Die Grenze der Abfahrt ist ein Fünftel des mittleren Galaxienabstands; der Kleine Reif liegt darunter', async ({
  page,
  request,
}) => {
  await begin(page, request, 'kopplung-z71');
  const window = await view(page, 'tore');
  const limit = await captured(window, /höchstens ([\d.]+) Karteneinheiten/);
  const mean = await captured(
    window,
    /Ein Fünftel des mittleren Abstands der Galaxien \(([\d.]+)\)/,
  );
  expect(limit).toBe(Math.floor(mean / 5));
  const reif = await captured(
    window,
    /Galaxie 3: ([\d.]+) entfernt, erreichbar/,
  );
  expect(reif).toBeLessThanOrEqual(limit);
  await expect(
    window.getByRole('button', { name: 'Abfahrt nach 3:5 in Auftrag geben' }),
  ).toBeEnabled();
});

test('Streik: Bleibt der Richtquarz-Preis wochenlang unter dem gerechten, schließt die Gilde ihre Tore für einige Tage', async ({
  page,
  request,
}) => {
  const seeded = await begin(page, request, 'kopplung-streik');
  await expect(await view(page, 'tore')).toContainText(
    'Streik droht: Der Richtquarz-Preis liegt seit 2 Wochen unter dem gerechten',
  );
  await forward(page, seeded, '1d');
  let window = await view(page, 'tore');
  await expect(window).toContainText(
    /Die Raumfahrergilde streikt: Ihre Tore sind geschlossen, noch \d+ T/,
  );
  await expect(window).toContainText('Quorum erreicht: 3 von 4 Mitgliedern');
  await expect(window).toContainText('Ansehen der Gilde −5 bei jedem Reich');
  await expect(route(window, '1 → 2')).not.toContainText('Brücke 1:27–2:11');
  await forward(page, seeded, '3d');
  window = await view(page, 'tore');
  await expect(window).not.toContainText('Die Raumfahrergilde streikt');
  await expect(route(window, '1 → 2')).toContainText('Brücke 1:27–2:11');
});

test('Konjunktion: Zwei Galaxien nähern sich für einige Tage, Brücken verschleißen weniger, brauchen halb so viel Quarz, der Preis fällt; angekündigt Wochen vorher', async ({
  page,
  request,
}) => {
  const seeded = await begin(page, request, 'weg-zwischen-galaxien');
  await expect(await view(page, 'tore')).not.toContainText('Driftkonjunktion');
  await forward(page, seeded, '4d');
  await expect(await view(page, 'tore')).toContainText(
    /Driftkonjunktion: Galaxie \d+ und \d+ kommen sich nahe \(in \d+ T\)/,
  );
  await forward(page, seeded, '6d');
  const window = await view(page, 'tore');
  await expect(window).toContainText(/kommen sich nahe \(jetzt, noch \d+ T\)/);
  await expect(window).toContainText(
    'Dann verschleißt eine Brücke zwischen ihnen 50 % weniger und braucht 50 % weniger Richtquarz',
  );
  await expect(await view(page, 'ord')).toContainText(
    /hält [\d.]+ Adamant je Einheit für gerecht \(Driftkonjunktion −20 %\)/,
  );
});
