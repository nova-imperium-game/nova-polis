// The proof of a complete mutation run for a commit of main (owner,
// 2026-12-16, #173): a release is allowed only when a complete run of
// daily.yml (mutants, CodeQL, load run, all CI) passed green on exactly the commit that is released.
// Pull requests no longer run the mutants, the merge queue only the changed
// lines; the complete run is daily and on demand ("Run workflow").
//
//   node scripts/mutation-proof.ts <sha>
//        prints the run that proves the commit and exits 0, else exits 1
//
// It fails closed: a red, cancelled or running run, another commit, another
// branch or workflow, a fork or an error of the API prove nothing.
import { execFileSync } from 'node:child_process';

export const WORKFLOW = '.github/workflows/daily.yml';
const EVENTS = new Set(['schedule', 'workflow_dispatch']);

export interface Run {
  id: number;
  event?: string;
  status?: string;
  conclusion?: string | null;
  head_sha?: string;
  head_branch?: string;
  path?: string;
  html_url?: string;
  head_repository?: { full_name?: string } | null;
}

/** The newest run that proves `sha`, or null. */
export function proof(
  runs: readonly Run[],
  sha: string,
  repo: string,
): Run | null {
  if (!/^[0-9a-f]{40}$/.test(sha)) return null;
  const proving = runs.filter(
    (run) =>
      run.path === WORKFLOW &&
      EVENTS.has(run.event ?? '') &&
      run.status === 'completed' &&
      run.conclusion === 'success' &&
      run.head_sha === sha &&
      run.head_branch === 'main' &&
      run.head_repository?.full_name === repo,
  );
  return proving.sort((left, right) => right.id - left.id)[0] ?? null;
}

function main(args: string[]): number {
  const [sha] = args;
  const repo = process.env.GITHUB_REPOSITORY ?? 'nova-imperium-game/nova-polis';
  if (!sha) {
    console.error('usage: mutation-proof.ts <sha>');
    return 2;
  }
  let runs: Run[] = [];
  try {
    const out = execFileSync(
      'gh',
      [
        'api',
        `repos/${repo}/actions/workflows/daily.yml/runs?head_sha=${sha}&per_page=100`,
      ],
      { encoding: 'utf8' },
    );
    runs = (JSON.parse(out) as { workflow_runs?: Run[] }).workflow_runs ?? [];
  } catch (error) {
    console.error(`::error::Mutationsläufe nicht lesbar: ${String(error)}`);
    return 1;
  }
  const run = proof(runs, sha, repo);
  if (!run) {
    console.error(
      `::error::Kein grüner vollständiger Mutationslauf auf ${sha}: kein Release (#173). Starte „Daily complete run“ mit „Run workflow“ auf main.`,
    );
    return 1;
  }
  console.log(`Bewiesen durch ${run.html_url ?? run.id}`);
  return 0;
}

if (import.meta.url === `file://${process.argv[1]}`)
  process.exitCode = main(process.argv.slice(2));
