// The mean decision readiness of the study's scenarios in the game may not
// sink (okf/design/ux-checks.md, #143). Each test „Entscheidungsreife …“ of
// e2e/scenarios.spec.ts keeps its score 0–100 as the annotation
// `entscheidungsreife`; a test that stops before it is measured counts 0, as
// in the study (messen.js). The mean of all scenarios is held against
// ratchets/ux-mean.txt: lower fails; higher fails until the file is raised
// (`write`), so a gain is never lost again.
//
//   node scripts/ux-score.ts check <report.json>
//   node scripts/ux-score.ts write <report.json>
import { readFileSync, writeFileSync } from 'node:fs';

export const RATCHET = 'ratchets/ux-mean.txt';
const PREFIX = 'Entscheidungsreife ';
const TYPE = 'entscheidungsreife';
/** One decimal, as the study reports its measure. */
const SCALE = 10;

interface PlaywrightSuite {
  specs?: {
    title: string;
    tests: {
      annotations?: { type: string; description?: string }[];
      results: { annotations?: { type: string; description?: string }[] }[];
    }[];
  }[];
  suites?: PlaywrightSuite[];
}

/** The score of every scenario test of a Playwright report. */
export function scores(text: string): Map<string, number> {
  const out = new Map<string, number>();
  const walk = (suite: PlaywrightSuite): void => {
    for (const spec of suite.specs ?? []) {
      if (!spec.title.startsWith(PREFIX)) continue;
      for (const test of spec.tests) {
        const notes = [
          ...(test.annotations ?? []),
          ...(test.results.at(-1)?.annotations ?? []),
        ];
        const note = notes.find((annotation) => annotation.type === TYPE);
        out.set(spec.title, Number(note?.description ?? 0));
      }
    }
    for (const child of suite.suites ?? []) walk(child);
  };
  for (const suite of (JSON.parse(text) as { suites: PlaywrightSuite[] })
    .suites)
    walk(suite);
  return out;
}

export function mean(values: Iterable<number>): number {
  const list = [...values];
  if (!list.length) return 0;
  const sum = list.reduce((total, value) => total + value, 0);
  return Math.round((sum / list.length) * SCALE) / SCALE;
}

export function parse(text: string): number | undefined {
  const match = /^mittel ([\d.]+)$/m.exec(text);
  return match ? Number(match[1]) : undefined;
}

export function findings(measured: number, file: number | undefined): string[] {
  if (file === undefined) return [`${RATCHET} fehlt`];
  if (measured < file)
    return [
      `Entscheidungsreife im Mittel ${measured}, die Ratsche sagt ${file}: sie darf nicht sinken`,
    ];
  if (measured > file)
    return [
      `Entscheidungsreife im Mittel ${measured} über der Ratsche ${file}: node scripts/ux-score.ts write reports/e2e.json`,
    ];
  return [];
}

/** The value `write` keeps: the measured mean, but never below the ratchet. */
export function raised(measured: number, file: number | undefined): number {
  return file === undefined ? measured : Math.max(measured, file);
}

function main(args: string[]): number {
  const [command, report] = args;
  if ((command !== 'check' && command !== 'write') || !report) {
    console.error('usage: ux-score.ts check|write <report.json>');
    return 2;
  }
  const all = scores(readFileSync(report, 'utf8'));
  const measured = mean(all.values());
  if (command === 'write') {
    let file: number | undefined;
    try {
      file = parse(readFileSync(RATCHET, 'utf8'));
    } catch {
      file = undefined;
    }
    const kept = raised(measured, file);
    if (kept > measured)
      console.error(
        `Entscheidungsreife im Mittel ${measured} unter der Ratsche ${kept}: sie bleibt.`,
      );
    writeFileSync(
      RATCHET,
      `# Entscheidungsreife der Szenarien im Mittel (scripts/ux-score.ts); darf nicht sinken.\nmittel ${kept}\n`,
    );
    return 0;
  }
  console.log(
    `Entscheidungsreife im Mittel ${measured} über ${all.size} Szenarien.`,
  );
  const list = findings(measured, parse(readFileSync(RATCHET, 'utf8')));
  for (const finding of list) console.error(`::error::${finding}`);
  return list.length ? 1 : 0;
}

if (import.meta.url === `file://${process.argv[1]}`)
  process.exitCode = main(process.argv.slice(2));
