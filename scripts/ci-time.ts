// The runner time of the CI against its budget (owner, 2026-12-16, #173):
// the bottleneck of the merge queue is the wait for the 20 runners of the
// organisation, so what a run costs is the time its jobs hold a runner, not
// its wall time. ratchets/ci-minutes.txt holds the budget per event,
// `<event> <minutes>`; the median of the last green runs must stay within
// it, and only the owner raises a line (scripts/ratchet.ts, `owner-review`).
//
//   node scripts/ci-time.ts check   red when a median is above its budget;
//                                   prints the slowest jobs either way
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { readCounts } from './ratchet.ts';

export const BUDGET_FILE = 'ratchets/ci-minutes.txt';
/** Runs looked at per event, and the fewest that are judged. */
const RUNS = 20;
const MIN_RUNS = 5;
const MS_PER_MIN = 60_000;
const SLOWEST = 5;

export interface Job {
  name: string;
  conclusion: string | null;
  started_at: string | null;
  completed_at: string | null;
}

/** Minutes a job held its runner. */
function minutes(job: Job): number {
  if (!job.started_at || !job.completed_at || job.conclusion === 'skipped')
    return 0;
  return (
    (Date.parse(job.completed_at) - Date.parse(job.started_at)) / MS_PER_MIN
  );
}

/** The minutes all jobs of a run held a runner. */
export function runnerMinutes(jobs: readonly Job[]): number {
  return jobs.reduce((sum, job) => sum + minutes(job), 0);
}

/** The job every code run has; okf-only runs skip it (and the heavy jobs). */
export const CODE_JOB = 'Rust, ratchets and architecture tests';

/** Whether a run checked code, so its minutes count against the budget. */
export function checkedCode(jobs: readonly Job[]): boolean {
  return jobs.some(
    (job) => job.name === CODE_JOB && job.conclusion !== 'skipped',
  );
}

/** One name for all shards of a job: `Mutation tests / Shard 3` → `… / Shard *`. */
export function jobKey(name: string): string {
  return name.replace(/\b(shard) \d+/i, '$1 *');
}

export function median(values: readonly number[]): number {
  if (!values.length) return Number.NaN;
  const sorted = [...values].sort((left, right) => left - right);
  const middle = Math.floor(sorted.length / 2);
  return sorted.length % 2
    ? sorted[middle]!
    : (sorted[middle - 1]! + sorted[middle]!) / 2;
}

export interface Line {
  event: string;
  passed: boolean;
  text: string;
}

/** Each budget against the median of its runs. */
export function judge(
  budget: ReadonlyMap<string, number>,
  measured: ReadonlyMap<string, readonly number[]>,
): Line[] {
  return [...budget].map(([event, limit]) => {
    const values = measured.get(event) ?? [];
    if (values.length < MIN_RUNS)
      return {
        event,
        passed: true,
        text: `${event}: zu wenige grüne Läufe (${values.length}), nicht beurteilt`,
      };
    const mid = median(values);
    return {
      event,
      passed: mid <= limit,
      text: `${event}: Median ${mid.toFixed(1)} Runner-Minuten über ${values.length} Läufe, Budget ${limit}`,
    };
  });
}

function api<T>(path: string): T {
  return JSON.parse(
    execFileSync('gh', ['api', path], { encoding: 'utf8' }),
  ) as T;
}

function main(args: string[]): number {
  if (args[0] !== 'check') {
    console.error('usage: ci-time.ts check');
    return 2;
  }
  const repo = process.env.GITHUB_REPOSITORY ?? 'nova-imperium-game/nova-polis';
  const budget = readCounts(readFileSync(BUDGET_FILE, 'utf8'));
  // Only runs since the budget last changed: a change of the CI (a new
  // budget with it) is not judged by the runs before it.
  const since = execFileSync(
    'git',
    ['log', '-1', '--format=%cI', '--', BUDGET_FILE],
    { encoding: 'utf8' },
  ).trim();
  const measured = new Map<string, number[]>();
  const perJob = new Map<string, number[]>();
  for (const event of budget.keys()) {
    const { workflow_runs: runs } = api<{ workflow_runs: { id: number }[] }>(
      `repos/${repo}/actions/workflows/ci.yml/runs?event=${event}&status=success&per_page=${RUNS}${since ? `&created=>=${encodeURIComponent(since)}` : ''}`,
    );
    const values: number[] = [];
    for (const run of runs) {
      const { jobs } = api<{ jobs: Job[] }>(
        `repos/${repo}/actions/runs/${run.id}/jobs?per_page=100`,
      );
      if (!checkedCode(jobs)) continue;
      values.push(runnerMinutes(jobs));
      for (const job of jobs) {
        const name = jobKey(job.name);
        perJob.set(name, [...(perJob.get(name) ?? []), minutes(job)]);
      }
    }
    measured.set(event, values);
  }
  const lines = judge(budget, measured);
  for (const line of lines)
    console.log(line.passed ? line.text : `::error::${line.text}`);
  const slowest = [...perJob]
    .map(([name, values]) => [name, median(values)] as const)
    .sort((left, right) => right[1] - left[1])
    .slice(0, SLOWEST);
  console.log('Langsamste Jobs (Median Minuten):');
  for (const [name, mid] of slowest)
    console.log(`  ${mid.toFixed(1)}  ${name}`);
  return lines.every((line) => line.passed) ? 0 : 1;
}

if (import.meta.url === `file://${process.argv[1]}`)
  process.exitCode = main(process.argv.slice(2));
