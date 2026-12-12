// Helpers for the map (okf/architecture/map.md). The map is a WebGL canvas;
// its stable handles are the container `[data-karte]` (camera state in
// `data-zoom`, `data-ruht`, `data-auswahl`), one invisible button per target
// on screen `[data-ziel="<art>:<id>"]` (centre in `data-x`/`data-y`, hit area
// as its box) and the event `polis:karte-flug` that flies the camera.
import { expect, type Locator, type Page } from '@playwright/test';

/** The map. */
export function karte(page: Page): Locator {
  return page.locator('[data-karte]');
}

/** The button of one target, by `<art>:<id>` (`sys:1:29`, `planet:1:29:7`). */
export function ziel(page: Page, key: string): Locator {
  return page.locator(`[data-ziel="${key}"]`);
}

/** Waits until the camera stands still. */
export async function ruhe(page: Page): Promise<void> {
  await expect(karte(page)).toHaveAttribute('data-ruht', 'true');
}

/** The centre of a target on screen (page coordinates). */
export async function punkt(
  page: Page,
  key: string,
): Promise<{ x: number; y: number }> {
  const button = ziel(page, key);
  await expect(button, `Ziel ${key} auf der Karte`).toBeAttached();
  return {
    x: Number(await button.getAttribute('data-x')),
    y: Number(await button.getAttribute('data-y')),
  };
}

/** Flies the camera to a target, as a window's „auf der Karte zeigen“ does.
 * `stufe` is the view to arrive in: `universum`, `galaxie`, `system`, `welt`;
 * without it the target fills the view. */
export async function fliege(
  page: Page,
  key: string,
  stufe?: string,
): Promise<void> {
  await karte(page).evaluate(
    (element, detail) =>
      element.dispatchEvent(new CustomEvent('polis:karte-flug', { detail })),
    { ziel: key, stufe },
  );
  await expect(karte(page)).toHaveAttribute('data-ruht', 'false');
  await ruhe(page);
}

/** Clicks a target where it is drawn: the map's own hit test decides. */
export async function triff(page: Page, key: string): Promise<void> {
  const centre = await punkt(page, key);
  await page.mouse.click(centre.x, centre.y);
}
