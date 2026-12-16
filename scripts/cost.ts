// The cost check of the load run (okf/architecture/ha.md): how many machine
// instructions the requests of the load run cost, counted by callgrind. A
// count of instructions is the same on every runner, unlike the p95 of the
// load run, which swings with the runner's processor. A second web node runs
// under callgrind; after two warm requests it counts `requests` game pages
// and `requests` actions of the round of the load run (tests/load-kpis.json:
// players, numbers, rates). The KPI `cost:mix` is the instructions per second
// of the load run's mix (reads/s x per read + actions/s x per action) against
// the budget of tests/cost-budget.json, whose derivation is in ha.md. The
// result goes to a report for scripts/red-list.ts; the exit code is 0.
//
//   node scripts/cost.ts <polis-server binary> [budget.json] [report.json]
import { type ChildProcess, execFileSync, spawn } from 'node:child_process';
import {
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import {
  type KpiResult,
  type LoadFile,
  cookiesOf,
  environment,
  waitUp,
} from './load.ts';

/** The file tests/cost-budget.json. */
export interface BudgetFile {
  load: string;
  requests: number;
  first_port: number;
  mix_instructions_per_s_max: number;
}

/** Instructions per game page and per action. */
export interface Costs {
  read: number;
  action: number;
}

const MILLION = 1e6;

/** The instructions per second of the mix of the load run. */
export function mix(load: LoadFile, costs: Costs): number {
  return (
    load.run.reads_per_s * costs.read + load.run.actions_per_s * costs.action
  );
}

/** Judges the costs against the budget. */
export function judge(
  budget: BudgetFile,
  load: LoadFile,
  costs: Costs,
): KpiResult[] {
  const perSecond = mix(load, costs);
  const max = budget.mix_instructions_per_s_max;
  const millions = (value: number): string =>
    `${Math.round(value / MILLION).toLocaleString('de-DE')} Mio.`;
  return [
    {
      id: 'cost:mix',
      title:
        'Kosten: Instruktionen pro Sekunde der Last des Lastlaufs (Spielseiten und Aktionen) im Budget',
      passed: Number.isFinite(perSecond) && perSecond <= max,
      detail: `${millions(perSecond)}/s von ${millions(max)}/s (Spielseite ${millions(costs.read)}, Aktion ${millions(costs.action)})`,
    },
  ];
}

/** The instructions of the callgrind dumps in `dir` named by `label`. */
export function instructions(files: readonly string[], label: string): number {
  let total = 0;
  for (const text of files) {
    const trigger = /^desc: Trigger: (.*)$/m.exec(text)?.[1] ?? '';
    if (!trigger.split(/\s+/).includes(label)) continue;
    const found = /^summary: (\d+)$/m.exec(text);
    if (found) total += Number(found[1]);
  }
  return total;
}

function control(args: string[]): void {
  execFileSync('callgrind_control', args, { stdio: 'ignore' });
}

function start(command: string, args: string[], node: string): ChildProcess {
  return spawn(command, args, {
    cwd: 'server',
    env: { ...environment(), POLIS_NODE: node },
    stdio: ['ignore', 'ignore', 'inherit'],
  });
}

async function run(
  binary: string,
  budget: BudgetFile,
  load: LoadFile,
): Promise<Costs> {
  const server = path.resolve(binary);
  const plain = `http://127.0.0.1:${budget.first_port}`;
  const counted = `http://127.0.0.1:${budget.first_port + 1}`;
  const out = mkdtempSync(path.join(os.tmpdir(), 'polis-cost-'));
  const children: ChildProcess[] = [
    start(server, ['serve', '--port', String(budget.first_port)], 'web-1'),
  ];
  try {
    await waitUp(plain);
    const seeded = await fetch(`${plain}/api/test/seed`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({
        situation: 'lastlauf',
        players: load.run.players,
        guild_members: load.run.guild_members ?? 0,
        guild_size: load.run.guild_size ?? 0,
        numbers: load.run.numbers,
      }),
    });
    if (!seeded.ok) throw new Error(`Seed: ${seeded.status}`);
    const { logins } = (await seeded.json()) as {
      logins: Record<string, string>;
    };
    children.push(start(server, ['polis:leader'], 'leader-a'));
    const grind = start(
      'valgrind',
      [
        '--tool=callgrind',
        `--callgrind-out-file=${out}/callgrind.%p`,
        server,
        'serve',
        '--port',
        String(budget.first_port + 1),
      ],
      'web-2',
    );
    children.push(grind);
    // callgrind starts the node many times slower: five waits of a minute.
    for (let attempt = 0; attempt < 5; attempt++) {
      try {
        await waitUp(counted);
        break;
      } catch {
        // not up yet
      }
    }
    const session = async (link: string | undefined) => {
      if (!link) throw new Error('kein Login');
      const response = await fetch(`${counted}${link}`, { redirect: 'manual' });
      return cookiesOf(response.headers.getSetCookie());
    };
    const reader = await session(logins.s1);
    const actor = await session(logins.s2);
    const read = async (): Promise<void> => {
      const response = await fetch(`${counted}/`, {
        headers: { cookie: reader.header },
      });
      if (response.status !== 200)
        throw new Error(`Spielseite ${response.status}`);
      await response.arrayBuffer();
    };
    const act = async (): Promise<void> => {
      const response = await fetch(`${counted}/bauten`, {
        method: 'POST',
        redirect: 'manual',
        headers: {
          cookie: actor.header,
          'x-xsrf-token': actor.xsrf,
          'content-type': 'application/x-www-form-urlencoded',
        },
        body: 'building=mine',
      });
      if (response.status < 300 || response.status >= 400)
        throw new Error(`Aktion ${response.status}`);
      await response.arrayBuffer();
    };
    const pid = String(grind.pid);
    const measure = async (
      label: string,
      request: () => Promise<void>,
    ): Promise<number> => {
      await request();
      await request();
      control(['-z', pid]);
      for (let index = 0; index < budget.requests; index++) await request();
      control(['-d', label, pid]);
      const files = readdirSync(out).map((name) =>
        readFileSync(path.join(out, name), 'utf8'),
      );
      return instructions(files, label) / budget.requests;
    };
    return {
      read: await measure('reads', read),
      action: await measure('actions', act),
    };
  } finally {
    for (const child of children) child.kill('SIGKILL');
  }
}

async function main(args: string[]): Promise<number> {
  const [
    binary,
    input = 'tests/cost-budget.json',
    output = 'reports/cost.json',
  ] = args;
  if (!binary) {
    console.error(
      'usage: cost.ts <polis-server binary> [budget.json] [report.json]',
    );
    return 2;
  }
  const budget = JSON.parse(readFileSync(input, 'utf8')) as BudgetFile;
  const load = JSON.parse(readFileSync(budget.load, 'utf8')) as LoadFile;
  let results: KpiResult[];
  try {
    results = judge(budget, load, await run(binary, budget, load));
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    results = [
      {
        id: 'cost:mix',
        title: 'Kosten: Instruktionen pro Sekunde der Last des Lastlaufs',
        passed: false,
        detail: `Messung abgebrochen: ${reason}`,
      },
    ];
  }
  for (const result of results)
    console.error(
      `${result.passed ? 'grün' : 'rot '} ${result.id} - ${result.title} (${result.detail})`,
    );
  mkdirSync(path.dirname(output), { recursive: true });
  writeFileSync(output, JSON.stringify(results, null, 2) + '\n');
  return 0;
}

if (import.meta.url === `file://${process.argv[1]}`)
  main(process.argv.slice(2)).then((code) => process.exit(code));
