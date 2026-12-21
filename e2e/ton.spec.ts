// The sound of a device per channel (Kat/S-15, issue #218; ideas §10,
// issue #496): three channels Musik, Effekte and Oberfläche in the window
// `konto`, each with its own switch (`data-n="ton"`, `data-a="<code>:1|0"`)
// and its own level (`data-a="<code>:leise|mittel|laut"`), codes `mus`,
// `sfx` and `ui`; all off until the player switches one on; „Alles stumm“
// (`all:0`) switches all off; kept per device (localStorage), so a reload
// keeps them; the interface clicks (Web Audio) on a button press only while
// its channel is on. Written red before the channels.
import { expect, test, type Locator, type Page } from '@playwright/test';
import { enter, openWindow, seed } from './support';

const CODES = ['mus', 'sfx', 'ui'];

function konto(page: Page): Locator {
  return page.locator('[data-window="konto"]');
}

function ton(page: Page, argument: string): Locator {
  return konto(page).locator(`[data-n="ton"][data-a="${argument}"]`);
}

/** Counts the tones the page makes (oscillators started). */
async function countTones(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const counted = window as unknown as { __toene: number };
    counted.__toene = 0;
    const original = AudioContext.prototype.createOscillator;
    AudioContext.prototype.createOscillator = function (this: AudioContext) {
      counted.__toene += 1;
      return original.call(this);
    };
  });
}

async function tones(page: Page): Promise<number> {
  return page.evaluate(
    () => (window as unknown as { __toene: number }).__toene,
  );
}

test('Ton: drei Kanäle, alle aus, Einstellung bleibt nach dem Neuladen', async ({
  page,
  request,
}) => {
  const seeded = await seed(request, 'szenario-ton-leiser');
  await countTones(page);
  await enter(page, seeded, 'spieler');
  await openWindow(page, 'konto');
  for (const title of ['Musik', 'Effekte', 'Oberfläche'])
    await expect(konto(page).getByText(title, { exact: true })).toBeVisible();
  for (const code of CODES) {
    await expect(ton(page, `${code}:0`)).toHaveAttribute(
      'aria-pressed',
      'true',
    );
    await expect(ton(page, `${code}:1`)).toHaveAttribute(
      'aria-pressed',
      'false',
    );
    for (const level of ['leise', 'mittel', 'laut'])
      await expect(ton(page, `${code}:${level}`)).toBeVisible();
  }
  await ton(page, 'sfx:mittel').click();
  expect(await tones(page), 'die Oberfläche ist aus: kein Klick').toBe(0);
  await ton(page, 'ui:1').click();
  await ton(page, 'sfx:leise').click();
  expect(await tones(page), 'die Oberfläche klickt').toBeGreaterThan(0);
  await page.reload();
  await openWindow(page, 'konto');
  await expect(ton(page, 'ui:1')).toHaveAttribute('aria-pressed', 'true');
  await expect(ton(page, 'sfx:leise')).toHaveAttribute('aria-pressed', 'true');
  await expect(ton(page, 'sfx:0')).toHaveAttribute('aria-pressed', 'true');
  await expect(ton(page, 'mus:0')).toHaveAttribute('aria-pressed', 'true');
  await ton(page, 'all:0').click();
  for (const code of CODES)
    await expect(ton(page, `${code}:0`)).toHaveAttribute(
      'aria-pressed',
      'true',
    );
});
