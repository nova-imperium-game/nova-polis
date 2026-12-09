// Dev runner for the V3 design study: opens it in Chromium, injects the
// dev bridge and gives a page where `NovaDev` is ready. DEV ONLY.
//   STUDY=/path/to/index.html node dev/your-script.mjs
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';

const require = createRequire(import.meta.url);
const here = path.dirname(fileURLToPath(import.meta.url));

export const STUDY =
  process.env.STUDY || '/mnt/project-files/v3-studie/index.html';

/**
 * The study keeps all its state inside one function, so the bridge has to
 * live inside it too: it is put in front of the closing `boot();` call.
 */
export function injectBridge(html) {
  const bridge = readFileSync(path.join(here, 'nova-dev-bridge.js'), 'utf8');
  const end = html.lastIndexOf('boot();\n})();');
  if (end < 0) throw new Error('the study has no `boot();` end; the bridge cannot be injected');
  return html.slice(0, end) + bridge + '\n' + html.slice(end);
}

/** Opens the study with the bridge; options: {video: dir, size: {width,height}}. */
export async function openStudy(options = {}) {
  const { chromium } = require('playwright');
  const browser = await chromium.launch();
  const size = options.size || { width: 1280, height: 800 };
  const context = await browser.newContext({
    viewport: size,
    deviceScaleFactor: 1,
    ...(options.video ? { recordVideo: { dir: options.video, size } } : {}),
  });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  // The study loads web fonts from the network; they are not needed.
  await page.route(/^https:\/\/fonts\.(?:googleapis|gstatic)\.com\//, (r) => r.abort());
  const dir = mkdtempSync(path.join(tmpdir(), 'nova-study-'));
  const file = path.join(dir, 'index.html');
  writeFileSync(file, injectBridge(readFileSync(STUDY, 'utf8')));
  await page.goto('file://' + file);
  await page.waitForFunction(() => window.NovaDev && window.NovaDev.marker === 1);
  await page.waitForTimeout(500);
  const exec = (op, args) =>
    page.evaluate(([o, a]) => window.NovaDev.exec(o, a), [op, args]);
  return { browser, context, page, exec, errors, close: () => browser.close() };
}
