// The admin panel (owner, 2026-12-11, #94): every number is configurable,
// also during a running round; everything is logged; player actions and admin
// actions are listed clearly, as in nova-imperium.
import { expect, test } from '@playwright/test';
import { enter, seed } from './support';

test('Admin ändert eine Zahl in der laufenden Runde, sie gilt ab sofort', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/zahlen');
  const row = page.getByRole('row', { name: /Takt der Spieluhr/ });
  await expect(row).toContainText('1000');
  await row.getByRole('spinbutton').fill('500');
  await row.getByRole('button', { name: 'Speichern' }).click();
  await expect(row).toContainText('500');
  await expect(row).toContainText(/gilt ab/);
});

test('Eine Zahl außerhalb ihres Bereichs wird abgelehnt', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/zahlen');
  const row = page.getByRole('row', { name: /Takt der Spieluhr/ });
  await row.getByRole('spinbutton').fill('99');
  await row.getByRole('button', { name: 'Speichern' }).click();
  await expect(row).toContainText('liegt außerhalb von 100 bis 60000');
  await expect(row).toContainText('1000');
});

test('Eine feste Zahl wartet auf die nächste Runde', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/zahlen');
  const row = page.getByRole('row', { name: /Zahl der Ordal-Welten/ });
  await expect(row.getByRole('spinbutton')).toBeDisabled();
  await expect(row).toContainText('nur zwischen zwei Runden');
});

test('Das Protokoll zeigt eine Änderung mit Vorher und Nachher', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'zahl-geaendert');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/protokoll');
  const entry = page.getByRole('row', { name: /clock\.tick_ms/ });
  await expect(entry).toContainText('1000 → 500');
  await expect(entry).toContainText('Admin');
});

test('Das Protokoll zeigt die Aktionen eines Spielers', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spieler-hat-gehandelt');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/protokoll');
  await page.getByLabel('Wer').fill('Lea');
  await page.getByRole('button', { name: 'Anzeigen' }).click();
  await expect(page).toHaveURL(/wer=Lea/);
  await expect(page.getByRole('row', { name: /Beitritt/ })).toBeVisible();
  await expect(page.getByRole('row', { name: /Lea/ }).first()).toBeVisible();
});

test('Jeder Lesezugriff des Admins steht im Protokoll', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/spieler/1');
  await page.goto('/admin/protokoll');
  await expect(
    page.getByRole('row', { name: /admin\.read/ }).first(),
  ).toContainText('Spieler 1');
});

test('Ein Spieler kommt nicht in die Verwaltung', async ({ page, request }) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'spieler');
  const response = await page.goto('/admin/zahlen');
  expect(response?.status()).toBe(403);
});

test('Der Admin lädt einen Spieler per E-Mail ein und sieht den Stand', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/einladungen');
  const address = `mara-${Date.now()}@example.org`;
  await page.getByLabel('Name des Spielers').fill('Mara');
  await page.getByLabel('E-Mail-Adresse').fill(address);
  await page.getByRole('button', { name: 'Einladen' }).click();
  const row = page.getByRole('row', { name: /Mara/ });
  await expect(row).toContainText(address);
  await expect(row).toContainText('Link verschickt');
  await expect(row.getByRole('button', { name: 'Neu senden' })).toBeVisible();
  await page.getByLabel('Name des Spielers').fill('Mara2');
  await page.getByLabel('E-Mail-Adresse').fill(address.toUpperCase());
  await page.getByRole('button', { name: 'Einladen' }).click();
  await expect(page.getByRole('alert')).toContainText(
    'Diese E-Mail-Adresse nutzt schon ein Konto',
  );
});

test('Der Admin öffnet die Selbstregistrierung', async ({ page, request }) => {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/einladungen');
  await expect(
    page.getByText('Selbstregistrierung: nur Einladung'),
  ).toBeVisible();
  await page
    .getByRole('button', { name: 'Selbstregistrierung öffnen' })
    .click();
  await expect(page.getByText('Selbstregistrierung: offen')).toBeVisible();
  await page.getByRole('button', { name: 'Nur noch Einladung' }).click();
  await expect(
    page.getByText('Selbstregistrierung: nur Einladung'),
  ).toBeVisible();
});

// The administration as its own surface (#170): overview, filtered log,
// accounts.
test('Die Übersicht zeigt auf einen Blick, was geschehen ist', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spieler-hat-gehandelt');
  await enter(page, seeded, 'admin');
  await page.goto('/admin');
  await expect(page.getByRole('heading', { name: 'Übersicht' })).toBeVisible();
  const numbers = page.getByRole('region', { name: 'Kennzahlen' });
  await expect(
    numbers.getByRole('link', { name: /Spieler mit Reich/ }),
  ).toContainText('1');
  await expect(
    page.getByRole('table', { name: 'Letzte Spieleraktionen' }),
  ).toContainText('Bau');
  await numbers.getByRole('link', { name: /Spieleraktionen/ }).click();
  await expect(page).toHaveURL(/rolle=spieler/);
  await expect(page.getByRole('row', { name: /Bau/ })).toBeVisible();
});

test('Das Protokoll filtert nach Rolle und lässt sich als CSV laden', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'zahl-geaendert');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/protokoll');
  await page.getByLabel('Rolle').selectOption('admin');
  await page.getByRole('button', { name: 'Anzeigen' }).click();
  await expect(page.getByRole('row', { name: /clock\.tick_ms/ })).toBeVisible();
  await expect(page.getByRole('row', { name: /Beitritt/ })).toHaveCount(0);
  const download = page.waitForEvent('download');
  await page.getByRole('link', { name: 'Als CSV herunterladen' }).click();
  expect((await download).suggestedFilename()).toMatch(
    /^protokoll-runde-\d+\.csv$/,
  );
});

test('Die Konten zeigen Admin und Spieler mit ihrem Stand', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spieler-hat-gehandelt');
  await enter(page, seeded, 'admin');
  await page.goto('/admin');
  await page
    .getByRole('navigation', { name: 'Verwaltung' })
    .getByRole('link', { name: 'Konten', exact: true })
    .click();
  await expect(page).toHaveURL(/\/admin\/konten$/);
  const table = page.getByRole('table', { name: 'Konten der Runde' });
  await expect(table.getByRole('row', { name: /Lea/ })).toContainText(
    'beigetreten',
  );
  await expect(
    table.getByRole('row', { name: /Verwaltung/ }).first(),
  ).toContainText('Admin');
  await page.getByLabel('Konten filtern').fill('Lea');
  await expect(page.getByText('1 von 2')).toBeVisible();
});
