// The load run over the API (okf/architecture/ha.md, owner 2026-12-11 #94:
// 10 to 2,000 players with HA). It starts the web nodes and two world
// leaders of a built server, seeds a round with the players of
// tests/load-kpis.json, logs every player in, fires actions and state reads
// at a fixed rate across the web nodes, kills the first leader half-way and
// measures how fast the standby takes over. The results go to a report for
// scripts/red-list.ts (ids `load:<kpi>`); the exit code is 0 even when a KPI
// fails: the red list judges.
//
//   node scripts/load.ts <polis-server binary> [kpis.json] [report.json]
//
// The binary runs in server/ (its .env); DATABASE_URL of the environment is
// read with psql for the lease. POLIS_SOCKET=sockudo broadcasts to the
// Sockudo service as in the e2e tests, otherwise broadcasts are discarded.
import { type ChildProcess, execFileSync, spawn } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

/** The file tests/load-kpis.json. */
export interface LoadFile {
  run: {
    players: number;
    web_nodes: number;
    warmup_s: number;
    duration_s: number;
    actions_per_s: number;
    reads_per_s: number;
    failover_at_s: number;
    login_concurrency: number;
    first_port: number;
    numbers: Record<string, number>;
  };
  kpi: Record<string, { title: string } & Record<string, number | string>>;
}

/** What the run measured. */
export interface Measures {
  actions: number[];
  reads: number[];
  errors: number;
  takeoverMs: number | null;
}

/** One line of the report. */
export interface KpiResult {
  id: string;
  title: string;
  passed: boolean;
  detail: string;
}

const MS_PER_S = 1000;
// --- experiment instrumentation (not for main) ---
const SERIES: [number, number, number][] = [];
const PROBE: { t: number; cpu: number; wall: number; sync?: number }[] = [];
const STAT: { t: number; v: number[] }[] = [];
function statNow(): void {
  const line = readFileSync('/proc/stat', 'utf8').split('\n')[0]!;
  STAT.push({ t: Date.now(), v: line.trim().split(/\s+/).slice(1).map(Number) });
}
function report(begun: number, warm: number): void {
  const med = (a: number[]): number => { const s = [...a].sort((x, y) => x - y); return s[Math.floor(s.length / 2)] ?? NaN; };
  const base = PROBE.filter((p) => p.t < begun && p.sync === undefined);
  const sb = PROBE.filter((p) => p.t < begun && p.sync !== undefined).map((p) => p.sync!);
  console.error(`PROBE sync baseline p50 ${med(sb)} us`);
  const b0 = med(base.slice(3).map((p) => p.cpu));
  console.error(`PROBE baseline cpu/chunk ${b0} us (${base.length} chunks)`);
  for (let w = 0; w < 70; w += 5) {
    const lo = begun + w * 1000, hi = lo + 5000;
    const lat = SERIES.filter(([at]) => at >= lo - begun && at < hi - begun).map(([, t]) => t).sort((x, y) => x - y);
    const pr = PROBE.filter((p) => p.t >= lo && p.t < hi && p.sync === undefined);
    const sy = PROBE.filter((p) => p.t >= lo && p.t < hi && p.sync !== undefined).map((p) => p.sync!).sort((x, y) => x - y);
    let iow = NaN;
    const st = STAT.filter((x) => x.t >= lo && x.t < hi);
    let busy = NaN, steal = NaN;
    if (st.length > 1) {
      const d = st.at(-1)!.v.map((v, i) => v - st[0]!.v[i]!);
      const tot = d.reduce((a, b) => a + b, 0);
      busy = (100 * (tot - d[3]! - d[4]!)) / tot; iow = (100 * d[4]!) / tot; steal = (100 * (d[7] ?? 0)) / tot;
    }
    console.error(`WIN ${w}s lat p50 ${Math.round(lat[Math.floor(lat.length / 2)] ?? NaN)} p95 ${Math.round(lat[Math.floor(lat.length * 0.95)] ?? NaN)} n ${lat.length} | probe cpu x${(med(pr.map((p) => p.cpu)) / b0).toFixed(2)} wall/cpu ${(med(pr.map((p) => p.wall / p.cpu))).toFixed(2)} | busy ${busy.toFixed(0)}% iowait ${iow.toFixed(0)}% steal ${steal.toFixed(1)}% | sync p50 ${Math.round(sy[Math.floor(sy.length / 2)] ?? NaN)} p95 ${Math.round(sy[Math.floor(sy.length * 0.95)] ?? NaN)} us`);
  }
}

const P95 = 0.95;

/** The p-quantile of the samples (nearest rank); NaN without samples. */
export function quantile(samples: readonly number[], share: number): number {
  if (samples.length === 0) return Number.NaN;
  const sorted = [...samples].sort((left, right) => left - right);
  const rank = Math.ceil(share * sorted.length) - 1;
  return sorted[Math.min(Math.max(rank, 0), sorted.length - 1)]!;
}

function limit(file: LoadFile, kpi: string, name: string): number {
  const value = file.kpi[kpi]?.[name];
  if (typeof value !== 'number')
    throw new Error(`Grenze „${name}“ von ${kpi} fehlt`);
  return value;
}

/** Judges the measures against the limits of the file. */
export function judge(file: LoadFile, measures: Measures): KpiResult[] {
  const title = (kpi: string): string => String(file.kpi[kpi]?.title ?? kpi);
  const tick = quantile(measures.reads, P95);
  const tickMax = limit(file, 'tick', 'p95_ms_max');
  const action = quantile(measures.actions, P95);
  const actionMax = limit(file, 'actions', 'p95_ms_max');
  const errorsMax = limit(file, 'actions', 'errors_max');
  const takeoverMax = limit(file, 'failover', 'takeover_ms_max');
  const ms = (value: number): string =>
    Number.isNaN(value) ? 'keine Messung' : `${Math.round(value)} ms`;
  return [
    {
      id: 'load:tick',
      title: title('tick'),
      passed: tick <= tickMax,
      detail: `p95 ${ms(tick)} bei ${measures.reads.length} Lesungen`,
    },
    {
      id: 'load:actions',
      title: title('actions'),
      passed: action <= actionMax && measures.errors <= errorsMax,
      detail: `p95 ${ms(action)} bei ${measures.actions.length} Aktionen, ${measures.errors} Fehler`,
    },
    {
      id: 'load:failover',
      title: title('failover'),
      passed:
        measures.takeoverMs !== null && measures.takeoverMs <= takeoverMax,
      detail:
        measures.takeoverMs === null
          ? 'keine Übernahme gesehen'
          : `Übernahme nach ${ms(measures.takeoverMs)}`,
    },
  ];
}

/** The cookies a response sets, as one Cookie header, and the XSRF token. */
export function cookiesOf(setCookies: readonly string[]): {
  header: string;
  xsrf: string;
} {
  const pairs = setCookies.map((cookie) => cookie.split(';')[0]!.trim());
  const xsrf = pairs.find((pair) => pair.startsWith('XSRF-TOKEN='));
  return {
    header: pairs.join('; '),
    xsrf: xsrf ? decodeURIComponent(xsrf.slice('XSRF-TOKEN='.length)) : '',
  };
}

interface Session {
  header: string;
  xsrf: string;
}

const SERVER_DIR = 'server';

function environment(): NodeJS.ProcessEnv {
  const sockudo = process.env.POLIS_SOCKET === 'sockudo';
  return {
    ...process.env,
    POLIS_INSTANCE: 'test',
    POLIS_TEST_SEED: 'true',
    LOG_LEVEL: 'warn',
    BCRYPT_ROUNDS: '4',
    BROADCAST_CONNECTION: sockudo ? 'reverb' : 'discard',
    REVERB_APP_ID: 'polis-e2e',
    REVERB_APP_KEY: 'polis-e2e-key',
    REVERB_APP_SECRET: 'polis-e2e-pairing',
    REVERB_HOST: '127.0.0.1',
    REVERB_PORT: '6001',
    REVERB_SCHEME: 'http',
  };
}

function start(binary: string, args: string[], node: string): ChildProcess {
  const child = spawn(path.resolve(binary), args, {
    cwd: SERVER_DIR,
    env: { ...environment(), POLIS_NODE: node },
    stdio: ['ignore', 'inherit', 'inherit'],
  });
  return child;
}

async function waitUp(base: string): Promise<void> {
  for (let attempt = 0; attempt < 600; attempt++) {
    try {
      if ((await fetch(`${base}/up`)).ok) return;
    } catch {
      // not up yet
    }
    await sleep(100);
  }
  throw new Error(`${base} kommt nicht hoch`);
}

function psql(query: string): string {
  const url = process.env.DATABASE_URL;
  if (!url) throw new Error('DATABASE_URL fehlt');
  return execFileSync('psql', [url, '-tAc', query], {
    encoding: 'utf8',
  }).trim();
}

function leaderOf(round: number): string {
  return psql(`SELECT node FROM round_leaders WHERE round_id = ${round}`);
}

async function waitLeader(
  round: number,
  node: string,
  maxMs: number,
): Promise<number | null> {
  const begun = Date.now();
  while (Date.now() - begun <= maxMs) {
    if (leaderOf(round) === node) return Date.now() - begun;
    await sleep(50);
  }
  return null;
}

async function login(base: string, link: string): Promise<Session> {
  const response = await fetch(`${base}${link}`, { redirect: 'manual' });
  return cookiesOf(response.headers.getSetCookie());
}

async function pool<T, R>(
  items: readonly T[],
  width: number,
  work: (item: T) => Promise<R>,
): Promise<R[]> {
  const results: R[] = new Array(items.length);
  let next = 0;
  const lanes = Array.from({ length: width }, async () => {
    while (next < items.length) {
      const index = next++;
      results[index] = await work(items[index]!);
    }
  });
  await Promise.all(lanes);
  return results;
}

async function timed(
  request: () => Promise<Response>,
  expected: (status: number) => boolean,
): Promise<[number, boolean]> {
  const begun = performance.now();
  try {
    const response = await request();
    await response.arrayBuffer();
    return [performance.now() - begun, expected(response.status)];
  } catch {
    return [performance.now() - begun, false];
  }
}

async function run(binary: string, file: LoadFile): Promise<Measures> {
  const plan = file.run;
  const bases = Array.from(
    { length: plan.web_nodes },
    (_, index) => `http://127.0.0.1:${plan.first_port + index}`,
  );
  const probe = spawn(process.execPath, ['scripts/load-probe.ts'], { stdio: ['ignore', 'pipe', 'inherit'] });
  let rest = '';
  probe.stdout!.on('data', (data: Buffer) => {
    rest += data.toString();
    const lines = rest.split('\n'); rest = lines.pop()!;
    for (const line of lines) PROBE.push(JSON.parse(line));
  });
  const statTimer = setInterval(statNow, 1000);
  await sleep(3000);
  const children: ChildProcess[] = bases.map((base, index) =>
    start(
      binary,
      ['serve', '--port', String(plan.first_port + index)],
      `web-${index + 1}`,
    ),
  );
  const stop = (): void => {
    for (const child of children) child.kill('SIGKILL');
  };
  try {
    await Promise.all(bases.map(waitUp));
    const seeded = await fetch(`${bases[0]}/api/test/seed`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({
        situation: 'lastlauf',
        players: plan.players,
        numbers: plan.numbers,
      }),
    });
    if (!seeded.ok) throw new Error(`Seed: ${seeded.status}`);
    const { round, logins } = (await seeded.json()) as {
      round: number;
      logins: Record<string, string>;
    };
    const lease = plan.numbers['ha.lease_ms'] ?? 0;
    const step = plan.numbers['ha.step_ms'] ?? 0;
    const first = start(binary, ['polis:leader'], 'leader-a');
    children.push(first);
    if ((await waitLeader(round, 'leader-a', lease + 30 * step)) === null)
      throw new Error('leader-a übernimmt nicht');
    children.push(start(binary, ['polis:leader'], 'leader-b'));
    const links = Object.entries(logins)
      .filter(([name]) => name !== 'admin')
      .map(([, link]) => link);
    const sessions = await pool(links, plan.login_concurrency, (link) =>
      login(bases[Math.floor(Math.random() * bases.length)]!, link),
    );
    console.error(`${sessions.length} Spieler angemeldet, Runde ${round}`);
    const measures: Measures = {
      actions: [],
      reads: [],
      errors: 0,
      takeoverMs: null,
    };
    const pick = <T>(list: readonly T[]): T =>
      list[Math.floor(Math.random() * list.length)]!;
    const action = async (): Promise<[number, boolean]> => {
      const session = pick(sessions);
      return timed(
        () =>
          fetch(`${pick(bases)}/bauten`, {
            method: 'POST',
            redirect: 'manual',
            headers: {
              cookie: session.header,
              'x-xsrf-token': session.xsrf,
              'content-type': 'application/x-www-form-urlencoded',
            },
            body: 'building=mine',
          }),
        (status) => status >= 300 && status < 400,
      );
    };
    const read = async (): Promise<[number, boolean]> =>
      timed(
        () =>
          fetch(`${pick(bases)}/`, {
            headers: { cookie: pick(sessions).header },
          }),
        (status) => status === 200,
      );
    const pending: Promise<void>[] = [];
    const fire = (
      work: () => Promise<[number, boolean]>,
      into: number[],
      counting: () => boolean,
    ): void => {
      pending.push(
        work().then(([took, fine]) => {
          SERIES.push([performance.now() - begun, took, 0]);
          if (!counting()) return;
          into.push(took);
          if (!fine) measures.errors++;
        }),
      );
    };
    const begun = performance.now();
    const warm = plan.warmup_s * MS_PER_S;
    const end = warm + plan.duration_s * MS_PER_S;
    const counting = (): boolean => performance.now() - begun >= warm;
    let actionsFired = 0;
    let readsFired = 0;
    let killed = false;
    let takeover: Promise<number | null> | null = null;
    while (performance.now() - begun < end) {
      const elapsed = performance.now() - begun;
      while (actionsFired < (elapsed * plan.actions_per_s) / MS_PER_S) {
        fire(action, measures.actions, counting);
        actionsFired++;
      }
      while (readsFired < (elapsed * plan.reads_per_s) / MS_PER_S) {
        fire(read, measures.reads, counting);
        readsFired++;
      }
      if (!killed && elapsed >= warm + plan.failover_at_s * MS_PER_S) {
        killed = true;
        first.kill('SIGKILL');
        console.error('leader-a getötet');
        takeover = waitLeader(round, 'leader-b', lease + 30 * step);
      }
      await sleep(5);
    }
    await Promise.all(pending);
    report(Date.now() - (performance.now() - begun), warm);
    measures.takeoverMs = takeover ? await takeover : null;
    const snapshot = psql(
      `SELECT seq - snapshot_seq FROM rounds WHERE id = ${round}`,
    );
    console.error(`Ereignisse nach dem letzten Schnappschuss: ${snapshot}`);
    return measures;
  } finally {
    clearInterval(statTimer);
    probe.kill('SIGKILL');
    stop();
  }
}

async function main(args: string[]): Promise<number> {
  const [binary, input = 'tests/load-kpis.json', output = 'reports/load.json'] =
    args;
  if (!binary) {
    console.error(
      'usage: load.ts <polis-server binary> [kpis.json] [report.json]',
    );
    return 2;
  }
  const file = JSON.parse(readFileSync(input, 'utf8')) as LoadFile;
  let results: KpiResult[];
  try {
    results = judge(file, await run(binary, file));
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    results = Object.entries(file.kpi).map(([name, spec]) => ({
      id: `load:${name}`,
      title: String(spec.title),
      passed: false,
      detail: `Lauf abgebrochen: ${reason}`,
    }));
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
