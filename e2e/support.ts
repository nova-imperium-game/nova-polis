// Helpers of the e2e tests. Test data come from the server's test-only seed
// endpoint (not built yet: every test that needs data is red until it is).
import { expect, type APIRequestContext, type Page } from '@playwright/test';

/** What a seed hands back: one login link per seat, the admin's included. */
export interface Seeded {
  logins: Record<string, string>;
}

/** Numbers the admin of a situation has changed, by code (the server knows
 * only the situation; the numbers are test data, not server code). */
const NUMBERS: Record<string, Record<string, number>> = {
  'zahl-geaendert': { 'clock.tick_ms': 500 },
  // The director strikes every day it may and rests two days after a bad
  // event (e2e/regie.spec.ts).
  'szenario-regie-ruhe': {
    'director.steady.chance_per_day': 1000,
    'director.steady.rest_ms': 172_800_000,
  },
};

/** Builds the named situation on the server and returns its logins. */
export async function seed(
  request: APIRequestContext,
  situation: string,
): Promise<Seeded> {
  const response = await request.post('/api/test/seed', {
    data: { situation, numbers: NUMBERS[situation] ?? {} },
  });
  expect(response.ok(), `Testdaten „${situation}“ (POST /api/test/seed)`).toBe(
    true,
  );
  return (await response.json()) as Seeded;
}

/** Opens the game as the given seat of a seed. */
export async function enter(
  page: Page,
  seeded: Seeded,
  seat: string,
): Promise<void> {
  const login = seeded.logins[seat];
  expect(login, `Anmeldung für „${seat}“`).toBeTruthy();
  await page.goto(login!);
}

/** Opens a window by its key from the menu (the contract `data-open` of the study). */
export async function openWindow(page: Page, key: string): Promise<void> {
  await page.getByRole('button', { name: 'Menü' }).click();
  await page.locator(`[data-open="${key}"]`).click();
  await expect(page.locator(`[data-window="${key}"]`)).toBeVisible();
}
