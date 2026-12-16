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
  await expect(entry).toContainText('admin');
});

test('Das Protokoll zeigt die Aktionen eines Spielers', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'spieler-hat-gehandelt');
  await enter(page, seeded, 'admin');
  await page.goto('/admin/protokoll');
  await page.getByLabel('Spieler').fill('Lea');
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
