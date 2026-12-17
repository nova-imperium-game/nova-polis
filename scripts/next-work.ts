// Next work: a fixed priority order of the requirement issues (owner,
// 2026-12-16, voice call). The fetch is the only part that touches the
// network; the selection is a pure function: same requirement files and same
// issues give the same output, whatever order they come in.
//
// Input: okf/requirements/<folder>/<name>.md (front matter keys x-polis-id,
// x-polis-system, x-polis-issue, optional x-polis-blocks, x-polis-size,
// x-polis-hand-state) and the GitHub issues with the label `anforderung`.
//
// Order, each tier only breaks ties of the one before:
//   1. study requirements before requirements from conversations (group Sys)
//   2. requirements that block more open requirements first
//   3. systems that are already being built first (issues `status: in arbeit`)
//   4. smaller first (S, M, L; x-polis-size, else estimated from the body)
//   5. the requirement id, by code unit
// Left out: closed issues, `status: in arbeit`, hand states, and
// requirements without an issue labelled `anforderung`.
//
//   node scripts/next-work.ts [--json] [--system <name>]
//        [--max-per-bundle <n>] [--issues <file.json>] [--root <dir>]
//
// Exit 0 ok, 1 invalid requirement files (lines `FEHLER: ...`), 2 bad flags.
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { parse } from 'yaml';

export type Size = 'S' | 'M' | 'L';
export type Req = {
  id: string;
  group: string;
  system: string;
  issue: number;
  title: string;
  blocks: string[];
  size: Size;
  sizeSource: 'declared' | 'estimated';
  handState: string | null;
};
export type Issue = {
  number: number;
  state: 'open' | 'closed';
  labels: string[];
  title: string;
};
export type Item = {
  rank: number;
  id: string;
  issue: number;
  system: string;
  size: Size;
  group: string;
  title: string;
  blockedCount: number;
  systemActive: number;
};
export type Plan = {
  items: Item[];
  bundles: { system: string; items: Item[] }[];
  skipped: { id: string; reason: string }[];
};
export type Io = {
  read: (file: string) => string;
  list: (dir: string) => string[];
  fetchIssues: () => Issue[];
  write: (text: string) => void;
};

const LABEL_REQUIREMENT = 'anforderung';
const LABEL_ACTIVE = 'status: in arbeit';
const DEFAULT_ROOT = 'okf/requirements';
const DEFAULT_BUNDLE = 10;
const SIZES: Size[] = ['S', 'M', 'L'];
const SMALL_LINES = 3;
const MEDIUM_LINES = 10;

const sizeRank = (size: Size) => SIZES.indexOf(size);
const compare = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

export function parseRequirement(file: string, source: string): Req {
  const text = source.replace(/\r\n/g, '\n');
  const fail = (why: string): never => {
    throw new Error(`${file}: ${why}`);
  };
  if (!text.startsWith('---\n')) return fail('front matter fehlt');
  const close = /\n---[ \t]*(\n|$)/.exec(text.slice(3));
  const end = close ? close.index + 3 : -1;
  if (end < 0) return fail('front matter nicht geschlossen');
  let data: unknown;
  try {
    data = parse(text.slice(4, end));
  } catch (error) {
    return fail(`front matter ungültig (${(error as Error).message})`);
  }
  if (data === null || typeof data !== 'object')
    return fail('front matter leer');
  const head = data as Record<string, unknown>;
  const id = head['x-polis-id'];
  if (typeof id !== 'string' || id === '') return fail('x-polis-id fehlt');
  const system = head['x-polis-system'];
  if (typeof system !== 'string' || system === '') {
    return fail('x-polis-system fehlt');
  }
  const issue = head['x-polis-issue'];
  if (typeof issue !== 'number' || !Number.isInteger(issue) || issue < 1) {
    return fail('x-polis-issue ist keine ganze Zahl');
  }
  const blocks = head['x-polis-blocks'] ?? [];
  if (!Array.isArray(blocks) || !blocks.every((b) => typeof b === 'string')) {
    return fail('x-polis-blocks ist keine Liste von ids');
  }
  const declared = head['x-polis-size'];
  if (declared !== undefined && !SIZES.includes(declared as Size)) {
    return fail('x-polis-size ist nicht S, M oder L');
  }
  const hand = head['x-polis-hand-state'];
  if (hand !== undefined && hand !== null && typeof hand !== 'string') {
    return fail('x-polis-hand-state ist kein Text');
  }
  const lines = text
    .slice(end + '\n---\n'.length)
    .split('\n')
    .filter((line) => line.trim() !== '').length;
  const estimated: Size =
    lines <= SMALL_LINES ? 'S' : lines <= MEDIUM_LINES ? 'M' : 'L';
  return {
    id,
    group: id.startsWith('§') ? '§' : id.split('/')[0],
    system,
    issue,
    title: typeof head.title === 'string' ? head.title : id,
    blocks: [...(blocks as string[])],
    size: (declared as Size | undefined) ?? estimated,
    sizeSource: declared === undefined ? 'estimated' : 'declared',
    handState: typeof hand === 'string' && hand !== '' ? hand : null,
  };
}

export function validate(reqs: Req[]): string[] {
  const errors: string[] = [];
  const byId = new Map<string, Req>();
  const byIssue = new Map<number, Req>();
  for (const r of reqs) {
    if (byId.has(r.id)) errors.push(`doppelte id ${r.id}`);
    byId.set(r.id, r);
    const other = byIssue.get(r.issue);
    if (other) {
      errors.push(`Issue #${r.issue} doppelt: ${other.id} und ${r.id}`);
    }
    byIssue.set(r.issue, r);
  }
  const edges = new Map<string, string[]>();
  for (const r of byId.values()) {
    const next: string[] = [];
    for (const target of r.blocks) {
      if (target === r.id) {
        errors.push(`${r.id} blockiert sich selbst`);
      } else if (!byId.has(target)) {
        errors.push(`${r.id} blockiert unbekannte id ${target}`);
      } else {
        next.push(target);
      }
    }
    edges.set(r.id, next);
  }
  for (const group of components(edges)) {
    if (group.length > 1) {
      errors.push(
        `Zyklus in x-polis-blocks: ${group.sort(compare).join(', ')}`,
      );
    }
  }
  return errors.sort(compare);
}

// Strongly connected components (Tarjan, iterative).
function components(edges: Map<string, string[]>): string[][] {
  const index = new Map<string, number>();
  const low = new Map<string, number>();
  const onStack = new Set<string>();
  const stack: string[] = [];
  const found: string[][] = [];
  let counter = 0;
  for (const root of [...edges.keys()].sort(compare)) {
    if (index.has(root)) continue;
    const work: { node: string; next: number }[] = [{ node: root, next: 0 }];
    index.set(root, counter);
    low.set(root, counter++);
    stack.push(root);
    onStack.add(root);
    while (work.length > 0) {
      const frame = work[work.length - 1];
      const targets = edges.get(frame.node) ?? [];
      if (frame.next < targets.length) {
        const target = targets[frame.next++];
        if (!index.has(target)) {
          index.set(target, counter);
          low.set(target, counter++);
          stack.push(target);
          onStack.add(target);
          work.push({ node: target, next: 0 });
        } else if (onStack.has(target)) {
          low.set(
            frame.node,
            Math.min(low.get(frame.node)!, index.get(target)!),
          );
        }
        continue;
      }
      work.pop();
      const parent = work[work.length - 1];
      if (parent) {
        low.set(
          parent.node,
          Math.min(low.get(parent.node)!, low.get(frame.node)!),
        );
      }
      if (low.get(frame.node) === index.get(frame.node)) {
        const group: string[] = [];
        let member: string;
        do {
          member = stack.pop()!;
          onStack.delete(member);
          group.push(member);
        } while (member !== frame.node);
        found.push(group);
      }
    }
  }
  return found;
}

export function select(
  reqs: Req[],
  issues: Issue[],
  opts: { maxPerBundle?: number } = {},
): Plan {
  const cap = opts.maxPerBundle ?? DEFAULT_BUNDLE;
  const issueOf = new Map(issues.map((i) => [i.number, i]));
  const skipped: Plan['skipped'] = [];
  const open: Req[] = [];
  const active = new Map<string, number>();
  for (const r of reqs) {
    const issue = issueOf.get(r.issue);
    const labels = issue?.labels ?? [];
    const busy = issue?.state === 'open' && labels.includes(LABEL_ACTIVE);
    if (busy) active.set(r.system, (active.get(r.system) ?? 0) + 1);
    if (!issue || !labels.includes(LABEL_REQUIREMENT)) {
      skipped.push({ id: r.id, reason: 'no issue' });
    } else if (issue.state === 'closed') {
      skipped.push({ id: r.id, reason: 'closed' });
    } else if (busy) {
      skipped.push({ id: r.id, reason: 'in arbeit' });
    } else if (r.handState !== null) {
      skipped.push({ id: r.id, reason: 'hand-state' });
    } else {
      open.push(r);
    }
  }
  skipped.sort((a, b) => compare(a.id, b.id));
  const selectable = new Set(open.map((r) => r.id));
  const items = open
    .map((r) => ({
      r,
      blockedCount: new Set(r.blocks.filter((b) => selectable.has(b))).size,
      systemActive: active.get(r.system) ?? 0,
    }))
    .sort(
      (a, b) =>
        Number(a.r.group === 'Sys') - Number(b.r.group === 'Sys') ||
        b.blockedCount - a.blockedCount ||
        b.systemActive - a.systemActive ||
        sizeRank(a.r.size) - sizeRank(b.r.size) ||
        compare(a.r.id, b.r.id),
    )
    .map(({ r, blockedCount, systemActive }, at): Item => ({
      rank: at + 1,
      id: r.id,
      issue: r.issue,
      system: r.system,
      size: r.size,
      group: r.group,
      title: r.title,
      blockedCount,
      systemActive,
    }));
  const bundles: Plan['bundles'] = [];
  for (const item of items) {
    let bundle = bundles.find((b) => b.system === item.system);
    if (!bundle) {
      bundle = { system: item.system, items: [] };
      bundles.push(bundle);
    }
    if (bundle.items.length < cap) bundle.items.push(item);
  }
  return { items, bundles, skipped };
}

export function renderTable(plan: Plan): string {
  const lines = ['Rang | Issue | Größe | Anforderung | Titel'];
  for (const bundle of plan.bundles) {
    lines.push('', `== ${bundle.system} ==`);
    for (const i of bundle.items) {
      lines.push(`${i.rank} | #${i.issue} | ${i.size} | ${i.id} | ${i.title}`);
    }
  }
  return `${lines.join('\n')}\n`;
}

function listMarkdown(dir: string): string[] {
  return readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile() && e.name.endsWith('.md'))
    .map((e) => path.relative(dir, path.join(e.parentPath, e.name)))
    .sort(compare);
}

function fetchIssues(): Issue[] {
  const out = execFileSync(
    'gh',
    [
      'api',
      '--paginate',
      '--slurp',
      '-X',
      'GET',
      'repos/nova-imperium-game/nova-polis/issues',
      '-f',
      `labels=${LABEL_REQUIREMENT}`,
      '-f',
      'state=all',
      '-f',
      'per_page=100',
    ],
    { encoding: 'utf8', maxBuffer: 1 << 28 },
  );
  return normalize((JSON.parse(out) as unknown[]).flat());
}

function normalize(raw: unknown): Issue[] {
  return (raw as Record<string, unknown>[]).map((i) => ({
    number: i.number as number,
    // gh issue list --json prints OPEN/CLOSED, the REST API open/closed.
    state: String(i.state).toLowerCase() as 'open' | 'closed',
    title: String(i.title ?? ''),
    labels: ((i.labels ?? []) as (string | { name: string })[]).map((l) =>
      typeof l === 'string' ? l : l.name,
    ),
  }));
}

export function main(argv: string[], io: Io): number {
  let json = false;
  let system: string | null = null;
  let cap = DEFAULT_BUNDLE;
  let issuesFile: string | null = null;
  let root = DEFAULT_ROOT;
  const value = (at: number) => (at < argv.length ? argv[at] : null);
  for (let at = 0; at < argv.length; at++) {
    const flag = argv[at];
    if (flag === '--json') {
      json = true;
      continue;
    }
    const given = value(at + 1);
    if (given === null || given.startsWith('--') || given === '') return 2;
    at++;
    if (flag === '--system') system = given;
    else if (flag === '--issues') issuesFile = given;
    else if (flag === '--root') root = given.replace(/\/+$/, '');
    else if (flag === '--max-per-bundle') {
      if (!/^[1-9][0-9]*$/.test(given)) return 2;
      cap = Number(given);
    } else return 2;
  }
  const reqs: Req[] = [];
  const errors: string[] = [];
  for (const rel of io.list(root).sort(compare)) {
    if (path.basename(rel) === 'index.md') continue;
    try {
      reqs.push(parseRequirement(`${root}/${rel}`, io.read(`${root}/${rel}`)));
    } catch (error) {
      errors.push((error as Error).message);
    }
  }
  errors.push(...validate(reqs));
  if (errors.length > 0) {
    for (const e of errors) io.write(`FEHLER: ${e}\n`);
    return 1;
  }
  const issues =
    issuesFile === null
      ? io.fetchIssues()
      : normalize(JSON.parse(io.read(issuesFile)));
  const plan = select(reqs, issues, { maxPerBundle: cap });
  if (system !== null) {
    plan.bundles = plan.bundles.filter((b) => b.system === system);
    plan.items = plan.items.filter((i) => i.system === system);
  }
  io.write(json ? `${JSON.stringify(plan, null, 2)}\n` : renderTable(plan));
  return 0;
}

if (process.argv[1] && import.meta.filename === path.resolve(process.argv[1])) {
  process.exitCode = main(process.argv.slice(2), {
    read: (file) => readFileSync(file, 'utf8'),
    list: listMarkdown,
    fetchIssues,
    write: (text) => process.stdout.write(text),
  });
}
