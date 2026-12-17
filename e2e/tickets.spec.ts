// Support tickets (Sys/Tickets, #729): a player files a ticket in the game
// in at most 4 clicks; it carries its context (open windows, round, game
// time, realm) by itself. A game master answers on the GM surface (/gm); the
// player and the GM write back and forth in the ticket, and every answer of
// the GM also comes as a notice in „Funk“, signed „Spielleitung“. The
// navigation of /gm counts the open tickets. The admin keeps the categories
// (add, rename, switch off) live in the panel (owner, 2026-12-17).
import { expect, type Locator, type Page } from '@playwright/test';
import { test } from '@playwright/test';
import { enter, openWindow, seed, type Seeded } from './support';

/** The owner's click limit for filing a ticket. */
const TICKET_CLICKS = 4;

/** Clicks `target` and counts the click. */
async function tap(
  target: Locator,
  counter: { clicks: number },
): Promise<void> {
  counter.clicks += 1;
  await target.click();
}

/**
 * Files a ticket as the player, with the window „Einstellungen und Konto“
 * open, and returns the clicks it took (opening the context window does not
 * count: it is where the player stands).
 */
async function fileTicket(
  page: Page,
  seeded: Seeded,
  text: string,
  category?: string,
): Promise<number> {
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'konto');
  const counter = { clicks: 0 };
  await tap(page.getByRole('button', { name: 'Menü' }), counter);
  await tap(page.locator('[data-open="ticket"]'), counter);
  const window = page.locator('[data-window="ticket"]');
  const form = window.getByRole('form', { name: 'Ticket melden' });
  if (category) {
    counter.clicks += 1;
    await form.getByLabel('Kategorie').selectOption({ label: category });
  }
  await tap(form.getByLabel('Was ist passiert?'), counter);
  await form.getByLabel('Was ist passiert?').fill(text);
  await tap(form.getByRole('button', { name: 'Senden' }), counter);
  await expect(window).toContainText('Dein Ticket ist bei der Spielleitung');
  return counter.clicks;
}

/** Opens the GM's list of tickets and the ticket with `text`. */
async function openTicket(
  page: Page,
  seeded: Seeded,
  text: string,
): Promise<Locator> {
  await enter(page, seeded, 'gm');
  await page
    .getByRole('navigation', { name: 'Spielleitung' })
    .getByRole('link', { name: /Tickets/ })
    .click();
  await expect(page).toHaveURL(/\/gm\/tickets$/);
  await page
    .getByRole('row', { name: new RegExp(text) })
    .getByRole('link')
    .first()
    .click();
  return page.locator('main');
}

/** Unfolds a notice in the tab „Funk“ of the band. */
async function openRadio(page: Page, title: string | RegExp): Promise<void> {
  const band = page.getByRole('region', { name: 'Lage' });
  await band.locator('[data-band-main]').click();
  await band.getByRole('button', { name: 'FUNK' }).click();
  await band.getByRole('listitem').getByRole('button', { name: title }).click();
}

test('Ein Spieler meldet ein Ticket in höchstens 4 Klicks, der Kontext kommt mit', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  const clicks = await fileTicket(
    page,
    seeded,
    'Meine Flotte hängt am Tor fest',
  );
  expect(clicks).toBeLessThanOrEqual(TICKET_CLICKS);
  const ticket = await openTicket(
    page,
    seeded,
    'Meine Flotte hängt am Tor fest',
  );
  const context = ticket.getByRole('region', { name: 'Kontext' });
  await expect(context).toContainText('Lea');
  await expect(context).toContainText('Einstellungen und Konto');
  await expect(context).toContainText(/Runde/);
  await expect(context).toContainText(/Spielzeit/);
  await expect(ticket).toContainText('Fehler');
  await expect(ticket).toContainText('offen');
});

test('Die Spielleitung zählt offene Tickets in ihrer Navigation', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  await enter(page, seeded, 'gm');
  const nav = page.getByRole('navigation', { name: 'Spielleitung' });
  await expect(
    nav.getByRole('link', { name: 'Tickets', exact: true }),
  ).toBeVisible();
  await fileTicket(page, seeded, 'Erste Frage');
  await fileTicket(page, seeded, 'Zweite Frage');
  await enter(page, seeded, 'gm');
  await expect(nav.getByRole('link', { name: 'Tickets (2)' })).toBeVisible();
});

test('GM und Spieler schreiben im Ticket hin und her, die Antwort kommt im Funk', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  await fileTicket(page, seeded, 'Mir fehlen 300 Adamant');
  let ticket = await openTicket(page, seeded, 'Mir fehlen 300 Adamant');
  const answer = ticket.getByRole('form', { name: 'Antworten' });
  await answer.getByLabel('Text').fill('Wir prüfen das, welche Welt?');
  await answer.getByRole('button', { name: 'Senden' }).click();
  await expect(ticket.getByRole('region', { name: 'Verlauf' })).toContainText(
    'Wir prüfen das, welche Welt?',
  );
  await expect(ticket).toContainText('beantwortet');

  await enter(page, seeded, 'spieler');
  await openRadio(page, /Spielleitung/);
  await expect(page.getByText('Wir prüfen das, welche Welt?')).toBeVisible();
  await openWindow(page, 'ticket');
  const own = page.locator('[data-window="ticket"]');
  await own.getByRole('button', { name: /Mir fehlen 300 Adamant/ }).click();
  await expect(own).toContainText('Wir prüfen das, welche Welt?');
  await expect(own.getByText('Mara')).toHaveCount(0);
  const reply = own.getByRole('form', { name: 'Antworten' });
  await reply.getByLabel('Text').fill('Die Hauptwelt');
  // The answer must be stored before the next login takes the session.
  const stored = page.waitForResponse((answer) =>
    answer.url().endsWith('/antworten'),
  );
  await reply.getByRole('button', { name: 'Senden' }).click();
  expect((await stored).ok()).toBe(true);
  await expect(own).toContainText('Die Hauptwelt');

  ticket = await openTicket(page, seeded, 'Mir fehlen 300 Adamant');
  await expect(ticket.getByRole('region', { name: 'Verlauf' })).toContainText(
    'Die Hauptwelt',
  );
  await expect(ticket).toContainText('offen');
  await ticket.getByRole('button', { name: 'Schließen' }).click();
  await expect(ticket).toContainText('geschlossen');
  await expect(ticket.getByRole('form', { name: 'Antworten' })).toHaveCount(0);
});

test('Aus dem Ticket springt der GM in die Spieleransicht', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  await fileTicket(page, seeded, 'Die Karte zeigt nichts');
  const ticket = await openTicket(page, seeded, 'Die Karte zeigt nichts');
  await ticket.getByRole('button', { name: 'Spieleransicht' }).click();
  await expect(page.getByText('Ansicht als Lea')).toBeVisible();
});

test('Der Admin pflegt die Kategorien, eine abgeschaltete wird nicht angeboten', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/tickets');
  const list = page.getByRole('table', { name: 'Kategorien' });
  for (const name of [
    'Fehler',
    'Hänge fest',
    'Spieler melden',
    'Frage',
    'Sonstiges',
  ]) {
    await expect(
      list.getByRole('row', { name: new RegExp(name) }),
    ).toBeVisible();
  }
  // The categories are global: the test works on categories of its own, so
  // tests beside it keep the start list.
  const own = Date.now().toString(36);
  const add = page.getByRole('form', { name: 'Kategorie anlegen' });
  for (const name of [`Zahlung ${own}`, `Lob ${own}`, `Alt ${own}`]) {
    await add.getByLabel('Name').fill(name);
    await add.getByRole('button', { name: 'Anlegen' }).click();
    await expect(list.getByRole('row', { name })).toBeVisible();
  }
  const praise = list.getByRole('row', { name: `Lob ${own}` });
  await praise.getByLabel('Name').fill(`Lob ${own} zum Spiel`);
  const saved = page.waitForResponse(
    (answer) =>
      answer.url().includes('/admin/tickets/') &&
      answer.request().method() === 'POST',
  );
  await praise.getByRole('button', { name: 'Umbenennen' }).click();
  await saved;
  await page.reload();
  await expect(
    list.getByRole('row', { name: `Lob ${own} zum Spiel` }),
  ).toBeVisible();
  const old = list.getByRole('row', { name: `Alt ${own}` });
  await old.getByRole('button', { name: 'Abschalten' }).click();
  await expect(old).toContainText('aus');

  await enter(page, seeded, 'spieler');
  await openWindow(page, 'ticket');
  const choice = page.locator('[data-window="ticket"]').getByLabel('Kategorie');
  await expect(
    choice.locator('option', { hasText: `Zahlung ${own}` }),
  ).toHaveCount(1);
  await expect(
    choice.locator('option', { hasText: `Lob ${own} zum Spiel` }),
  ).toHaveCount(1);
  await expect(choice.locator('option', { hasText: `Alt ${own}` })).toHaveCount(
    0,
  );
  await fileTicket(page, seeded, 'Doppelt bezahlt', `Zahlung ${own}`);
  const ticket = await openTicket(page, seeded, 'Doppelt bezahlt');
  await expect(ticket).toContainText(`Zahlung ${own}`);

  await enter(page, seeded, 'admin');
  await page.goto('/admin/protokoll');
  await expect(
    page.getByRole('row', { name: /ticket\.category/ }).first(),
  ).toBeVisible();
});

test('Melden, Antworten und Schließen stehen im Protokoll', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  await fileTicket(page, seeded, 'Bitte prüfen');
  const ticket = await openTicket(page, seeded, 'Bitte prüfen');
  const answer = ticket.getByRole('form', { name: 'Antworten' });
  await answer.getByLabel('Text').fill('Erledigt');
  await answer.getByRole('button', { name: 'Senden' }).click();
  await ticket.getByRole('button', { name: 'Schließen' }).click();
  await expect(ticket).toContainText('geschlossen');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/protokoll');
  await expect(
    page.getByRole('row', { name: /ticket\.open/ }).first(),
  ).toContainText('Bitte prüfen');
  await expect(
    page.getByRole('row', { name: /gm\.ticket\.answer/ }).first(),
  ).toContainText('Erledigt');
  await expect(
    page.getByRole('row', { name: /gm\.ticket\.close/ }).first(),
  ).toBeVisible();
});

test('Spieler kommen nicht an die Ticketliste, ein GM meldet keine Tickets', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spielleitung');
  await enter(page, seeded, 'spieler');
  expect((await page.request.get('/gm/tickets')).status()).toBe(403);
  expect(
    (await page.request.get('/admin/tickets')).status(),
  ).toBeGreaterThanOrEqual(400);
  // A browser marks its own requests; without the mark the framework's
  // protection against forged requests refuses before the handler.
  const browser = { 'Sec-Fetch-Site': 'same-origin' };
  const empty = await page.request.post('/tickets', {
    data: { category: 1, text: '' },
    headers: browser,
  });
  expect(empty.status()).toBe(422);
  await enter(page, seeded, 'gm');
  const join = await page.request.post('/tickets', {
    data: { category: 1, text: 'GM meldet' },
    headers: browser,
  });
  expect(join.status()).toBe(403);
});
