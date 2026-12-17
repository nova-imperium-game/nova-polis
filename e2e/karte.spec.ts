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
