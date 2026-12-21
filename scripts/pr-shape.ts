// The shape of a pull request (owner, 2026-12-16, #173): a pull request is in
// the merge queue at the latest 24 hours after its first commit, else it is
// split into parts that name their issue with "Part of #N" (hard: the check
// is red, the label `owner-review` allows an exception). More than about
// 1,500 changed lines only warn: lockfiles, generated lists and the update
// log are not counted. A pull request changes either okf/ (the
// specification, light checks) or code, never both, so documentation never
// conflicts with the work on the code (owner, 2026-12-16, #173; red, the
// label `owner-review` allows an exception).
//
//   node scripts/pr-shape.ts <base-sha> <head-sha>
import { execFileSync } from 'node:child_process';
import { OWNER_LABEL } from './ratchet.ts';

export const MAX_LINES = 1500;
export const MAX_AGE_MS = 24 * 3_600_000;

/** Files that a change does not write by hand. */
const NOT_COUNTED = [
  /(^|\/)Cargo\.lock$/,
  /(^|\/)package-lock\.json$/,
  /^tests\/(red-list|inventory)(\.txt$|\/)/,
  /^tests\/study-trace(\.json$|\/)/,
  /^ratchets\//,
  /^okf\/log\//,
];

export const counted = (file: string): boolean =>
  !NOT_COUNTED.some((pattern) => pattern.test(file));

/** Whether the files mix okf/ with anything else. */
export function mixed(files: readonly string[]): boolean {
  const okf = files.filter((file) => file.startsWith('okf/')).length;
  return okf > 0 && okf < files.length;
}

export interface Shape {
  lines: number;
  /** okf/ and code in one pull request. */
  mixed?: boolean;
  /** Time of the oldest own commit (ms), null without one. */
  firstCommit: number | null;
  now: number;
  labels: readonly string[];
}

export function judge(shape: Shape): {
  failed: boolean;
  errors: string[];
  warnings: string[];
} {
  const errors: string[] = [];
  const warnings: string[] = [];
  if (shape.lines > MAX_LINES)
    warnings.push(
      `${shape.lines} geänderte Zeilen (ohne Lockfiles, generierte Listen und okf/log), mehr als ${MAX_LINES}: lieber in Teil-PRs mit „Part of #N“ teilen`,
    );
  if (shape.mixed && !shape.labels.includes(OWNER_LABEL))
    errors.push(
      `Der PR ändert okf/ und Code: Doku in einen eigenen reinen okf/-PR (leichte Checks), Code in einen anderen, oder das Label ${OWNER_LABEL}`,
    );
  if (shape.firstCommit !== null) {
    const hours = (shape.now - shape.firstCommit) / 3_600_000;
    if (
      shape.now - shape.firstCommit > MAX_AGE_MS &&
      !shape.labels.includes(OWNER_LABEL)
    )
      errors.push(
        `Der erste Commit ist ${hours.toFixed(0)} h alt, mehr als 24 h: den PR teilen (Teil-PRs mit „Part of #N“) oder das Label ${OWNER_LABEL}`,
      );
  }
  return { failed: errors.length > 0, errors, warnings };
}

function git(args: string[]): string {
  return execFileSync('git', args, { encoding: 'utf8' });
}

function main(args: string[]): number {
  const [base, head] = args;
  if (!base || !head) {
    console.error('usage: pr-shape.ts <base-sha> <head-sha>');
    return 2;
  }
  const mergeBase = git(['merge-base', base, head]).trim();
  let lines = 0;
  const files: string[] = [];
  // --no-renames: a move from the code into okf/ lists both paths, so it
  // counts as mixed (nacht-review 2026-12-18).
  for (const row of git([
    'diff',
    '--no-renames',
    '--numstat',
    mergeBase,
    head,
  ]).split('\n')) {
    const name = row.split('\t')[2];
    if (name) files.push(name);
    const [added, deleted, file] = row.split('\t');
    if (!file || !counted(file) || added === '-') continue;
    lines += Number(added) + Number(deleted);
  }
  // Own commits only: the merges of main bring none.
  const times = git([
    'log',
    '--no-merges',
    '--format=%ct',
    `${mergeBase}..${head}`,
  ])
    .split('\n')
    .filter(Boolean)
    .map((seconds) => Number(seconds) * 1000);
  const result = judge({
    lines,
    mixed: mixed(files),
    firstCommit: times.length ? Math.min(...times) : null,
    now: Date.now(),
    labels: (process.env.PR_LABELS ?? '').split(','),
  });
  for (const warning of result.warnings) console.log(`::warning::${warning}`);
  for (const error of result.errors) console.error(`::error::${error}`);
  if (!result.failed)
    console.log(`PR-Form eingehalten: ${lines} gezählte Zeilen.`);
  return result.failed ? 1 : 0;
}

if (import.meta.url === `file://${process.argv[1]}`)
  process.exitCode = main(process.argv.slice(2));
