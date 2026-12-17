// Kat/L-10 „Mehrfachkonten und Absprachen“, part 1 (issue #13): the admin
// tab „Mehrfachkonten“ lists the open cases of the detection with the
// accounts, first and last time, how often and the contacts; „Erledigt“
// closes a case. The seed `mehrfachkonten-fall` has the detection switched
// on and one open case of Lea and Tom (one address, Lea took an offer of Tom).
import { expect, test } from '@playwright/test';
import { enter, seed } from './support';

test('Der Admin sieht einen Fall von Mehrfachkonten und schließt ihn', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'mehrfachkonten-fall');
  await enter(page, seeded, 'admin');
  await page.goto('/admin');
  await page
    .getByRole('navigation', { name: 'Verwaltung' })
    .getByRole('link', { name: 'Mehrfachkonten', exact: true })
    .click();
  await expect(page).toHaveURL(/\/admin\/mehrfachkonten$/);
  await expect(
    page.getByRole('heading', { name: 'Mehrfachkonten' }),
  ).toBeVisible();
  await expect(
    page.getByRole('checkbox', { name: 'Erkennung von Mehrfachkonten' }),
  ).toBeChecked();
  const cases = page.getByRole('table', { name: 'Offene Fälle' });
  const row = cases.getByRole('row', { name: /Lea/ });
  await expect(row).toContainText('Tom');
  await expect(row).toContainText('Börsenhandel');
  await expect(row).toContainText('UTC');
  await row.getByRole('button', { name: 'Erledigt' }).click();
  await expect(cases.getByRole('row', { name: /Lea/ })).toHaveCount(0);
  await page.goto('/admin/protokoll?aktion=admin.write');
  await expect(
    page.getByRole('row', { name: /Mehrfachkonten/ }).first(),
  ).toContainText('Erledigt');
});
