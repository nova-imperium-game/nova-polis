// The ledger of a battle and its replay (Gap/A4, issue #433) and the designs
// in battle (E/v3-principles/4, issue #388), at the battle of Kaltmark
// against Gorrim's world Brennstein (1:31:5, server/seeds/fleets.json):
//   * the report of a finished battle opens from the band in its window
//     `schlachtbericht:<g:s:p>:<ended>`; its tab „Verlauf“ steps round by
//     round („Zurück“, „Weiter“: `data-n="open"`,
//     `data-a="schlachtbericht:<g:s:p>:<ended>:verlauf:<round>"`) and shows
//     the state of each round from the ledger;
//   * the window `schlacht:<id>` shows per fleet its designs with the parts
//     that act and what each did in the last round.
// Written red before the ledger (okf/architecture/testing.md). The seed
// `schlachtbuch` (to be built) fights the battle of the study to its end,
// so Lea holds a report with at least three rounds in its ledger; the seed
// `schlacht-befehl` books the last round of the running battle.
import { expect, test, type Locator, type Page } from '@playwright/test';
import { triff } from './karte';
import { enter, seed } from './support';

const PLACE = '1:31:5';
const REPORT = `[data-window^="schlachtbericht:${PLACE}:"]`;
const DEEDS =
  /Letzte Runde: [\d.]+ Schaden, [\d.]+ von Schilden gefangen, [\d.]+ verloren/;

/** The newest window of the report (every tab and step opens its own). */
function report(page: Page): Locator {
  return page.locator(REPORT).last();
}

async function openReport(page: Page): Promise<void> {
  await page.locator('[data-band-main]').click();
  await page
    .locator('[data-lage-tabs] button', { hasText: 'BERICHTE' })
    .click();
  await page
    .locator(`[data-notice^="schlacht:${PLACE}:"] [data-n="lgo"]`)
    .first()
    .click();
  await expect(report(page)).toBeVisible();
}

test('Verlauf: der Bericht einer Schlacht spielt Runde für Runde ab', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-schlachtbuch');
  await enter(page, seeded, 'spieler');
  await openReport(page);
  await expect(report(page).getByText(/Verluste: Angreifer/)).toBeVisible();
  await report(page).locator('[data-n="open"][data-a$=":verlauf"]').click();
  await expect(report(page).getByText(/Runde 1 von \d+/)).toBeVisible();
  await expect(
    report(page).getByRole('button', { name: 'Zurück' }),
  ).toBeDisabled();
  await report(page).locator('[data-n="open"][data-a$=":verlauf:2"]').click();
  await expect(report(page).getByText(/Runde 2 von \d+/)).toBeVisible();
  await expect(
    report(page).getByText(
      /Stand nach Runde 2: Angreifer [\d.]+ Schiffe, Verteidiger [\d.]+ Schiffe/,
    ),
  ).toBeVisible();
  await expect(
    report(page)
      .getByText(
        /[\d.]+ Schaden, [\d.]+ von Schilden gefangen, [\d.]+ verloren/,
      )
      .first(),
  ).toBeVisible();
  await report(page).locator('[data-n="open"][data-a$=":verlauf:3"]').click();
  await expect(report(page).getByText(/Runde 3 von \d+/)).toBeVisible();
  await report(page).locator('[data-n="open"][data-a$=":verlauf:2"]').click();
  await expect(report(page).getByText(/Runde 2 von \d+/)).toBeVisible();
});

test('Schlacht: jede Flotte zeigt ihre Entwürfe mit Teilen und der letzten Runde', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-schlacht-befehl');
  await enter(page, seeded, 'spieler');
  const mark = page.locator('[data-ziel^="battle:"]').first();
  await triff(page, (await mark.getAttribute('data-ziel'))!);
  await page
    .locator('[data-window="auswahl"] [data-n="open"][data-a^="schlacht:"]')
    .click();
  const battle = page.locator('[data-window^="schlacht:"]').last();
  await expect(battle.getByText('ENTWÜRFE')).toBeVisible();
  await expect(
    battle
      .getByText(
        'Kathedralschiff: 2 Lichtlanzen, 1 Raketenwerfer, 1 Flak, 2 Schildgeneratoren',
      )
      .first(),
  ).toBeVisible();
  await expect(
    battle
      .getByText('Fregatte: 2 Blaster, 1 Lichtlanze, 1 Schildgenerator')
      .first(),
  ).toBeVisible();
  await expect(battle.getByText(DEEDS).first()).toBeVisible();
});
