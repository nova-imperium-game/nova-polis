// Login with email and password, the invitation by mail and the second
// factor of admins (issue #169, okf/architecture/accounts.md). The seed
// hands back the links the mails would carry.
import { createHmac } from 'node:crypto';
import { expect, test, type APIRequestContext } from '@playwright/test';

interface Invited {
  links: Record<string, string>;
  emails: Record<string, string>;
}

const PASSWORD = 'lange-genug-und-geheim';

async function invited(request: APIRequestContext): Promise<Invited> {
  const response = await request.post('/api/test/seed', {
    data: { situation: 'einladungen' },
  });
  expect(response.ok(), 'Testdaten „einladungen“').toBe(true);
  return (await response.json()) as Invited;
}

/** RFC 6238 with SHA-1, six digits, steps of 30 s, as authenticator apps. */
function totp(secret: string, seconds = Date.now() / 1000): string {
  const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
  let bits = '';
  for (const sign of secret.replace(/=+$/, '')) {
    bits += alphabet.indexOf(sign).toString(2).padStart(5, '0');
  }
  const bytes = Buffer.from(
    (bits.match(/.{8}/g) ?? []).map((byte) => parseInt(byte, 2)),
  );
  const counter = Buffer.alloc(8);
  counter.writeBigUInt64BE(BigInt(Math.floor(seconds / 30)));
  const mac = createHmac('sha1', bytes).update(counter).digest();
  const offset = mac[mac.length - 1]! & 0xf;
  const value = (mac.readUInt32BE(offset) & 0x7fffffff) % 1_000_000;
  return String(value).padStart(6, '0');
}

test('Ein eingeladener Spieler setzt sein Passwort und meldet sich wieder an', async ({
  page,
  request,
}) => {
  const seeded = await invited(request);
  await page.goto(seeded.links.spieler!);
  await expect(
    page.getByRole('heading', { name: 'Willkommen, Mara' }),
  ).toBeVisible();
  await page.getByLabel('Passwort', { exact: true }).fill(PASSWORD);
  await page.getByLabel('Passwort wiederholen').fill(PASSWORD);
  await page.getByRole('button', { name: 'Passwort setzen' }).click();
  await page.waitForURL((url) => url.pathname === '/');
  await expect(page.getByText('Willkommen, Mara')).toBeVisible();

  await page.context().clearCookies();
  await page.goto('/anmelden');
  await page.getByLabel('E-Mail-Adresse').fill(seeded.emails.spieler!);
  await page
    .getByLabel('Passwort', { exact: true })
    .fill('falsch-falsch-falsch');
  await page.getByRole('button', { name: 'Anmelden' }).click();
  await expect(
    page.getByText('E-Mail-Adresse oder Passwort stimmt nicht'),
  ).toBeVisible();
  await expect(page.getByLabel('Passwort', { exact: true })).toHaveValue('');
  await expect(page.getByRole('button', { name: 'Anmelden' })).toBeEnabled();
  await page.getByLabel('Passwort', { exact: true }).fill(PASSWORD);
  await page.getByRole('button', { name: 'Anmelden' }).click();
  await page.waitForURL((url) => url.pathname === '/');
  await expect(page.getByText('Willkommen, Mara')).toBeVisible();

  await page.goto(seeded.links.spieler!);
  await expect(
    page.getByRole('heading', { name: 'Link ungültig' }),
  ).toBeVisible();
});

test('Ein Admin richtet beim ersten Login den zweiten Faktor ein', async ({
  page,
  request,
}) => {
  const seeded = await invited(request);
  await page.goto(seeded.links.verwalter!);
  await page.getByLabel('Passwort', { exact: true }).fill(PASSWORD);
  await page.getByLabel('Passwort wiederholen').fill(PASSWORD);
  await page.getByRole('button', { name: 'Passwort setzen' }).click();
  await expect(
    page.getByRole('heading', { name: 'Zweiten Faktor einrichten' }),
  ).toBeVisible();
  await expect(
    page.getByRole('img', { name: 'QR-Code für die Authenticator-App' }),
  ).toBeVisible();
  const secret = (await page.getByLabel('Schlüssel').textContent())!.trim();
  await page.getByLabel('Code aus der App').fill(totp(secret));
  await page.getByRole('button', { name: 'Einrichten' }).click();
  await expect(
    page.getByRole('heading', { name: 'Wiederherstellungscodes' }),
  ).toBeVisible();
  await expect(
    page.getByRole('list', { name: 'Codes' }).locator('li'),
  ).toHaveCount(10);
  await page.goto('/admin/einladungen');
  await expect(
    page.getByRole('heading', { name: 'Verwaltung: Einladungen' }),
  ).toBeVisible();
});
