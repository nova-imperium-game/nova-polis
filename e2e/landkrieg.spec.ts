// The ground war (B9; okf/features/ground-war.md, ideas §11, §24, §81, §82):
// one war in three steps in the window „Bodenkrieg“ — prepare (design and
// raise regiments), land, campaign on the hex field — and a battle that is
// carried out by open rules after the player chose a tactic. Written red
// before the system (okf/architecture/testing.md).
import { expect, test, type Page } from '@playwright/test';
import { fliege, ziel } from './karte';
import { enter, openWindow, seed } from './support';

const FIELD = '[data-window^="landkrieg:feld:"]';

async function openField(page: Page): Promise<void> {
  await openWindow(page, 'landkrieg');
  await page
    .locator(
      '[data-window="landkrieg"] [data-n="open"][data-a^="landkrieg:feld:"]',
    )
    .first()
    .click();
  await expect(page.locator(`${FIELD} [data-karte="hex"]`)).toBeVisible();
}

test('Truppen-Baukasten: ein Regiment entwerfen und auf einer Welt ausheben', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-bodenkrieg-baukasten');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'landkrieg');
  const window = page.locator('[data-window="landkrieg"]');
  await window.getByLabel('Name des Entwurfs').fill('Eisenwand');
  await window.getByRole('button', { name: 'Servitor-Läufer' }).click();
  await window.getByRole('button', { name: 'Schwere Panzerung' }).click();
  await expect(window.getByText(/Kosten: [\d.]+ Adamant/)).toBeVisible();
  await window.locator('[data-n="lkentwurf"]').click();
  await expect(window.getByText('Eisenwand', { exact: true })).toBeVisible();
  await window
    .getByRole('button', { name: 'Eisenwand auf Aurelia ausheben' })
    .click();
  await expect(window.getByText('1. Armee', { exact: true })).toBeVisible();
  await expect(window.getByText(/10 Mann/).first()).toBeVisible();
});

test('Landung: eine Armee landet auf einer fremden Welt, das Schlachtfeld öffnet sich', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-bodenkrieg-landung');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'landkrieg');
  const window = page.locator('[data-window="landkrieg"]');
  await expect(window.getByText(/Promethium/).first()).toBeVisible();
  await window.getByRole('button', { name: 'Auf Eisenfall landen' }).click();
  await expect(window.getByText(/Feldzug um Eisenfall/)).toBeVisible();
  await openField(page);
  await expect(
    page
      .locator(FIELD)
      .getByText(/Miliz von Eisenfall/)
      .first(),
  ).toBeVisible();
  await expect(page.locator(FIELD).getByText(/Zug 1/)).toBeVisible();
});

test('Feldzug: Armee wählen, auf ein markiertes Feld ziehen, Schritte werden verbraucht', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-bodenkrieg-feld');
  await enter(page, seeded, 'spieler');
  await openField(page);
  const field = page.locator(FIELD);
  await expect(field.getByText(/noch 3 Schritte/)).toBeVisible();
  await field
    .getByRole('button', { name: /1\. Armee/ })
    .first()
    .click();
  const goal = field.locator('[data-n="lkzug"][data-reach="3"]').first();
  await goal.click();
  await expect(field.getByText(/noch 0 Schritte/)).toBeVisible();
  await expect(
    field.locator('[data-n="lkhaltung"][data-a$="/eil"]'),
  ).toBeDisabled();
});

test('Vor der Schlacht: Kräfte, Gelände, Taktik des Gegners und vier Taktiken mit ihrem Ausgang', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-bodenkrieg-schlacht');
  await enter(page, seeded, 'spieler');
  await openField(page);
  const field = page.locator(FIELD);
  await field
    .getByRole('button', { name: /1\. Armee/ })
    .first()
    .click();
  await field.getByRole('button', { name: /Miliz von Eisenfall/ }).click();
  const battle = page.locator('[data-window^="feldschlacht:"]');
  await expect(battle.getByText('Kräfteverhältnis')).toBeVisible();
  await expect(battle.getByText(/Festung/)).toBeVisible();
  await expect(battle.getByText(/Auspex: Defensiv halten/)).toBeVisible();
  for (const tactic of ['sturm', 'flank', 'defensiv', 'reichw']) {
    await expect(
      battle.locator(`[data-n="lkangriff"][data-a="${tactic}:kein"]`),
    ).toBeEnabled();
  }
  await expect(battle.getByText(/Orbitalschlag/).first()).toBeVisible();
});

test('Die Schlacht trägt sich nach offenen Regeln aus und steht im Feldbericht', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-bodenkrieg-schlacht');
  await enter(page, seeded, 'spieler');
  await openField(page);
  const field = page.locator(FIELD);
  await field
    .getByRole('button', { name: /1\. Armee/ })
    .first()
    .click();
  await field.getByRole('button', { name: /Miliz von Eisenfall/ }).click();
  const battle = page.locator('[data-window^="feldschlacht:"]');
  await battle.locator('[data-n="lkangriff"][data-a="sturm:orbital"]').click();
  await expect(
    battle.getByText(/Sieg des Angreifers|abgeschlagen/),
  ).toBeVisible();
  await openWindow(page, 'landkrieg');
  await expect(
    page
      .locator('[data-window="landkrieg"]')
      .getByText(/greift .* an/)
      .first(),
  ).toBeVisible();
  await page.locator('[data-band-main]').click();
  await page
    .locator('[data-lage-tabs] button', { hasText: 'BERICHTE' })
    .click();
  await expect(page.locator('[data-lage-body]')).toContainText(
    'Schlacht auf Eisenfall',
  );
});

test('Wer die Festung nimmt, hat die Welt', async ({ page, request }) => {
  const seeded = await seed(request, 'szenario-bodenkrieg-festung');
  await enter(page, seeded, 'spieler');
  await openField(page);
  const field = page.locator(FIELD);
  await field
    .getByRole('button', { name: /1\. Armee/ })
    .first()
    .click();
  await field.locator('[data-n="lkzug"][data-terrain="festung"]').click();
  await expect(page.getByText(/Eisenfall gehört dir/)).toBeVisible();
  await openWindow(page, 'welten');
  await expect(page.locator('[data-window="welten"]')).toContainText(
    'Eisenfall',
  );
});

test('Eine Landung auf einer eigenen Welt braucht dich', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-bodenkrieg-angriff');
  await enter(page, seeded, 'spieler');
  await expect(page.locator('[data-band-main]')).toContainText(
    'Landung auf Kestrel',
  );
  await page.locator('[data-lage] [data-n="lgo"]').first().click();
  await expect(page.locator(`${FIELD} [data-karte="hex"]`)).toBeVisible();
});

test('Jede Zahl des Bodenkriegs steht im Admin-Panel, jeder Befehl im Protokoll', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-bodenkrieg-feld');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/zahlen');
  await expect(page.getByText('ground.turn_ms')).toBeVisible();
  await expect(page.getByText('ground.walker_attack')).toBeVisible();
  await page.goto('/admin/protokoll');
  await expect(page.getByText(/landet auf Eisenfall/).first()).toBeVisible();
});

test('Die Front steht auf der Karte, ihre Auswahl führt aufs Schlachtfeld', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-bodenkrieg-feld');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'landkrieg');
  const window = await page
    .locator(
      '[data-window="landkrieg"] [data-n="open"][data-a^="landkrieg:feld:"]',
    )
    .first()
    .getAttribute('data-a');
  const key = `front:${String(window).replace('landkrieg:feld:', '')}:front`;
  await fliege(page, key, 'system');
  const mark = ziel(page, key);
  await expect(mark).toBeAttached();
  await mark.focus();
  await page.keyboard.press('Enter');
  const choice = page.locator('[data-window="auswahl"]');
  await expect(choice).toContainText('Feldzug um Eisenfall');
  await choice.getByRole('button', { name: 'Schlachtfeld öffnen' }).click();
  await expect(page.locator(`${FIELD} [data-karte="hex"]`)).toBeVisible();
});
