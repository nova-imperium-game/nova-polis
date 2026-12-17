// Asteroid belts, part 2 (§12, E/v3-first-hours/9, E/v3-politics/6;
// okf/features/monuments.md): a belt is a target `gurtel:<g:s>` beside its
// star; a realm with a world and a Bergungsschiff in the system claims it in
// the window `auswahl` („Gürtel beanspruchen“, data-n `guertel`, data-a the
// system), and from then on the belt yields Adamant to its world. Another
// realm that knows the system reads who holds it and cannot claim it.
//
// The scenario `szenario-guertel` (server/src/game/seeds/belts.rs): Lea on
// seat 1 with her capital Aurelia (handle `aur`, no Adamant drill) in a
// system with a free asteroid belt that is already open, a fleet with a
// Bergungsschiff at Aurelia, and a second realm „Kaltmark“ (login
// `kaltmark`) that knows the system.
import { expect, test, type Page } from '@playwright/test';
import { enter, seed } from './support';
import { fliege, karte, triff } from './karte';

/** The system `<g>:<s>` of the player's capital. */
async function heimatsystem(page: Page): Promise<string> {
  const home = (await karte(page).getAttribute('data-heim'))!;
  return home.split(':').slice(0, 2).join(':');
}

/** Flies to the belt of `system` and opens its card in `auswahl`. */
async function oeffneGuertel(page: Page, system: string) {
  const key = `gurtel:${system}`;
  await fliege(page, key, 'system');
  await triff(page, key);
  const card = page.locator('[data-window="auswahl"]');
  await expect(card).toContainText('Asteroidengürtel');
  return card;
}

/** The Adamant in store on Aurelia, read in its window. */
async function adamantAufAurelia(page: Page): Promise<number> {
  await page.getByRole('button', { name: 'Menü' }).click();
  await page.locator('[data-n="p6wgo"][data-a="aur:bauen"]').click();
  await page
    .locator('[data-window="world:aur:bauen"]')
    .getByRole('button', { name: 'Überblick' })
    .click();
  const window = page.locator('[data-window="world:aur:ueber"]');
  await expect(window).toContainText(/Adamant [\d.]+ \//);
  const text = (await window.textContent()) ?? '';
  const found = /Adamant ([\d.]+) \//.exec(text);
  expect(found, `Adamant auf Aurelia in: ${text}`).toBeTruthy();
  return Number(found![1]!.replaceAll('.', ''));
}

test('Lea nimmt mit dem Bergungsschiff einen Asteroidengürtel und bekommt Adamant', async ({
  browser,
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-guertel');
  await enter(page, seeded, 'spieler');
  const system = await heimatsystem(page);
  const card = await oeffneGuertel(page, system);
  await expect(card).toContainText('Frei');
  const claim = card.locator(`[data-n="guertel"][data-a="${system}"]`);
  await expect(claim).toHaveText('Gürtel beanspruchen');
  await expect(claim).toBeEnabled();
  await claim.click();
  await expect(card).toContainText('Vergeben an Lea');
  await expect(claim).toBeDisabled();

  const before = await adamantAufAurelia(page);
  const admin = await (await browser.newContext()).newPage();
  await enter(admin, seeded, 'admin');
  await admin.goto('/admin/uhr');
  await admin.getByLabel('Vorspulen um').fill('1h');
  await admin.getByRole('button', { name: 'Vorspulen' }).click();
  await expect
    .poll(
      async () => {
        await page.reload();
        return adamantAufAurelia(page);
      },
      {
        message: 'der Gürtel bringt Adamant nach Aurelia',
      },
    )
    .toBeGreaterThan(before);
});

test('Ein zweites Reich sieht den vergebenen Gürtel und kann ihn nicht nehmen', async ({
  browser,
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-guertel');
  await enter(page, seeded, 'spieler');
  const system = await heimatsystem(page);
  const lea = await oeffneGuertel(page, system);
  await lea.locator(`[data-n="guertel"][data-a="${system}"]`).click();
  await expect(lea).toContainText('Vergeben an Lea');

  const rival = await (await browser.newContext()).newPage();
  await enter(rival, seeded, 'kaltmark');
  const card = await oeffneGuertel(rival, system);
  await expect(card).toContainText('Vergeben an Lea');
  await expect(card).not.toContainText('Frei');
  const claim = card.locator(`[data-n="guertel"][data-a="${system}"]`);
  await expect(claim).toHaveText('Gürtel beanspruchen');
  await expect(claim).toBeDisabled();
});
