// Kommunikation opens the space flight and then the guild (first hours,
// okf/features/v3-first-hours.md section 1, E/v3-first-hours/3): a new realm
// that knows neither Kommunikation 1 nor 3 sees in the window „gilde“ that a
// guild needs Kommunikation 3 and cannot found one, and the Kommandozentrale
// names Kommunikation 1 as the next good step. Written red first
// (okf/architecture/testing.md).
//
// The situation `kommunikation-gesperrt` is a scenario of
// server/seeds/research.json (seeded as `szenario-kommunikation-gesperrt`):
// the capital of the study alone (`eine-welt` of server/seeds/universe.json,
// so the realm stands before the stage „Kolonien“) with Astronomie 1 and no
// research done.
import { expect, test } from '@playwright/test';
import { enter, openWindow, seed } from './support';

test('Ohne Kommunikation 3 gründet ein neues Reich keine Gilde, die Kommandozentrale nennt Kommunikation 1', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-kommunikation-gesperrt');
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'gilde');
  const guild = page.locator('[data-window="gilde"]');
  await expect(guild).toContainText('Kommunikation 3');
  await expect(
    guild.getByRole('button', { name: 'Gilde gründen' }),
  ).toBeDisabled();
  await openWindow(page, 'cmd');
  await expect(page.locator('[data-window="cmd"]')).toContainText(
    'Erforsche Kommunikation 1',
  );
});
