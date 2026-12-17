import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  main,
  parseRequirement,
  renderTable,
  select,
  validate,
} from './next-work.ts';

type Req = ReturnType<typeof parseRequirement>;
type Issue = {
  number: number;
  state: 'open' | 'closed';
  labels: string[];
  title: string;
};
type Plan = ReturnType<typeof select>;

// ---------- builders ----------

const doc = (head: string, body = 'Eine Zeile.\n') =>
  `---\ntype: requirement\n${head}\n---\n\n${body}`;

const head = (over: Record<string, string | null> = {}) => {
  const base: Record<string, string | null> = {
    title: 'Tore prüfen',
    'x-polis-id': 'Z/Z68',
    'x-polis-system': 'Tore und Ordal',
    'x-polis-issue': '68',
    ...over,
  };
  return Object.entries(base)
    .filter(([, v]) => v !== null)
    .map(([k, v]) => `${k}: ${v}`)
    .join('\n');
};

const groupOf = (id: string) => (id.startsWith('§') ? '§' : id.split('/')[0]);

let nextIssue = 1000;
const req = (id: string, over: Partial<Req> = {}): Req => ({
  id,
  group: groupOf(id),
  system: 'A',
  issue: nextIssue++,
  title: `T ${id}`,
  blocks: [],
  size: 'M',
  sizeSource: 'declared',
  handState: null,
  ...over,
});

const iss = (
  r: Req,
  extra: string[] = [],
  state: 'open' | 'closed' = 'open',
): Issue => ({
  number: r.issue,
  state,
  labels: ['anforderung', `system: ${r.system}`, ...extra],
  title: r.title,
});

const ids = (p: Plan) => p.items.map((i) => i.id);
const order = (reqs: Req[], issues = reqs.map((r) => iss(r))) =>
  ids(select(reqs, issues));

const shuffle = <T>(xs: T[], seed: number): T[] => {
  const a = [...xs];
  let s = seed;
  for (let i = a.length - 1; i > 0; i--) {
    s = (s * 1103515245 + 12345) % 2147483648;
    const j = s % (i + 1);
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
};

// ---------- parseRequirement ----------

test('parseRequirement reads all declared fields', () => {
  const r = parseRequirement(
    'Z/z68.md',
    doc(
      head({
        'x-polis-blocks': '["Z/Z69", "Sys/Piraten und Geleit"]',
        'x-polis-size': 'L',
        'x-polis-hand-state': 'prozess',
      }),
    ),
  );
  assert.deepEqual(r, {
    id: 'Z/Z68',
    group: 'Z',
    system: 'Tore und Ordal',
    issue: 68,
    title: 'Tore prüfen',
    blocks: ['Z/Z69', 'Sys/Piraten und Geleit'],
    size: 'L',
    sizeSource: 'declared',
    handState: 'prozess',
  });
});

test('parseRequirement: defaults and groups of different id forms', () => {
  const p = (id: string) =>
    parseRequirement('x.md', doc(head({ 'x-polis-id': `"${id}"` })));
  const r = p('Kat/L-01');
  assert.equal(r.group, 'Kat');
  assert.deepEqual(r.blocks, []);
  assert.equal(r.handState, null);
  assert.equal(p('Sys/Piraten und Geleit').group, 'Sys');
  assert.equal(p('Sys/Piraten und Geleit').id, 'Sys/Piraten und Geleit');
  assert.equal(p('§84').group, '§');
  assert.equal(p('§84').id, '§84');
});

test('parseRequirement estimates size from non-empty body lines', () => {
  const sized = (n: number, blanks = true) => {
    const lines = Array.from({ length: n }, (_, i) => `Zeile ${i}`);
    const body = lines.join(blanks ? '\n\n   \n' : '\n') + '\n\n';
    return parseRequirement('x.md', doc(head(), body));
  };
  assert.equal(sized(0).size, 'S');
  assert.equal(sized(1).size, 'S');
  assert.equal(sized(3).size, 'S');
  assert.equal(sized(4).size, 'M');
  assert.equal(sized(10).size, 'M');
  assert.equal(sized(10, false).size, 'M');
  assert.equal(sized(11).size, 'L');
  assert.equal(sized(11, false).size, 'L');
  assert.equal(sized(3).sizeSource, 'estimated');
});

test('parseRequirement: declared size wins over body length', () => {
  const body = Array.from({ length: 20 }, () => 'x').join('\n');
  const r = parseRequirement('x.md', doc(head({ 'x-polis-size': 'S' }), body));
  assert.equal(r.size, 'S');
  assert.equal(r.sizeSource, 'declared');
});

test('parseRequirement refuses broken files, naming the file', () => {
  const bad: [string, string][] = [
    ['no-fm.md', 'Nur Text, keine Front Matter.\n'],
    ['no-id.md', doc(head({ 'x-polis-id': null }))],
    ['no-system.md', doc(head({ 'x-polis-system': null }))],
    ['no-issue.md', doc(head({ 'x-polis-issue': null }))],
    ['float-issue.md', doc(head({ 'x-polis-issue': '1.5' }))],
    ['text-issue.md', doc(head({ 'x-polis-issue': 'abc' }))],
    ['xl.md', doc(head({ 'x-polis-size': 'XL' }))],
    ['lower.md', doc(head({ 'x-polis-size': 's' }))],
    ['blocks-str.md', doc(head({ 'x-polis-blocks': 'Z/Z69' }))],
    ['blocks-num.md', doc(head({ 'x-polis-blocks': '[1, 2]' }))],
  ];
  for (const [file, text] of bad) {
    assert.throws(
      () => parseRequirement(file, text),
      (e: unknown) => e instanceof Error && e.message.includes(file),
      file,
    );
  }
});

// ---------- validate ----------

test('validate accepts a consistent set, including a diamond', () => {
  assert.deepEqual(validate([]), []);
  assert.deepEqual(
    validate([
      req('Z/A', { blocks: ['Z/B', 'Z/C'] }),
      req('Z/B', { blocks: ['Z/D'] }),
      req('Z/C', { blocks: ['Z/D'] }),
      req('Z/D'),
    ]),
    [],
  );
});

test('validate reports a duplicate id', () => {
  const errs = validate([req('Z/A'), req('Z/A'), req('Z/B')]);
  assert.equal(errs.length, 1);
  assert.match(errs[0], /Z\/A/);
});

test('validate reports a duplicate issue number', () => {
  const errs = validate([req('Z/A', { issue: 7 }), req('Z/B', { issue: 7 })]);
  assert.equal(errs.length, 1);
  assert.match(errs[0], /\b7\b/);
});

test('validate reports blocks naming an unknown id', () => {
  const errs = validate([req('Z/A', { blocks: ['Z/Nope'] }), req('Z/B')]);
  assert.equal(errs.length, 1);
  assert.match(errs[0], /Z\/Nope/);
});

test('validate reports a requirement blocking itself', () => {
  const errs = validate([req('Z/Self', { blocks: ['Z/Self'] }), req('Z/B')]);
  assert.ok(errs.length >= 1);
  assert.ok(errs.every((e) => e.includes('Z/Self')));
});

test('validate reports a cycle with all its ids, but not bystanders', () => {
  const errs = validate([
    req('Z/A', { blocks: ['Z/B'] }),
    req('Z/B', { blocks: ['Z/C'] }),
    req('Z/C', { blocks: ['Z/A'] }),
    req('Z/X', { blocks: ['Z/A'] }),
  ]);
  assert.ok(errs.length >= 1);
  const all = errs.join('\n');
  for (const id of ['Z/A', 'Z/B', 'Z/C']) assert.ok(all.includes(id), id);
  assert.ok(!all.includes('Z/X'));
});

// ---------- select: skipping ----------

test('select skips with exact reasons, sorted by id', () => {
  const ok = req('Z/OK');
  const closed = req('Z/E');
  const working = req('Z/D');
  const hand = req('Z/C', { handState: 'verworfen' });
  const missing = req('Z/B');
  const unlabeled = req('Z/A');
  const issues = [
    iss(ok),
    iss(closed, [], 'closed'),
    iss(working, ['status: in arbeit']),
    iss(hand),
    { ...iss(unlabeled), labels: [`system: ${unlabeled.system}`] },
  ];
  const plan = select([ok, closed, working, hand, missing, unlabeled], issues);
  assert.deepEqual(ids(plan), ['Z/OK']);
  assert.deepEqual(plan.skipped, [
    { id: 'Z/A', reason: 'no issue' },
    { id: 'Z/B', reason: 'no issue' },
    { id: 'Z/C', reason: 'hand-state' },
    { id: 'Z/D', reason: 'in arbeit' },
    { id: 'Z/E', reason: 'closed' },
  ]);
});

test('select keeps accepted/rejected-labelled open issues selectable', () => {
  const r = req('Z/A');
  const plan = select([r], [iss(r, ['status: abgenommen'])]);
  assert.deepEqual(ids(plan), ['Z/A']);
  assert.deepEqual(plan.skipped, []);
});

// ---------- select: order ----------

test('tier 1: study requirements come before Sys, whatever else', () => {
  const sys = req('Sys/A', {
    size: 'S',
    system: 'Hot',
    blocks: ['Z/Y', 'Z/W'],
  });
  const busy = req('Z/Busy', { system: 'Hot' });
  const z = req('Z/Z', { size: 'L', system: 'Cold' });
  const y = req('Z/Y', { size: 'L', system: 'Cold' });
  const w = req('Z/W', { size: 'L', system: 'Cold' });
  const reqs = [sys, busy, z, y, w];
  const issues = reqs.map((r) =>
    iss(r, r === busy ? ['status: in arbeit'] : []),
  );
  const o = order(reqs, issues);
  assert.equal(o.at(-1), 'Sys/A');
  assert.equal(o.length, 4);
});

test('tier 1: § and Kat count as study requirements', () => {
  const reqs = [
    req('Sys/A', { size: 'S' }),
    req('§9', { size: 'L' }),
    req('Kat/L-01', { size: 'L' }),
  ];
  assert.deepEqual(order(reqs), ['Kat/L-01', '§9', 'Sys/A']);
});

test('tier 2: more selectable blocked requirements first, beats active/size/id', () => {
  const a = req('Z/A', { size: 'S', system: 'Hot' });
  const busy = req('Z/Busy', { system: 'Hot' });
  const b = req('Z/B', { size: 'L', system: 'Cold', blocks: ['Z/C'] });
  const c = req('Z/C', { size: 'L', system: 'Cold' });
  const reqs = [a, busy, b, c];
  const issues = reqs.map((r) =>
    iss(r, r === busy ? ['status: in arbeit'] : []),
  );
  const plan = select(reqs, issues);
  assert.deepEqual(ids(plan), ['Z/B', 'Z/A', 'Z/C']);
  assert.equal(plan.items[0].blockedCount, 1);
});

test('tier 2: blockedCount counts only blocked requirements still selectable', () => {
  const a = req('Z/A', { blocks: ['Z/X', 'Z/Y', 'Z/Z', 'Z/H'] });
  const b = req('Z/B', { blocks: ['Z/V', 'Z/W'] });
  const x = req('Z/X');
  const y = req('Z/Y');
  const z = req('Z/Z');
  const h = req('Z/H', { handState: 'ersetzt' });
  const v = req('Z/V');
  const w = req('Z/W');
  const reqs = [a, b, x, y, z, h, v, w];
  const issues = [
    iss(a),
    iss(b),
    iss(x, [], 'closed'),
    iss(y, ['status: in arbeit']),
    iss(z),
    iss(h),
    iss(v),
    iss(w),
  ];
  const plan = select(reqs, issues);
  const byId = Object.fromEntries(plan.items.map((i) => [i.id, i]));
  assert.equal(byId['Z/A'].blockedCount, 1);
  assert.equal(byId['Z/B'].blockedCount, 2);
  assert.equal(byId['Z/V'].blockedCount, 0);
  assert.deepEqual(ids(plan).slice(0, 2), ['Z/B', 'Z/A']);
});

test('tier 3: systemActive counts in-arbeit issues of the system, even skipped ones', () => {
  const a = req('Z/A', { size: 'S', system: 'One' });
  const b = req('Z/B', { size: 'L', system: 'Two' });
  const one1 = req('Z/O1', { system: 'One' });
  const two1 = req('Z/T1', { system: 'Two' });
  const two2 = req('Z/T2', { system: 'Two', handState: 'prozess' });
  const reqs = [a, b, one1, two1, two2];
  const stray: Issue = {
    number: 9999,
    state: 'open',
    labels: ['anforderung', 'system: One', 'status: in arbeit'],
    title: 'ohne Anforderung',
  };
  const issues = [
    iss(a),
    iss(b),
    iss(one1, ['status: in arbeit']),
    iss(two1, ['status: in arbeit']),
    iss(two2, ['status: in arbeit']),
    stray,
  ];
  const plan = select(reqs, issues);
  assert.deepEqual(ids(plan), ['Z/B', 'Z/A']);
  assert.equal(plan.items[0].systemActive, 2);
  assert.equal(plan.items[1].systemActive, 1);
});

test('tier 4: smaller size first, beats id', () => {
  const reqs = [
    req('Z/A', { size: 'L' }),
    req('Z/B', { size: 'M' }),
    req('Z/C', { size: 'S' }),
  ];
  assert.deepEqual(order(reqs), ['Z/C', 'Z/B', 'Z/A']);
});

test('tier 5: id by code units, not locale', () => {
  const reqs = ['Z/b', 'Z/B', 'Z/Z9', 'Z/Z10', 'Z/a'].map((id) =>
    req(id, { size: 'M' }),
  );
  assert.deepEqual(order(reqs), ['Z/B', 'Z/Z10', 'Z/Z9', 'Z/a', 'Z/b']);
  const mixed = [req('§1'), req('Z/Z1'), req('Kat/K')];
  assert.deepEqual(order(mixed), ['Kat/K', 'Z/Z1', '§1']);
});

test('items carry consecutive 1-based ranks and exact fields', () => {
  const a = req('Z/A', {
    system: 'S1',
    size: 'S',
    issue: 11,
    title: 'Alpha',
    blocks: ['Z/B'],
  });
  const b = req('Z/B', { system: 'S1', size: 'S', issue: 12, title: 'Beta' });
  const c = req('Z/C', { system: 'S1', size: 'L', issue: 13, title: 'Gamma' });
  const plan = select([c, b, a], [iss(a), iss(b), iss(c)]);
  assert.deepEqual(
    plan.items.map((i) => i.rank),
    [1, 2, 3],
  );
  assert.deepEqual(plan.items[0], {
    rank: 1,
    id: 'Z/A',
    issue: 11,
    system: 'S1',
    size: 'S',
    group: 'Z',
    title: 'Alpha',
    blockedCount: 1,
    systemActive: 0,
  });
});

// ---------- select: bundles ----------

test('bundles: ordered by best item, items in rank order', () => {
  const reqs = [
    req('Z/A1', { system: 'Alpha', size: 'L' }),
    req('Z/A2', { system: 'Alpha', size: 'L' }),
    req('Z/B1', { system: 'Beta', size: 'S' }),
    req('Z/B2', { system: 'Beta', size: 'M' }),
    req('Z/C1', { system: 'Gamma', size: 'M' }),
  ];
  const plan = select(
    reqs,
    reqs.map((r) => iss(r)),
  );
  assert.deepEqual(ids(plan), ['Z/B1', 'Z/B2', 'Z/C1', 'Z/A1', 'Z/A2']);
  assert.deepEqual(
    plan.bundles.map((b) => [b.system, b.items.map((i) => i.id)]),
    [
      ['Beta', ['Z/B1', 'Z/B2']],
      ['Gamma', ['Z/C1']],
      ['Alpha', ['Z/A1', 'Z/A2']],
    ],
  );
  assert.deepEqual(plan.bundles[0].items[0], plan.items[0]);
});

test('bundles: default cap is 10, extra items stay in items', () => {
  const reqs = Array.from({ length: 11 }, (_, i) =>
    req(`Z/N${String(i).padStart(2, '0')}`, { system: 'Big' }),
  );
  const plan = select(
    reqs,
    reqs.map((r) => iss(r)),
  );
  assert.equal(plan.items.length, 11);
  assert.equal(plan.bundles.length, 1);
  assert.deepEqual(
    plan.bundles[0].items.map((i) => i.id),
    ids(plan).slice(0, 10),
  );
  const ten = select(
    reqs.slice(0, 10),
    reqs.slice(0, 10).map((r) => iss(r)),
  );
  assert.equal(ten.bundles[0].items.length, 10);
});

test('bundles: maxPerBundle option caps each bundle', () => {
  const reqs = [
    req('Z/A1', { system: 'Alpha' }),
    req('Z/A2', { system: 'Alpha' }),
    req('Z/A3', { system: 'Alpha' }),
    req('Z/B1', { system: 'Beta' }),
    req('Z/B2', { system: 'Beta' }),
  ];
  const issues = reqs.map((r) => iss(r));
  const one = select(reqs, issues, { maxPerBundle: 1 });
  assert.equal(one.items.length, 5);
  assert.deepEqual(
    one.bundles.map((b) => b.items.map((i) => i.id)),
    [['Z/A1'], ['Z/B1']],
  );
  const two = select(reqs, issues, { maxPerBundle: 2 });
  assert.deepEqual(
    two.bundles.map((b) => b.items.length),
    [2, 2],
  );
});

// ---------- select: determinism ----------

const richSet = () => {
  const reqs = [
    req('Z/A', { system: 'S1', size: 'S', blocks: ['Z/B', 'Sys/P'] }),
    req('Z/B', { system: 'S1', size: 'M' }),
    req('Z/C', { system: 'S2', size: 'M' }),
    req('Z/D', { system: 'S2', size: 'M' }),
    req('Kat/L-01', { system: 'S3', size: 'L', blocks: ['Z/C'] }),
    req('§84', { system: 'S3', size: 'S' }),
    req('Sys/P', { system: 'S1', size: 'S' }),
    req('Sys/Q', { system: 'S2', size: 'L' }),
    req('Z/W', { system: 'S2' }),
    req('Z/H', { system: 'S3', handState: 'ersetzt' }),
    req('Z/M'),
  ];
  const issues = reqs
    .filter((r) => r.id !== 'Z/M')
    .map((r) => iss(r, r.id === 'Z/W' ? ['status: in arbeit'] : []));
  return { reqs, issues };
};

test('select is deterministic under input shuffling', () => {
  const { reqs, issues } = richSet();
  const base = select(reqs, issues);
  for (let seed = 1; seed <= 25; seed++) {
    assert.deepEqual(
      select(shuffle(reqs, seed), shuffle(issues, seed * 7 + 3)),
      base,
      `seed ${seed}`,
    );
  }
});

test('select does not mutate its input', () => {
  const { reqs, issues } = richSet();
  const before = structuredClone({ reqs, issues });
  select(reqs, issues, { maxPerBundle: 1 });
  assert.deepEqual({ reqs, issues }, before);
});

// ---------- renderTable ----------

test('renderTable groups bundle items under system lines', () => {
  const a = req('Z/A', {
    system: 'Alpha',
    size: 'S',
    issue: 21,
    title: 'Erstes',
  });
  const b = req('Z/B', {
    system: 'Alpha',
    size: 'M',
    issue: 22,
    title: 'Zweites',
  });
  const c = req('Z/C', {
    system: 'Beta',
    size: 'L',
    issue: 23,
    title: 'Drittes',
  });
  const d = req('Z/D', {
    system: 'Alpha',
    size: 'L',
    issue: 24,
    title: 'Viertes',
  });
  const plan = select([a, b, c, d], [iss(a), iss(b), iss(c), iss(d)], {
    maxPerBundle: 2,
  });
  const lines = renderTable(plan)
    .split('\n')
    .filter((l) => l.trim() !== '');
  assert.equal(lines[0], 'Rang | Issue | Größe | Anforderung | Titel');
  assert.equal(lines.length, 1 + 2 + 3);
  assert.equal(lines[1], '== Alpha ==');
  assert.equal(lines[4], '== Beta ==');
  const cells = (l: string) => l.split('|').map((c) => c.trim());
  const expect = [
    [lines[2], '1', 21, 'S', 'Z/A', 'Erstes'],
    [lines[3], '2', 22, 'M', 'Z/B', 'Zweites'],
    [lines[5], '3', 23, 'L', 'Z/C', 'Drittes'],
  ] as const;
  for (const [line, rank, issue, size, id, title] of expect) {
    const c = cells(line);
    assert.equal(c.length, 5, line);
    assert.equal(c[0], rank);
    assert.match(c[1], new RegExp(`^#?${issue}$`));
    assert.deepEqual(c.slice(2), [size, id, title]);
  }
  assert.ok(!renderTable(plan).includes('Z/D'));
});

// ---------- main ----------

const files: Record<string, string> = {
  'okf/requirements/z/a.md': doc(
    head({
      title: 'Alpha',
      'x-polis-id': 'Z/A',
      'x-polis-system': 'Eins',
      'x-polis-issue': '1',
      'x-polis-size': 'S',
      'x-polis-blocks': '["Z/B"]',
    }),
  ),
  'okf/requirements/z/b.md': doc(
    head({
      title: 'Beta',
      'x-polis-id': 'Z/B',
      'x-polis-system': 'Eins',
      'x-polis-issue': '2',
      'x-polis-size': 'M',
    }),
  ),
  'okf/requirements/sys/p.md': doc(
    head({
      title: 'Piraten',
      'x-polis-id': 'Sys/Piraten und Geleit',
      'x-polis-system': 'Zwei',
      'x-polis-issue': '3',
      'x-polis-size': 'S',
    }),
  ),
  'okf/requirements/z/index.md': 'Kein Front Matter hier.\n',
  'okf/requirements/index.md': '# Index\n',
};

const ghIssues: Issue[] = [
  {
    number: 1,
    state: 'open',
    labels: ['anforderung', 'system: Eins'],
    title: 'Alpha',
  },
  {
    number: 2,
    state: 'open',
    labels: ['anforderung', 'system: Eins'],
    title: 'Beta',
  },
  {
    number: 3,
    state: 'open',
    labels: ['anforderung', 'system: Zwei'],
    title: 'Piraten',
  },
];

const makeIo = (fs: Record<string, string> = files, issues = ghIssues) => {
  const out: string[] = [];
  const listed: string[] = [];
  let fetched = 0;
  const io = {
    read: (p: string) => {
      if (!(p in fs)) throw new Error(`ENOENT ${p}`);
      return fs[p];
    },
    list: (dir: string) => {
      listed.push(dir);
      const pre = dir.replace(/\/$/, '') + '/';
      return Object.keys(fs)
        .filter((k) => k.startsWith(pre) && k.endsWith('.md'))
        .map((k) => k.slice(pre.length));
    },
    fetchIssues: () => {
      fetched++;
      return issues;
    },
    write: (s: string) => {
      out.push(s);
    },
  };
  return {
    io,
    out: () => out.join(''),
    listed,
    fetched: () => fetched,
  };
};

const expectedPlan = (opts?: { maxPerBundle?: number }) => {
  const reqs = Object.entries(files)
    .filter(([k]) => !k.endsWith('index.md'))
    .map(([k, v]) => parseRequirement(k, v));
  return select(reqs, ghIssues, opts);
};

test('main --json prints the plan, ignores index.md, uses fetchIssues', () => {
  const t = makeIo();
  assert.equal(main(['--json'], t.io), 0);
  assert.equal(t.out(), JSON.stringify(expectedPlan(), null, 2) + '\n');
  assert.deepEqual(t.listed, ['okf/requirements']);
  assert.equal(t.fetched(), 1);
  assert.deepEqual(
    JSON.parse(t.out()).items.map((i: { id: string }) => i.id),
    ['Z/A', 'Z/B', 'Sys/Piraten und Geleit'],
  );
});

test('main defaults to the table', () => {
  const t = makeIo();
  assert.equal(main([], t.io), 0);
  assert.equal(t.out().trim(), renderTable(expectedPlan()).trim());
});

test('main --issues reads issues from a file and never calls fetchIssues', () => {
  const t = makeIo({
    ...files,
    'tmp/issues.json': JSON.stringify(ghIssues),
  });
  t.io.fetchIssues = () => {
    throw new Error('fetchIssues must not be called');
  };
  assert.equal(main(['--issues', 'tmp/issues.json', '--json'], t.io), 0);
  assert.equal(t.out(), JSON.stringify(expectedPlan(), null, 2) + '\n');
});

test('main --issues reads gh issue list output: upper-case state, label objects', () => {
  const gh = ghIssues.map((i) => ({
    ...i,
    state: i.state.toUpperCase(),
    labels: i.labels.map((name) => ({ name })),
  }));
  const t = makeIo({ ...files, 'tmp/issues.json': JSON.stringify(gh) });
  assert.equal(main(['--issues', 'tmp/issues.json', '--json'], t.io), 0);
  assert.equal(t.out(), JSON.stringify(expectedPlan(), null, 2) + '\n');
  const closed = makeIo({
    ...files,
    'tmp/issues.json': JSON.stringify([
      { ...gh[0], state: 'CLOSED' },
      ...gh.slice(1),
    ]),
  });
  assert.equal(main(['--issues', 'tmp/issues.json', '--json'], closed.io), 0);
  assert.ok(
    !(JSON.parse(closed.out()) as Plan).items.some((i) => i.issue === 1),
    'CLOSED is closed',
  );
});

test('main --system keeps only that bundle', () => {
  const t = makeIo();
  assert.equal(main(['--json', '--system', 'Zwei'], t.io), 0);
  const plan = JSON.parse(t.out()) as Plan;
  assert.deepEqual(
    plan.bundles.map((b) => b.system),
    ['Zwei'],
  );
  const table = makeIo();
  assert.equal(main(['--system', 'Eins'], table.io), 0);
  const heads = table
    .out()
    .split('\n')
    .filter((l) => l.startsWith('=='));
  assert.deepEqual(heads, ['== Eins ==']);
});

test('main --max-per-bundle caps bundles', () => {
  const t = makeIo();
  assert.equal(main(['--json', '--max-per-bundle', '1'], t.io), 0);
  assert.equal(
    t.out(),
    JSON.stringify(expectedPlan({ maxPerBundle: 1 }), null, 2) + '\n',
  );
  const plan = JSON.parse(t.out()) as Plan;
  assert.deepEqual(
    plan.bundles.map((b) => b.items.length),
    [1, 1],
  );
});

test('main --root lists another directory', () => {
  const fs = {
    'elsewhere/x/q.md': doc(
      head({
        'x-polis-id': 'Z/Q',
        'x-polis-system': 'Eins',
        'x-polis-issue': '1',
      }),
    ),
  };
  const t = makeIo(fs);
  assert.equal(main(['--json', '--root', 'elsewhere'], t.io), 0);
  assert.deepEqual(t.listed, ['elsewhere']);
  assert.deepEqual(
    (JSON.parse(t.out()) as Plan).items.map((i) => i.id),
    ['Z/Q'],
  );
});

test('main returns 1 and prints only FEHLER lines on validate errors', () => {
  const fs = {
    ...files,
    'okf/requirements/z/dup.md': doc(
      head({
        'x-polis-id': 'Z/A',
        'x-polis-system': 'Eins',
        'x-polis-issue': '9',
      }),
    ),
  };
  const t = makeIo(fs);
  assert.equal(main(['--json'], t.io), 1);
  const lines = t
    .out()
    .split('\n')
    .filter((l) => l !== '');
  assert.ok(lines.length >= 1);
  for (const l of lines) assert.ok(l.startsWith('FEHLER: '), l);
  assert.ok(lines.some((l) => l.includes('Z/A')));
});

test('main returns 2 on bad flags', () => {
  for (const argv of [
    ['--nope'],
    ['--max-per-bundle', 'abc'],
    ['--max-per-bundle'],
    ['--issues'],
    ['--system'],
    ['--root'],
  ]) {
    const t = makeIo();
    assert.equal(main(argv, t.io), 2, argv.join(' '));
  }
});

// ---------- review findings ----------

test('a closed issue that kept its in-arbeit label does not count as active', () => {
  const a = req('A/1', { system: 'X' });
  const b = req('A/2', { system: 'Y' });
  const c = req('A/3', { system: 'Y' });
  const plan = select(
    [a, b, c],
    [iss(a), iss(b), iss(c, ['status: in arbeit'], 'closed')],
  );
  assert.deepEqual(
    plan.items.map((i) => i.id),
    ['A/1', 'A/2'],
  );
});

test('a hand state that is not text is rejected', () => {
  assert.throws(
    () => parseRequirement('x.md', doc(head({ 'x-polis-hand-state': 'true' }))),
    /x\.md/,
  );
});

test('CRLF files and a closing line without newline parse', () => {
  const text = doc(head()).replace(/\n/g, '\r\n');
  assert.equal(parseRequirement('c.md', text).id, 'Z/Z68');
  assert.equal(parseRequirement('d.md', `---\n${head()}\n---`).id, 'Z/Z68');
});
