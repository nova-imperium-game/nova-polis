// Helpers of the UX checks (okf/design/ux-checks.md, #143): the limits, the
// measures of the study (studie-v3/metrik) run in the page of the game, and
// the scores as the study computes them.
import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
import { expect, type Locator, type Page } from '@playwright/test';

const require = createRequire(import.meta.url);

export interface Device {
  width: number;
  height: number;
  mobil: boolean;
}

export interface Limits {
  entscheidungsreife_min: number;
  ueberblicksreife_min: number;
  lcp_ms: number;
  inp_ms: number;
  cls: number;
  zoom_sprung: number;
  geraete: Record<string, Device>;
}

export const LIMITS = JSON.parse(
  readFileSync(new URL('../tests/ux-limits.json', import.meta.url), 'utf8'),
) as Limits;

/** How long a step of a UX check waits for its element: a missing one
 * fails fast instead of at the timeout of the test. */
export const UX_STEP_MS = 3_000;

/** The click limit of the owner (studie-v3/metrik/klickgrenze.json). */
export const CLICK_LIMIT = require('../studie-v3/metrik/klickgrenze.json') as {
  ort: number;
  schnell: { ort: number; ids: string[] };
};

const { pruefe } = require('../studie-v3/metrik/designregeln.js') as {
  pruefe: (...args: unknown[]) => unknown;
};
const { proben } = require('../studie-v3/metrik/proben.js') as {
  proben: (...args: unknown[]) => unknown;
};
const AXE = readFileSync(require.resolve('axe-core/axe.min.js'), 'utf8');

/** 1 at or below `full`, 0 at or above `zero`, linear between (the study's `lin`). */
export function linear(value: number, full: number, zero: number): number {
  return Math.max(0, Math.min(1, (zero - value) / (zero - full)));
}

// The parts of the scores of the study (messen.js, ueberblick.js).
const FACTS = 40;
const ACTION = 20;
const CLICKS = 20;
const CALM = 20;
const CLICKS_FULL = 2;
const CLICKS_ZERO = 6;
const WORDS_FULL = 120;
const WORDS_ZERO = 420;
const HEIGHT_FULL = 1;
const HEIGHT_ZERO = 3;
const BUNDLE = 50;
const COVER = 30;
const PLACES = 20;
const PLACES_FULL = 1;
const PLACES_ZERO = 5;

/** What the place of a decision shows (measured in the page). */
export interface Place {
  found: boolean[];
  /** 1 the action is in view, 0.5 only after scrolling, 0 missing. */
  action: number;
  words: number;
  /** Scroll height of the place over its visible height. */
  height: number;
}

/** Decision readiness 0–100 (messen.js). */
export function decisionScore(place: Place, clicks: number): number {
  const facts = place.found.filter(Boolean).length / place.found.length;
  const calm =
    (linear(place.words, WORDS_FULL, WORDS_ZERO) +
      linear(place.height, HEIGHT_FULL, HEIGHT_ZERO)) /
    2;
  return Math.round(
    FACTS * facts +
      ACTION * place.action +
      CLICKS * linear(clicks, CLICKS_FULL, CLICKS_ZERO) +
      CALM * calm,
  );
}

/** Overview readiness 0–100 (ueberblick.js): found facts per place. */
export function overviewScore(places: boolean[][], facts: number): number {
  const covered = Array.from({ length: facts }, (_, index) =>
    places.some((found) => found[index]),
  );
  const best = Math.max(
    0,
    ...places.map((found) => found.filter(Boolean).length),
  );
  // the smallest choice of places that covers all found facts (greedy)
  const need = new Set(
    covered.flatMap((isCovered, index) => (isCovered ? [index] : [])),
  );
  let chosen = 0;
  while (need.size) {
    let bestPlace: boolean[] | null = null;
    let bestCount = 0;
    for (const found of places) {
      const count = [...need].filter((index) => found[index]).length;
      if (count > bestCount) {
        bestCount = count;
        bestPlace = found;
      }
    }
    if (!bestPlace) break;
    chosen++;
    for (const index of [...need]) if (bestPlace[index]) need.delete(index);
  }
  return Math.round(
    BUNDLE * (best / facts) +
      COVER * (covered.filter(Boolean).length / facts) +
      PLACES * linear(chosen || PLACES_ZERO, PLACES_FULL, PLACES_ZERO),
  );
}

/** Measures the place of a decision: facts, action, words, height. */
export async function measurePlace(
  surface: Locator,
  facts: RegExp[],
  action: RegExp,
): Promise<Place | null> {
  if (!(await surface.count())) return null;
  return surface.evaluate(
    (place, { facts, action }) => {
      const visible = (element: Element) =>
        element.getClientRects().length > 0 &&
        getComputedStyle(element).visibility !== 'hidden';
      const text = (place as HTMLElement).innerText || '';
      const words = text.split(/\s+/).filter(Boolean).length;
      const scroller = [place, ...place.querySelectorAll('*')]
        .filter(
          (element) =>
            element.scrollHeight > element.clientHeight + 20 &&
            /auto|scroll/.test(getComputedStyle(element).overflowY),
        )
        .sort((one, two) => two.scrollHeight - one.scrollHeight)[0];
      const height = scroller
        ? scroller.scrollHeight / scroller.clientHeight
        : 1;
      const found = facts.map(([source, flags]) =>
        new RegExp(source, flags).test(text),
      );
      const pattern = new RegExp(action[0], action[1]);
      const buttons = [
        ...place.querySelectorAll('button,[data-n],summary,a,select,input'),
      ]
        .filter(visible)
        .filter((element) =>
          pattern.test(
            element.tagName === 'SELECT' || element.tagName === 'INPUT'
              ? element.getAttribute('aria-label') || ''
              : ((element as HTMLElement).innerText || '').trim(),
          ),
        );
      let inView = 0;
      if (buttons.length) {
        const box = (scroller ?? place).getBoundingClientRect();
        inView = buttons.some((button) => {
          const rect = button.getBoundingClientRect();
          return (
            rect.top >= box.top - 4 &&
            rect.bottom <= Math.min(box.bottom, innerHeight) + 4
          );
        })
          ? 1
          : 0.5;
      }
      return { found, action: inView, words, height };
    },
    {
      facts: facts.map((fact) => [fact.source, fact.flags]),
      action: [action.source, action.flags],
    },
  );
}

/** The findings of the design rules of the study in one window. */
export async function designFindings(
  page: Page,
  selector: string,
  mobil: boolean,
): Promise<string[]> {
  await page.addScriptTag({
    content: `window.__pruefe=${pruefe.toString()};window.__proben=${proben.toString()};`,
  });
  return page.evaluate(
    ({ selector, mobil }) => {
      const scope = window as unknown as {
        __pruefe: (
          sel: string,
          mobil: boolean,
          ohneKopf: boolean,
        ) => { V: Record<string, string[]> } | null;
        __proben: (sel: string) => Record<string, unknown>;
      };
      const rules = scope.__pruefe(selector, mobil, true);
      if (!rules) return [`kein Fenster ${selector}`];
      const probes = scope.__proben(selector);
      const out: string[] = [];
      for (const [rule, list] of Object.entries(rules.V))
        for (const finding of list) out.push(`${rule}: ${finding}`);
      for (const [rule, list] of Object.entries(probes))
        if (Array.isArray(list))
          for (const finding of list) out.push(`${rule}: ${String(finding)}`);
      return out;
    },
    { selector, mobil },
  );
}

/** The violations of axe-core (WCAG 2.0 to 2.2, A and AA) in one window. */
export async function axeFindings(
  page: Page,
  selector: string,
): Promise<string[]> {
  await page.addScriptTag({ content: AXE });
  return page.evaluate(async (selector) => {
    const scope = window as unknown as {
      axe: {
        run: (
          context: unknown,
          options: unknown,
        ) => Promise<{
          violations: {
            id: string;
            impact: string;
            nodes: { target: string[] }[];
          }[];
        }>;
      };
    };
    const result = await scope.axe.run(
      { include: [[selector]] },
      {
        runOnly: {
          type: 'tag',
          values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'],
        },
        resultTypes: ['violations'],
      },
    );
    const onMap = (target: string[]) => {
      try {
        return !!document
          .querySelector(target.join(' '))
          ?.closest('[data-karte]');
      } catch {
        return false;
      }
    };
    return result.violations.flatMap((violation) =>
      violation.nodes
        // D26 replaces target-size for the fields of a map
        .filter(
          (node) => !(violation.id === 'target-size' && onMap(node.target)),
        )
        .map(
          (node) =>
            `${violation.id} (${violation.impact}): ${node.target.join(' ')}`,
        ),
    );
  }, selector);
}

/** Opens a window of the menu and waits until it is built and loaded. */
export async function openBuiltWindow(
  page: Page,
  key: string,
): Promise<string> {
  await page.getByRole('button', { name: 'Menü' }).click();
  await page.locator(`[data-open="${key}"]`).click();
  const selector = `[data-window="${key}"]`;
  const frame = page.locator(selector);
  await expect(frame).toBeVisible();
  await expect(frame).not.toContainText('Lädt …');
  // the window has its final state now: no waiting for one that is missing
  expect(await frame.innerText(), 'Fenster gebaut').not.toContain(
    'noch nicht gebaut',
  );
  // The probes of the study only look at what is on screen; a window below
  // the fold would be measured in one run and skipped in the next.
  await frame.evaluate((element) => element.scrollIntoView({ block: 'start' }));
  return selector;
}
