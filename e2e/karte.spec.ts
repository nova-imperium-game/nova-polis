// The map of the game (A2, okf/architecture/map.md): React and WebGL,
// seamless zoom from the universe down to the worlds, a hand camera, a hit
// test of its own and stable handles for the tests. Rule D26: a field of a
// map is at least 24 px, on touch 44 px.
import { expect, test, type Page } from '@playwright/test';
import { enter, seed } from './support';
import { fliege, karte, punkt, ruhe, triff, ziel } from './karte';

async function spielen(page: Page, request: Parameters<typeof seed>[0]) {
  const seeded = await seed(request, 'laufende-runde');
  await enter(page, seeded, 'spieler');
  await ruhe(page);
}

async function zoom(page: Page): Promise<number> {
  return Number(await karte(page).getAttribute('data-zoom'));
}

test('Die Karte zeigt das Universum mit WebGL und nennt ihre Ziele', async ({
  page,
  request,
}) => {
  await spielen(page, request);
  await expect(karte(page)).toHaveAttribute('data-renderer', 'webgl2');
  await expect(karte(page).locator('canvas').first()).toBeVisible();
  await expect(ziel(page, 'gal:1')).toBeAttached();
  await expect(page.locator('[data-ziel^="planet:"]')).toHaveCount(0);
});

test('Die Karte zoomt nahtlos vom Universum bis zu den Welten', async ({
  page,
  request,
}) => {
  await spielen(page, request);
  // the own system: only a known system shows its worlds
  const home = (await karte(page).getAttribute('data-heim'))!;
  const system = home.split(':').slice(0, 2).join(':');
  await fliege(page, `sys:${system}`, 'galaxie');
  const centre = await punkt(page, `sys:${system}`);
  await page.mouse.move(centre.x, centre.y);
  const start = await zoom(page);
  // One notch of the wheel: the zoom grows frame by frame, never in a jump.
  const frames = page.evaluate(
    () =>
      new Promise<number[]>((resolve) => {
        const element = document.querySelector('[data-karte]')!;
        const seen: number[] = [];
        const frame = () => {
          seen.push(Number(element.getAttribute('data-zoom')));
          if (seen.length < 40) requestAnimationFrame(frame);
          else resolve(seen);
        };
        requestAnimationFrame(frame);
      }),
  );
  await page.mouse.wheel(0, -100);
  const seen = await frames;
  const steps = seen.slice(1).map((value, index) => value / seen[index]!);
  expect(Math.max(...seen)).toBeGreaterThan(start);
  expect(Math.min(...steps), 'der Zoom läuft nie zurück').toBeGreaterThan(
    0.999,
  );
  expect(Math.max(...steps), 'kein Sprung zwischen zwei Bildern').toBeLessThan(
    1.15,
  );
  // Further in, the worlds of the system appear under the pointer.
  for (let notch = 0; notch < 60; notch++) {
    if ((await page.locator(`[data-ziel^="planet:${system}:"]`).count()) > 0)
      break;
    await page.mouse.wheel(0, -100);
    await page.waitForTimeout(50);
  }
  await ruhe(page);
  await expect(
    page.locator(`[data-ziel^="planet:${system}:"]`).first(),
  ).toBeAttached();
  await expect(ziel(page, 'gal:1')).toHaveCount(0);
});

test('Handkamera: Ziehen verschiebt die Karte und wählt nichts', async ({
  page,
  request,
}) => {
  await spielen(page, request);
  const before = await punkt(page, 'gal:1');
  const box = (await karte(page).boundingBox())!;
  const fromX = box.x + box.width / 2;
  const fromY = box.y + box.height / 2;
  await page.mouse.move(fromX, fromY);
  await page.mouse.down();
  await page.mouse.move(fromX + 150, fromY + 80, { steps: 10 });
  // held still before letting go: the map does not glide on
  await page.waitForTimeout(150);
  await page.mouse.up();
  await ruhe(page);
  const after = await punkt(page, 'gal:1');
  expect(after.x - before.x).toBeGreaterThan(145);
  expect(after.y - before.y).toBeGreaterThan(75);
  await expect(page.locator('[data-window="auswahl"]')).toHaveCount(0);
});

test('Ein Klick auf ein System öffnet seine Auswahl', async ({
  page,
  request,
}) => {
  await spielen(page, request);
  await fliege(page, 'sys:1:5', 'galaxie');
  await triff(page, 'sys:1:5');
  await expect(karte(page)).toHaveAttribute('data-auswahl', 'sys:1:5');
  await expect(page.locator('[data-window="auswahl"]')).toContainText('1:5');
});

test('Ein Klick ins Leere wählt nichts', async ({ page, request }) => {
  await spielen(page, request);
  const box = (await karte(page).boundingBox())!;
  await page.mouse.click(box.x + 3, box.y + 3);
  await expect(karte(page)).toHaveAttribute('data-auswahl', '');
  await expect(page.locator('[data-window="auswahl"]')).toHaveCount(0);
});

test('D26: jedes Kartenfeld ist mindestens 24 px groß und so weit trifft der Klick', async ({
  page,
  request,
}) => {
  await spielen(page, request);
  await fliege(page, 'sys:1:5', 'galaxie');
  for (const box of await page
    .locator('[data-ziel]')
    .evaluateAll((nodes) =>
      nodes.map((node) => node.getBoundingClientRect()),
    )) {
    expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(23.5);
  }
  const centre = await punkt(page, 'sys:1:5');
  await page.mouse.click(centre.x + 11, centre.y);
  await expect(karte(page)).toHaveAttribute('data-auswahl', 'sys:1:5');
});

test('Tastatur: ein Ziel der Karte lässt sich ohne Maus wählen', async ({
  page,
  request,
}) => {
  await spielen(page, request);
  await ziel(page, 'gal:1').focus();
  await page.keyboard.press('Enter');
  await expect(karte(page)).toHaveAttribute('data-auswahl', 'gal:1');
  await expect(page.locator('[data-window="auswahl"]')).toBeVisible();
});

test('„Heimat“ fliegt zur eigenen Welt', async ({ page, request }) => {
  await spielen(page, request);
  await page.locator('[data-karte-heim]').click();
  await expect(karte(page)).toHaveAttribute('data-ruht', 'false');
  await ruhe(page);
  const home = page.locator('[data-ziel^="planet:"][data-eigen="true"]');
  await expect(home).toHaveCount(1);
  const box = (await karte(page).boundingBox())!;
  const x = Number(await home.getAttribute('data-x'));
  const y = Number(await home.getAttribute('data-y'));
  expect(Math.abs(x - (box.x + box.width / 2))).toBeLessThan(4);
  expect(Math.abs(y - (box.y + box.height / 2))).toBeLessThan(4);
});

// A5/Q-05/L-15: every view has one main object of the player's importance,
// named on the map as `data-hauptobjekt="<art>:<id>"`.
async function heimat(page: Page): Promise<string> {
  const home = await karte(page).getAttribute('data-heim');
  expect(home, 'die eigene Welt').toBeTruthy();
  return home!;
}

test('Hauptobjekt: das Universum zeigt eine Galaxie, „Heimat“ die eigene Welt', async ({
  page,
  request,
}) => {
  await spielen(page, request);
  const home = await heimat(page);
  // the universe: the galaxy holding the centre, never a mark of an area
  await expect(karte(page)).toHaveAttribute('data-hauptobjekt', /^gal:/);
  const whole = (await karte(page).getAttribute('data-hauptobjekt'))!;
  await expect(
    ziel(page, whole),
    'das Hauptobjekt ist ein Ziel',
  ).toBeAttached();
  await page.locator('[data-karte-heim]').click();
  await expect(karte(page)).toHaveAttribute('data-ruht', 'false');
  await ruhe(page);
  await expect(karte(page)).toHaveAttribute(
    'data-hauptobjekt',
    `planet:${home}`,
  );
});

test('Hauptobjekt: in einer Nachbargalaxie ist es ein Ziel dieser Galaxie', async ({
  page,
  request,
}) => {
  await spielen(page, request);
  const own = (await heimat(page)).split(':')[0];
  const neighbour = own === '1' ? '2' : '1';
  await fliege(page, `gal:${neighbour}`, 'galaxie');
  await expect(karte(page)).toHaveAttribute(
    'data-hauptobjekt',
    new RegExp(
      `^(gal:${neighbour}|sys:${neighbour}:\\d+|planet:${neighbour}:\\d+:\\d+)$`,
    ),
  );
  const main = (await karte(page).getAttribute('data-hauptobjekt'))!;
  await expect(ziel(page, main), 'das Hauptobjekt ist ein Ziel').toBeAttached();
});

test.describe('am Handy', () => {
  test.use({
    hasTouch: true,
    isMobile: true,
    viewport: { width: 390, height: 844 },
  });

  test('D26: jedes Kartenfeld ist mindestens 44 px groß und so weit trifft der Finger', async ({
    page,
    request,
  }) => {
    await spielen(page, request);
    // The band may show a first step for a new realm above the map; the
    // finger can only tap what is on screen.
    await karte(page).scrollIntoViewIfNeeded();
    await fliege(page, 'sys:1:5', 'galaxie');
    for (const box of await page
      .locator('[data-ziel]')
      .evaluateAll((nodes) =>
        nodes.map((node) => node.getBoundingClientRect()),
      )) {
      expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(43.5);
    }
    const centre = await punkt(page, 'sys:1:5');
    await page.touchscreen.tap(centre.x + 21, centre.y);
    await expect(karte(page)).toHaveAttribute('data-auswahl', 'sys:1:5');
  });
});

// #386 (study §27): a click on a thing of the map offers what can happen
// there, the usual action first; a right click shows the same rows as a menu
// at the pointer with the digits 1 to 9; a long press does the same on touch.

/** The card „Was kann ich hier tun?“ of the window `auswahl`. */
function aktionen(page: Page) {
  return page.locator('[data-window="auswahl"] [data-aktionen]');
}

function kartenmenue(page: Page) {
  return page.locator('[data-kartenmenue]');
}

/** A system in the fog of the seed: the intel part offers „Erkunden“. */
const FREMD = 'sys:1:5';

/** Adds a locked action and one with a detail line to every view of
 * `auswahl`, as a part would give them (no part of a seed locks one yet). */
async function mitSperre(page: Page) {
  await page.route('**/fenster/auswahl?*', async (route) => {
    const response = await route.fetch();
    const view = (await response.json()) as { actions?: unknown[] };
    view.actions = [
      ...(view.actions ?? []),
      {
        n: 'open',
        a: 'astro',
        label: 'Astronomie öffnen',
        detail: 'Stufe 3 zeigt die Besitzer',
        main: false,
      },
      {
        n: 'spy',
        a: '1:5:1',
        label: 'Ausspähen',
        lock: 'Erst das System erkunden',
        main: false,
      },
    ];
    await route.fulfill({ response, json: view });
  });
}

/** Records whether the last `contextmenu` on the page was prevented. */
async function horcheKontextmenue(page: Page) {
  await page.evaluate(() => {
    const record = window as unknown as { kontext?: boolean[] };
    record.kontext = [];
    window.addEventListener('contextmenu', (event) =>
      record.kontext!.push(event.defaultPrevented),
    );
  });
}

async function kontextVerhindert(page: Page): Promise<boolean[]> {
  return page.evaluate(
    () => (window as unknown as { kontext: boolean[] }).kontext,
  );
}

async function rechtsklick(page: Page, key: string) {
  const centre = await punkt(page, key);
  await page.mouse.click(centre.x, centre.y, { button: 'right' });
  return centre;
}

test('Was kann ich hier tun: ein Klick zeigt die Aktionen, die übliche zuerst und hervorgehoben', async ({
  page,
  request,
}) => {
  await spielen(page, request);
  await fliege(page, FREMD, 'galaxie');
  await triff(page, FREMD);
  const fenster = page.locator('[data-window="auswahl"]');
  await expect(
    fenster.getByRole('heading', { name: 'Was kann ich hier tun?' }),
  ).toBeVisible();
  const knoepfe = aktionen(page).locator('button');
  await expect(knoepfe.first()).toHaveAttribute('data-n', 'sysscout');
  await expect(knoepfe.first()).toHaveAttribute('data-a', '1:5');
  await expect(knoepfe.first()).toContainText('Erkunden');
  await expect(knoepfe.first()).toHaveAttribute('data-haupt', 'true');
  await expect(fenster.locator('[data-haupt="true"]')).toHaveCount(1);
  // D9: the actions are drawn once, in the card, not again in the parts
  await expect(fenster.locator('[data-n]')).toHaveCount(await knoepfe.count());
});

test('Was kann ich hier tun: eine gesperrte Aktion bleibt sichtbar, grau und mit Grund', async ({
  page,
  request,
}) => {
  await mitSperre(page);
  await spielen(page, request);
  await fliege(page, FREMD, 'galaxie');
  await triff(page, FREMD);
  const gesperrt = aktionen(page).locator('button[data-n="spy"]');
  await expect(gesperrt).toBeDisabled();
  await expect(gesperrt).toHaveAttribute('aria-disabled', 'true');
  await expect(gesperrt).not.toHaveAttribute('data-haupt', 'true');
  await expect(aktionen(page).locator('[data-grund]')).toContainText(
    'Erst das System erkunden',
  );
  // each row says cost, duration or effect in a second line
  await expect(
    aktionen(page).locator('button[data-n="open"][data-a="astro"]'),
  ).toContainText('Stufe 3 zeigt die Besitzer');
  await expect(
    page.locator('[data-window="auswahl"] [data-haupt="true"]'),
  ).toHaveCount(1);
});

test('Was kann ich hier tun: ohne Aktion steht, dass es nichts zu tun gibt', async ({
  page,
  request,
}) => {
  await spielen(page, request);
  // a galaxy: no system has a part for it (its centre is drawn over by a
  // system, so it is picked as in the keyboard test)
  await ziel(page, 'gal:1').focus();
  await page.keyboard.press('Enter');
  await expect(karte(page)).toHaveAttribute('data-auswahl', 'gal:1');
  await expect(
    page.locator('[data-window="auswahl"] [data-keine-aktion]'),
  ).toHaveText('Hier gibt es nichts zu tun.');
  await expect(aktionen(page).locator('button')).toHaveCount(0);
});

test('Rechtsklick: Schnellaktionen am Zeiger mit denselben Zeilen und Ziffern', async ({
  page,
  request,
}) => {
  await spielen(page, request);
  await fliege(page, FREMD, 'galaxie');
  await horcheKontextmenue(page);
  const centre = await rechtsklick(page, FREMD);
  expect(await kontextVerhindert(page), 'kein Menü des Browsers').toEqual([
    true,
  ]);
  // the right click selects like a left click
  await expect(karte(page)).toHaveAttribute('data-auswahl', FREMD);
  await expect(page.locator('[data-window="auswahl"]')).toBeVisible();
  const menue = kartenmenue(page);
  await expect(menue).toBeVisible();
  await expect(menue).toHaveAttribute('role', 'menu');
  expect(
    Math.abs(Number(await menue.getAttribute('data-x')) - centre.x),
  ).toBeLessThan(2);
  expect(
    Math.abs(Number(await menue.getAttribute('data-y')) - centre.y),
  ).toBeLessThan(2);
  const zeilen = menue.getByRole('menuitem');
  const imFenster = aktionen(page).locator('button');
  await expect(imFenster.first()).toBeVisible();
  const fenster = await imFenster.evaluateAll((nodes) =>
    nodes.map(
      (node) => `${node.getAttribute('data-n')} ${node.getAttribute('data-a')}`,
    ),
  );
  const menueZeilen = await zeilen.evaluateAll((nodes) =>
    nodes.map(
      (node) => `${node.getAttribute('data-n')} ${node.getAttribute('data-a')}`,
    ),
  );
  expect(menueZeilen).toEqual(fenster);
  await expect(zeilen.first()).toHaveText(/^1 Erkunden/);
});

test('Rechtsklick: eine Ziffer führt die Aktion aus, Escape schließt das Menü', async ({
  page,
  request,
}) => {
  await spielen(page, request);
  await fliege(page, FREMD, 'galaxie');
  await rechtsklick(page, FREMD);
  await expect(kartenmenue(page)).toBeVisible();
  const gesendet = page.waitForRequest(
    (sent) =>
      sent.method() === 'POST' && new URL(sent.url()).pathname === '/handeln',
  );
  await page.keyboard.press('1');
  expect((await gesendet).postDataJSON()).toMatchObject({
    window: 'auswahl',
    name: 'sysscout',
    argument: '1:5',
  });
  // again, then Escape: the menu closes and the map has the focus
  await rechtsklick(page, FREMD);
  await expect(kartenmenue(page)).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(kartenmenue(page)).toHaveCount(0);
  await expect(karte(page)).toBeFocused();
  // a click elsewhere closes it too
  await rechtsklick(page, FREMD);
  await expect(kartenmenue(page)).toBeVisible();
  await page.mouse.click(2, 2);
  await expect(kartenmenue(page)).toHaveCount(0);
});

test('Rechtsklick: eine gesperrte Schnellaktion tut nichts', async ({
  page,
  request,
}) => {
  await mitSperre(page);
  await spielen(page, request);
  await fliege(page, FREMD, 'galaxie');
  await rechtsklick(page, FREMD);
  const gesperrt = kartenmenue(page).locator('[role="menuitem"][data-n="spy"]');
  await expect(gesperrt).toHaveAttribute('aria-disabled', 'true');
  await expect(gesperrt).toContainText('Erst das System erkunden');
  const ziffer = (await gesperrt.textContent())!.trim().charAt(0);
  expect(ziffer).toMatch(/[1-9]/);
  const gesendet: string[] = [];
  page.on('request', (sent) => {
    if (sent.method() === 'POST' && new URL(sent.url()).pathname === '/handeln')
      gesendet.push(sent.postData() ?? '');
  });
  await page.keyboard.press(ziffer);
  await gesperrt.click({ force: true });
  await page.waitForTimeout(500);
  expect(gesendet).toEqual([]);
});

test('Rechtsklick ins Leere zeigt kein Menü', async ({ page, request }) => {
  await spielen(page, request);
  await horcheKontextmenue(page);
  const box = (await karte(page).boundingBox())!;
  await page.mouse.click(box.x + 3, box.y + 3, { button: 'right' });
  expect(await kontextVerhindert(page), 'kein Menü des Browsers').toEqual([
    true,
  ]);
  await page.waitForTimeout(300);
  await expect(kartenmenue(page)).toHaveCount(0);
  await expect(page.locator('[data-window="auswahl"]')).toHaveCount(0);
});

test.describe('lange gedrückt', () => {
  test.use({
    hasTouch: true,
    isMobile: true,
    viewport: { width: 390, height: 844 },
  });

  /** Holds a finger on the screen longer than `map.long_press_ms` (500). */
  async function halte(
    page: Page,
    x: number,
    y: number,
    mitten?: () => Promise<void>,
  ) {
    const cdp = await page.context().newCDPSession(page);
    await cdp.send('Input.dispatchTouchEvent', {
      type: 'touchStart',
      touchPoints: [{ x, y }],
    });
    await page.waitForTimeout(800);
    if (mitten) await mitten();
    await cdp.send('Input.dispatchTouchEvent', {
      type: 'touchEnd',
      touchPoints: [],
    });
  }

  test('Langes Drücken öffnet die Schnellaktionen und wählt beim Loslassen nicht noch einmal', async ({
    page,
    request,
  }) => {
    await spielen(page, request);
    await karte(page).scrollIntoViewIfNeeded();
    await fliege(page, FREMD, 'galaxie');
    let centre = await punkt(page, FREMD);
    await halte(page, centre.x, centre.y, async () => {
      // still held: the menu is open and the target selected
      await expect(kartenmenue(page)).toBeVisible();
      await expect(karte(page)).toHaveAttribute('data-auswahl', FREMD);
      await expect(page.locator('[data-window="auswahl"]')).toBeVisible();
    });
    await expect(kartenmenue(page)).toBeVisible();
    await expect(kartenmenue(page).getByRole('menuitem').first()).toHaveText(
      /^1 Erkunden/,
    );
    await page.keyboard.press('Escape');
    await expect(kartenmenue(page)).toHaveCount(0);
    // the window is closed while the finger still lies: lifting it must
    // not select the target again (that would open the window anew)
    centre = await punkt(page, FREMD);
    await halte(page, centre.x, centre.y, async () => {
      await expect(kartenmenue(page)).toBeVisible();
      await page
        .locator('[data-window="auswahl"] [aria-label="Schließen"]')
        .evaluate((button) => (button as HTMLButtonElement).click());
      await expect(page.locator('[data-window="auswahl"]')).toHaveCount(0);
    });
    await page.waitForTimeout(300);
    await expect(page.locator('[data-window="auswahl"]')).toHaveCount(0);
  });
});
