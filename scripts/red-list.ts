// The red list: tests written before their system exists fail on purpose
// (owner, 2026-12-11, #94: tests first, red, then implement until green).
// The CI Gate stays green because every failing test must be named in
// the red list (tests/red-list/, one file per source, scripts/test-lists.ts),
// and the list may only shrink (a ratchet):
//
//   * a failing test that is not on the list fails the check;
//   * a test on the list that passes fails the check until it is taken off
//     (`write` does that), so green is never lost again;
//   * a test may join the list only when it is new, that is not in the
//     inventory of the base (tests/inventory/); an old test that turns red
//     needs the label `owner-review` on the pull request.
//
//   node scripts/red-list.ts check <base-ref> <report.json>...
//   node scripts/red-list.ts write <report.json>...
//
// Reports: the JSON reporter of Playwright (ids `e2e:<file>: <title>`) and
// the output of polis-sim (ids `sim:<kpi>`). Only the kinds of the given
// reports are checked, so the e2e and the simulation job check separately.
import { readFileSync } from 'node:fs';
import {
  INVENTORY,
  RED_LIST,
  readList,
  readLists,
  readListsAt,
  writeLists,
} from './test-lists.ts';

export { INVENTORY, RED_LIST, readList };
export const OWNER_LABEL = 'owner-review';

/** The result of one test. */
export interface Result {
  id: string;
  passed: boolean;
}

interface PlaywrightSuite {
  file?: string;
  specs?: {
    title: string;
    file: string;
    tests: { results: { status: string }[] }[];
  }[];
  suites?: PlaywrightSuite[];
}

/** Reads a report of Playwright or of polis-sim. */
export function readReport(text: string): Result[] {
  const json: unknown = JSON.parse(text);
  if (Array.isArray(json)) {
    return (json as { id: string; passed: boolean }[]).map((entry) => ({
      id: entry.id,
      passed: entry.passed,
    }));
  }
  const results: Result[] = [];
  const walk = (suite: PlaywrightSuite): void => {
    for (const spec of suite.specs ?? []) {
      for (const test of spec.tests) {
        const last = test.results.at(-1);
        results.push({
          id: `e2e:${spec.file}: ${spec.title}`,
          passed: last?.status === 'passed',
        });
      }
    }
    for (const child of suite.suites ?? []) walk(child);
  };
  for (const suite of (json as { suites: PlaywrightSuite[] }).suites)
    walk(suite);
  return results;
}

function kindOf(id: string): string {
  return id.slice(0, id.indexOf(':'));
}

/** The findings of a check; empty when the run matches the list. */
export function check(
  results: readonly Result[],
  red: readonly string[],
  baseInventory: readonly string[],
  baseRed: readonly string[],
  labels: readonly string[],
): string[] {
  const findings: string[] = [];
  const kinds = new Set(results.map((result) => kindOf(result.id)));
  const onList = new Set(red);
  const known = new Set(results.map((result) => result.id));
  for (const result of results) {
    if (!result.passed && !onList.has(result.id))
      findings.push(`rot, aber nicht auf der Rotliste: ${result.id}`);
    if (result.passed && onList.has(result.id))
      findings.push(`grün geworden, von der Rotliste nehmen: ${result.id}`);
  }
  const before = new Set(baseInventory);
  const wasRed = new Set(baseRed);
  for (const id of red) {
    if (!kinds.has(kindOf(id))) continue;
    if (!known.has(id))
      findings.push(`auf der Rotliste, aber kein solcher Test: ${id}`);
    else if (before.has(id) && !wasRed.has(id) && !labels.includes(OWNER_LABEL))
      findings.push(
        `war grün und ist jetzt rot (nur mit dem Label ${OWNER_LABEL}): ${id}`,
      );
  }
  return findings;
}

/** The lists after a run: green tests leave, failing ones join. */
export function written(
  results: readonly Result[],
  red: readonly string[],
  inventory: readonly string[],
): { red: string[]; inventory: string[] } {
  const kinds = new Set(results.map((result) => kindOf(result.id)));
  const keep = (id: string): boolean => !kinds.has(kindOf(id));
  const failing = results
    .filter((result) => !result.passed)
    .map((result) => result.id);
  return {
    red: [...new Set([...red.filter(keep), ...failing])].sort(),
    inventory: [
      ...new Set([
        ...inventory.filter(keep),
        ...results.map((result) => result.id),
      ]),
    ].sort(),
  };
}

function main(args: string[]): number {
  const [command, ...rest] = args;
  if (command === 'check') {
    const [base, ...reports] = rest;
    if (!base || reports.length === 0) {
      console.error('usage: red-list.ts check <base-ref> <report.json>...');
      return 2;
    }
    const results = reports.flatMap((file) =>
      readReport(readFileSync(file, 'utf8')),
    );
    const labels = (process.env.PR_LABELS ?? '').split(',');
    const findings = check(
      results,
      readLists(RED_LIST),
      readListsAt(base, INVENTORY),
      readListsAt(base, RED_LIST),
      labels,
    );
    const red = results.filter((result) => !result.passed).length;
    console.log(
      `${results.length} Tests, ${results.length - red} grün, ${red} auf der Rotliste erwartet rot.`,
    );
    for (const finding of findings) console.error(`::error::${finding}`);
    return findings.length ? 1 : 0;
  }
  if (command === 'write') {
    const results = rest.flatMap((file) =>
      readReport(readFileSync(file, 'utf8')),
    );
    const lists = written(results, readLists(RED_LIST), readLists(INVENTORY));
    writeLists(RED_LIST, lists.red);
    writeLists(INVENTORY, lists.inventory);
    return 0;
  }
  console.error('usage: red-list.ts check|write …');
  return 2;
}

if (import.meta.url === `file://${process.argv[1]}`)
  process.exitCode = main(process.argv.slice(2));
