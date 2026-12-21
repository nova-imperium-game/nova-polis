// The surface of the game master (owner, 2026-12-16, #168): a game master
// evens out faults of the system for a single realm on its own surface of
// tables (/gm), and looks at the game of a realm exactly as its player sees
// it, only looking and moving. The GM has no realm and stays invisible; every
// intervention needs a reason and stands in the log; the GM decides whether
// the realm is told; a player action is compensated on top, never replayed.
import { expect, type Locator, type Page } from '@playwright/test';
import { test } from '@playwright/test';
import { enter, openWindow, seed, type Seeded } from './support';

/** Opens the realm of Lea on the GM surface. */
async function viewLea(page: Page, seeded: Seeded): Promise<Locator> {
  await enter(page, seeded, 'gm');
  await expect(page).toHaveURL(/\/gm\/reiche$/);
  await page.getByRole('link', { name: 'Lea' }).click();
  await expect(
    page.getByRole('heading', { name: 'Spielleitung: Lea' }),
  ).toBeVisible();
  return page.locator('main');
}

/** Unfolds a notice of the game master in the tab „Funk“ of the band. */
async function openRadio(page: Page, title: string | RegExp): Promise<void> {
  const band = page.getByRole('region', { name: 'Lage' });
  await band.locator('[data-band-main]').click();
  await band.getByRole('button', { name: 'FUNK' }).click();
  await band.getByRole('listitem').getByRole('button', { name: title }).click();
}

/** Books on a store of Lea's capital from the window „Spielleitung“. */
async function book(
  desk: Locator,
  amount: string,
  reason: string,
  notify: boolean,
): Promise<void> {
  const form = desk.getByRole('form', { name: 'Lager buchen' });
  await form.getByLabel('Gut').selectOption({ label: 'Adamant' });
  await form.getByLabel('Menge').fill(amount);
  await form.getByLabel('Grund').fill(reason);
  await form.getByLabel('Spieler benachrichtigen').setChecked(notify);
  await form.getByRole('button', { name: 'Buchen' }).click();
}

test('Der Admin lädt einen GM ein, der GM hat kein Reich', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/einladungen');
  const stamp = Date.now();
  const invite = async (name: string, address: string, role: string) => {
    await page.getByLabel('Name des Spielers').fill(name);
    await page.getByLabel('E-Mail-Adresse').fill(address);
    await page.getByLabel('Rolle').selectOption({ label: role });
    await page.getByRole('button', { name: 'Einladen' }).click();
  };
  await invite('Nora', `nora-${stamp}@example.org`, 'Spielleitung (GM)');
  const row = page.getByRole('row', { name: /Nora/ });
  await expect(row).toContainText('Spielleitung, ohne Reich');
  await expect(row).toContainText('Link verschickt');
  // a game master never shares the address of a player account
  await invite('Ida', `ida-${stamp}@example.org`, 'Spieler');
  await expect(page.getByRole('row', { name: /Ida/ })).toBeVisible();
  await invite('Ida2', `IDA-${stamp}@example.org`, 'Spielleitung (GM)');
  await expect(page.getByRole('alert')).toContainText(
    'Diese E-Mail-Adresse nutzt schon ein Konto',
  );
  await enter(page, seeded, 'gm');
  await expect(page).toHaveURL(/\/gm\/reiche$/);
  await expect(page.getByRole('row', { name: /Lea/ })).toBeVisible();
  await page.goto('/');
  await expect(page).toHaveURL(/\/gm\/reiche$/);
});

test('Ein Admin wechselt zwischen Verwaltung und Spielleitung', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  await enter(page, seeded, 'admin');
  await expect(page).toHaveURL(/\/admin/);
  await page.goto('/gm/reiche');
  await expect(page.getByRole('row', { name: /Lea/ })).toBeVisible();
  await page.getByRole('link', { name: 'Verwaltung' }).click();
  await expect(page).toHaveURL(/\/admin/);
});

test('GM und Admin treten nicht bei, Spieler kommen nicht in die Spielleitung', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  for (const seat of ['gm', 'admin']) {
    await enter(page, seeded, seat);
    const join = await page.request.post('/beitritt', {
      data: { name: 'Mara' },
    });
    expect(join.status(), seat).toBe(403);
  }
  await enter(page, seeded, 'spieler');
  const desk = await page.request.get('/gm/reiche');
  expect(desk.status()).toBe(403);
  const book = await page.request.post('/gm/eingriff', {
    data: { order: 'message', seat: 1, reason: 'x', notify: true },
  });
  expect(book.status()).toBe(403);
});

test('Der GM sieht das Spiel wie der Spieler, nur ansehen und bewegen', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  await enter(page, seeded, 'gm');
  await page
    .getByRole('row', { name: /Lea/ })
    .getByRole('button', { name: 'Spieleransicht' })
    .click();
  await expect(page.getByText('Ansicht als Lea')).toBeVisible();
  await expect(page.getByTestId('erz')).toBeVisible();
  await expect(page.getByRole('button', { name: /Mine bauen/ })).toBeDisabled();
  await openWindow(page, 'konto');
  const act = await page.request.post('/handeln', {
    data: { window: 'konto', name: 'x', argument: '' },
  });
  expect(act.status()).toBe(403);
  await page.getByRole('button', { name: 'Ansicht beenden' }).click();
  await expect(page).toHaveURL(/\/gm\/reiche$/);
});

test('Der GM schreibt mit Grund gut, der Spieler sieht den Hinweis', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  const desk = await viewLea(page, seeded);
  await book(desk, '300', 'Verlust durch Fehler im Handel', true);
  await expect(desk).toContainText('+300 Adamant');
  await enter(page, seeded, 'spieler');
  await openRadio(page, /Spielleitung: \+300 Adamant/);
  await expect(page.getByText('Verlust durch Fehler im Handel')).toBeVisible();
  await expect(page.getByText('Mara')).toHaveCount(0);
  await enter(page, seeded, 'admin');
  await page.goto('/admin/protokoll?rolle=gm&aktion=gm.adjust');
  const entry = page.getByRole('row', { name: /gm\.adjust/ });
  await expect(entry).toContainText('Verlust durch Fehler im Handel');
  await expect(entry).toContainText('mit Hinweis');
  await expect(entry).toContainText('gm');
});

test('Ohne Grund und unter null lehnt die Spielleitung ab', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  const desk = await viewLea(page, seeded);
  await book(desk, '5', '', true);
  await expect(page.getByRole('alert')).toContainText('Ein Grund ist Pflicht');
  await book(desk, '-999999999', 'Ausgenutzter Fehler', false);
  await expect(page.getByRole('alert')).toContainText('weniger als null');
});

test('Ein stiller Abzug zeigt dem Spieler nichts, steht aber im Protokoll', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  const desk = await viewLea(page, seeded);
  await book(desk, '-10', 'Ausgenutzter Fehler am Tor', false);
  await expect(desk).toContainText('-10 Adamant');
  await enter(page, seeded, 'spieler');
  await expect(page.getByText('Ausgenutzter Fehler am Tor')).toHaveCount(0);
  await expect(page.getByText('Spielleitung')).toHaveCount(0);
  await enter(page, seeded, 'admin');
  await page.goto('/admin/protokoll?rolle=gm&aktion=gm.adjust');
  const entry = page.getByRole('row', { name: /gm\.adjust/ });
  await expect(entry).toContainText('still');
});

test('Der GM gleicht eine Aktion des Spielers obendrauf aus', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  const desk = await viewLea(page, seeded);
  const action = desk.getByRole('row', { name: /baut Mine/ }).first();
  await action.getByRole('button', { name: 'Ausgleichen' }).click();
  const form = desk.getByRole('form', { name: 'Erz buchen' });
  await expect(form.getByLabel('Menge')).not.toHaveValue('');
  const cost = Number(await form.getByLabel('Menge').inputValue());
  expect(cost).toBeGreaterThan(0);
  await expect(form.getByLabel('Grund')).toHaveValue(/^Ausgleich: /);
  await form.getByRole('button', { name: 'Buchen' }).click();
  const booked = desk.getByRole('region', { name: 'Eingriffe' });
  await expect(booked).toContainText(`+${cost} Erz`);
  await expect(booked).toContainText('Ausgleich: Lea baut Mine');
});

test('Der GM schreibt dem Spieler eine Nachricht', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  const desk = await viewLea(page, seeded);
  const form = desk.getByRole('form', { name: 'Nachricht' });
  await form.getByLabel('Text').fill('Wir haben den Fehler behoben.');
  await form.getByRole('button', { name: 'Senden' }).click();
  // the message is stored before the player looks: no race with the request
  await expect(desk.getByRole('region', { name: 'Eingriffe' })).toContainText(
    'Wir haben den Fehler behoben.',
  );
  await enter(page, seeded, 'spieler');
  await openRadio(page, 'Spielleitung: Nachricht');
  await expect(page.getByText('Wir haben den Fehler behoben.')).toBeVisible();
});
