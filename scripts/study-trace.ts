// The traceability matrix of the V3 study (owner, 2026-12-14, #141: the
// whole study, checkable as a CI gate, so nothing is forgotten).
//
// Every requirement is read from its source; since #179 each one also has a
// file in okf/requirements/ (its content, hand state and fingerprint; see
// scripts/requirements.ts), and the functions discussed with the owner
// (okf/requirements/system/) are requirements too. tests/study-trace.json
// maps requirements to tests (code, outside okf/): `tests` (ids of
// tests/inventory.txt: e2e, simulation, load), prefixes in `muster`, and
// `luecken`. The scenarios of the study map themselves: a scenario names its
// sections (`req` in studie-v3/metrik/szenarien.js), and its e2e test
// `Szenario <id>: …` counts for each of them.
//
// The state of a requirement follows from its tests and tests/red-list.txt:
//   grün       every test is green, no gap is recorded, and the requirement
//              is accepted (`geprueft`: only the report sets it, from the
//              label `status: abgenommen` of its issue), because a test
//              checks only part of it
//   teilweise  some tests are green, some red, or all green with a gap
//   rot        tests exist, all red (written first, the system is missing)
//   offen      no test yet, or no entry (not an error)
//   verworfen / ersetzt / prozess   set by hand in the file, with a reason
//
// The check fails when
//   * an entry names no requirement (the spec is merged on main first);
//   * an entry names a test that is not in tests/inventory.txt;
//   * a hand status has no reason, or an unknown status;
//   * the text of an [E] requirement no longer matches its source;
//   * more of the requirements that exist on the base are open than on the
//     base and the pull request has no label `owner-review` (a ratchet: open
//     may only shrink; the base is evaluated by its own script in a git
//     worktree, so an okf/-only pull request never needs a file outside
//     okf/).
//
//   node scripts/study-trace.ts check <base-ref>
//   node scripts/study-trace.ts states           the states as JSON
//   node scripts/study-trace.ts report [out.md]  the gap report per source
import { execFileSync } from 'node:child_process';
import {
  existsSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { parseDocument } from 'yaml';
import { inheritTests, matrixOf, readFiles } from './requirements.ts';

export const MATRIX = 'tests/study-trace.json';
/** The ratchet file of the bases before #179. */
export const RATCHET = 'ratchets/study-open.txt';
export const OWNER_LABEL = 'owner-review';
const INVENTORY = 'tests/inventory.txt';
const RED_LIST = 'tests/red-list.txt';
const IDEAS = 'okf/features/v3-study-ideas.md';
const CATALOG = 'anforderungen/v3-anforderungen.md';
const GAPS = 'okf/features/v3-gaps.md';
const FEATURES = 'okf/features';
const DESIGN = 'okf/design';
const DESIGN_SYSTEM = 'okf/features/v3-design-system.md';
const UX_CHECKS = 'okf/design/ux-checks.md';
const METRIK = 'studie-v3/metrik';
/** Requirements without a study source: the owner decided them later (#179). */
const SYSTEM = 'okf/requirements/system';
const SCENARIO_FILE = 'e2e:scenarios.spec.ts';
/** The sections of the ideas that are split into their mechanics. */
const SPLIT_SECTIONS: ReadonlySet<number> = new Set([90, 91]);
/** Characters of an [E] line kept as its fingerprint. */
const FINGERPRINT = 60;

export const HAND_STATES = ['verworfen', 'ersetzt', 'prozess'] as const;
export type State = 'grün' | 'teilweise' | 'rot' | 'offen' | HandState;
type HandState = (typeof HAND_STATES)[number];

/** One requirement as its source names it. */
export interface Requirement {
  id: string;
  group: string;
  title: string;
  source: string;
  /** For [E] lines: the fingerprint the entry must repeat. */
  text?: string;
}

/** One entry of the matrix, as written by hand. */
export interface Entry {
  tests?: string[];
  /** Prefixes: every test of the inventory that starts with one counts. */
  muster?: string[];
  status?: HandState;
  grund?: string;
  text?: string;
  luecken?: string[];
  geprueft?: string;
}

export interface Matrix {
  entries: Record<string, Entry>;
}

/** A scenario or question of the study with the sections it names. */
export interface Scenario {
  id: string;
  req: string[];
}

const squash = (text: string): string => text.replace(/\s+/g, ' ').trim();

export function fingerprint(line: string): string {
  return squash(
    line
      .replace(/^\*\s+/, '')
      .replace(/\*\*\[E\]\*\*\s*/, '')
      .replace(/^\(?owner,? [\d-]+(?: and [\d-]+)?(?:, #\d+)?\)?:?\s*/i, ''),
  )
    .slice(0, FINGERPRINT)
    .trim();
}

/** Sections of the ideas; the split section yields one per mechanic. */
export function ideasRequirements(text: string): Requirement[] {
  const result: Requirement[] = [];
  const lines = text.split('\n');
  let section = 0;
  let sub = '';
  let subHasMechanic = false;
  const closeSub = (): void => {
    if (SPLIT_SECTIONS.has(section) && sub && !subHasMechanic)
      result.push({
        id: `§${section}/${sub}`,
        group: `§${section}`,
        title: sub,
        source: IDEAS,
      });
  };
  for (const line of lines) {
    const head = /^## (\d+)\. (.+)$/.exec(line);
    if (head) {
      closeSub();
      section = Number(head[1]);
      sub = '';
      if (!SPLIT_SECTIONS.has(section))
        result.push({
          id: `§${section}`,
          group: 'Abschnitte',
          title: head[2].trim(),
          source: IDEAS,
        });
      continue;
    }
    if (!SPLIT_SECTIONS.has(section)) continue;
    const third = /^### (.+?)(?::.*)?$/.exec(line);
    if (third) {
      closeSub();
      sub = third[1].trim();
      subHasMechanic = false;
      continue;
    }
    const mechanic = /^\* \*\*\[V\]\*\* \*\*(.+?)\.\*\*/.exec(line);
    if (mechanic && sub) {
      subHasMechanic = true;
      result.push({
        id: `§${section}/${mechanic[1].trim()}`,
        group: `§${section}`,
        title: mechanic[1].trim(),
        source: IDEAS,
      });
    }
  }
  closeSub();
  return result;
}

/** Rows of a table and items of a list whose first cell is an id. */
export function tableRequirements(
  text: string,
  source: string,
  prefix: string,
  pattern: RegExp,
): Requirement[] {
  const result: Requirement[] = [];
  for (const line of text.split('\n')) {
    const match = pattern.exec(line);
    if (!match) continue;
    const title = squash(match[2].replace(/\*\*/g, '')).split(/(?<=\.) /)[0];
    result.push({
      id: `${prefix}/${match[1]}`,
      group: prefix,
      title,
      source,
    });
  }
  return result;
}

/** Every line of a feature page that opens with an [E] of the owner. */
export function decisionRequirements(
  text: string,
  file: string,
): Requirement[] {
  const stem = file.startsWith(`${DESIGN}/`)
    ? file.slice(DESIGN.length - 'design'.length, -'.md'.length)
    : path.basename(file, '.md');
  return text
    .split('\n')
    .filter((line) => /^(\* )?\*\*\[E\]\*\*/.test(line))
    .map((line, index) => ({
      id: `E/${stem}/${index + 1}`,
      group: 'E',
      title: fingerprint(line),
      source: file,
      text: fingerprint(line),
    }));
}

/** Ids of a study script: `id:'Z01'` or the keys of the design rules. */
export function scriptIds(text: string, pattern: RegExp): string[] {
  return [...text.matchAll(pattern)].map((match) => match[1]);
}

const read = (file: string): string => readFileSync(file, 'utf8');

/** All requirements of the study, from their sources. */
export function allRequirements(): {
  requirements: Requirement[];
  scenarios: Scenario[];
} {
  const requireStudy = createRequire(path.resolve(METRIK, 'x.js'));
  const scenarios = requireStudy('./szenarien.js') as Scenario[];
  const questions = requireStudy('./fragen.js') as Scenario[];
  const couplings = read(`${METRIK}/zusammenspiel.js`);
  const features = execFileSync(
    'git',
    ['ls-files', `${FEATURES}/v3-*.md`, `${DESIGN}/*.md`, `${DESIGN}/**/*.md`],
    { encoding: 'utf8' },
  )
    .split('\n')
    .filter((file) => file && file !== IDEAS);
  const catalog = read(CATALOG);
  const gaps = read(GAPS);
  const requirements = [
    ...ideasRequirements(read(IDEAS)),
    ...tableRequirements(
      catalog,
      CATALOG,
      'Kat',
      /^\| ([QSKL]-\d+) \| (?:[^|]*\| )?\*\*(.+?)\*\*/,
    ),
    ...tableRequirements(catalog, CATALOG, 'Kat', /^\* (A\d+): (.+)$/),
    ...tableRequirements(gaps, GAPS, 'Gap', /^\| ([GLA]\d+) \| (.+?) \|/),
    ...[...new Set(scriptIds(couplings, /\{id:'(Z\d+)'/g))].map((id) => ({
      id: `Z/${id}`,
      group: 'Z',
      title:
        new RegExp(`id:'${id}'[^}]*?,t:'([^']+)'`).exec(couplings)?.[1] ?? id,
      source: `${METRIK}/zusammenspiel.js`,
    })),
    ...tableRequirements(
      read(DESIGN_SYSTEM),
      DESIGN_SYSTEM,
      'D',
      /^\| (D\d+) \| (.+?) \|/,
    ),
    ...tableRequirements(
      read(UX_CHECKS),
      UX_CHECKS,
      'UX',
      /^\| (UX\d+) \| (.+?) \|/,
    ),
    ...questions.map((question) => ({
      id: `Frage/${question.id}`,
      group: 'Frage',
      title: (question as Scenario & { q?: string }).q ?? question.id,
      source: `${METRIK}/fragen.js`,
    })),
    ...features.flatMap((file) => decisionRequirements(read(file), file)),
    ...systemRequirements(),
  ];
  return { requirements, scenarios };
}

/** The requirements of okf/requirements/system/: their file is the source. */
export function systemRequirements(): Requirement[] {
  if (!existsSync(SYSTEM)) return [];
  return readdirSync(SYSTEM)
    .filter((name) => name.endsWith('.md') && name !== 'index.md')
    .sort()
    .map((name) => {
      const file = `${SYSTEM}/${name}`;
      const raw = read(file);
      const end = raw.indexOf('\n---\n', 3);
      const fields = (parseDocument(raw.slice(4, end + 1)).toJS() ??
        {}) as Record<string, unknown>;
      const id = String(fields['x-polis-id'] ?? '');
      return {
        id,
        group: 'Sys',
        title: String(fields.title ?? id).replace(`${id} `, ''),
        source: file,
      };
    });
}

/** The ids of a list file: one per line, `#` starts a comment. */
export function readList(text: string): string[] {
  return text
    .split('\n')
    .map((line) => line.replace(/\s+#.*$/, '').trim())
    .filter((line) => line && !line.startsWith('#'));
}

/** The e2e tests of the scenarios that name a section. */
export function scenarioTests(
  scenarios: readonly Scenario[],
  inventory: readonly string[],
): Map<string, string[]> {
  const bySection = new Map<string, string[]>();
  for (const scenario of scenarios) {
    const prefix = `${SCENARIO_FILE}: Szenario ${scenario.id}: `;
    const test = inventory.find((id) => id.startsWith(prefix));
    if (!test) continue;
    for (const section of scenario.req) {
      const key = `§${section.replace(/^S/, '')}`;
      bySection.set(key, [...(bySection.get(key) ?? []), test]);
    }
  }
  return bySection;
}

/** The tests of an entry: its own and those of the scenarios. */
export function testsOf(
  id: string,
  entry: Entry,
  fromScenarios: Map<string, string[]>,
  inventory: readonly string[],
): string[] {
  const matching = (entry.muster ?? []).flatMap((prefix) =>
    inventory.filter((test) => test.startsWith(prefix)),
  );
  return [
    ...new Set([
      ...(fromScenarios.get(id) ?? []),
      ...(entry.tests ?? []),
      ...matching,
    ]),
  ];
}

export function stateOf(
  entry: Entry,
  tests: readonly string[],
  red: ReadonlySet<string>,
): State {
  if (entry.status) return entry.status;
  if (tests.length === 0) return 'offen';
  const redCount = tests.filter((test) => red.has(test)).length;
  if (redCount === 0)
    return entry.geprueft && !entry.luecken?.length ? 'grün' : 'teilweise';
  return redCount === tests.length ? 'rot' : 'teilweise';
}

export interface Evaluation {
  findings: string[];
  states: Map<string, State>;
  open: number;
}

export function evaluate(
  requirements: readonly Requirement[],
  scenarios: readonly Scenario[],
  matrix: Matrix,
  inventory: readonly string[],
  red: readonly string[],
): Evaluation {
  const findings: string[] = [];
  const known = new Set(inventory);
  const redSet = new Set(red);
  const fromScenarios = scenarioTests(scenarios, inventory);
  const ids = new Set<string>();
  const states = new Map<string, State>();
  for (const requirement of requirements) {
    if (ids.has(requirement.id))
      findings.push(`Anforderung doppelt in den Quellen: ${requirement.id}`);
    ids.add(requirement.id);
    // No entry: open, not an error (#179: a spec is merged before its tests).
    const entry = matrix.entries[requirement.id] ?? {};
    if (requirement.text !== undefined && entry.text !== requirement.text)
      findings.push(
        `Text passt nicht mehr zur Quelle, die Liste hat sich verschoben: ${requirement.id} ist jetzt „${requirement.text}“`,
      );
    if (entry.status && !HAND_STATES.includes(entry.status))
      findings.push(`unbekannter Status ${entry.status}: ${requirement.id}`);
    if (entry.status && !entry.grund?.trim())
      findings.push(`Status ${entry.status} ohne Grund: ${requirement.id}`);
    for (const test of entry.tests ?? [])
      if (!known.has(test))
        findings.push(
          `Test nicht im Inventar (${INVENTORY}): ${test} in ${requirement.id}`,
        );
    for (const prefix of entry.muster ?? [])
      if (!inventory.some((test) => test.startsWith(prefix)))
        findings.push(
          `Muster trifft keinen Test im Inventar: ${prefix} in ${requirement.id}`,
        );
    states.set(
      requirement.id,
      stateOf(
        entry,
        testsOf(requirement.id, entry, fromScenarios, inventory),
        redSet,
      ),
    );
  }
  for (const id of Object.keys(matrix.entries))
    if (!ids.has(id))
      findings.push(`Eintrag ohne Anforderung in den Quellen: ${id}`);
  const open = [...states.values()].filter((state) => state === 'offen').length;
  return { findings, states, open };
}

/**
 * The ratchet of open requirements (#179): only the requirements that exist
 * on the base count, so a spec merged on its own (an okf/-only pull request)
 * never trips it. Among them no more may be open than on the base.
 */
export function ratchetFindings(
  states: Map<string, State>,
  base: Map<string, State> | undefined,
  labels: readonly string[],
): string[] {
  if (!base) return [];
  const common = [...base.keys()].filter((id) => states.has(id));
  const before = common.filter((id) => base.get(id) === 'offen').length;
  const now = common.filter((id) => states.get(id) === 'offen');
  if (now.length <= before || labels.includes(OWNER_LABEL)) return [];
  const reopened = now.filter((id) => base.get(id) !== 'offen');
  return [
    `offene Anforderungen ${before} → ${now.length} (wieder offen: ${reopened.join(', ')}): nur der Eigentümer hebt die Ratsche (Label ${OWNER_LABEL})`,
  ];
}

/** The states on the base: its own script run in a worktree of it. */
export function baseStates(ref: string): Map<string, State> | undefined {
  const dir = mkdtempSync(path.join(tmpdir(), 'study-base-'));
  try {
    execFileSync('git', ['worktree', 'add', '--detach', dir, ref], {
      stdio: 'ignore',
    });
    const raw = execFileSync('node', ['scripts/study-trace.ts', 'states'], {
      cwd: dir,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
      maxBuffer: 64 * 1024 * 1024,
    });
    return new Map(Object.entries(JSON.parse(raw) as Record<string, State>));
  } catch {
    return undefined;
  } finally {
    try {
      execFileSync('git', ['worktree', 'remove', '--force', dir], {
        stdio: 'ignore',
      });
    } catch {
      rmSync(dir, { recursive: true, force: true });
    }
  }
}

/** The ratchet before #179: a count in a file on the base. */
export function parseRatchet(text: string): number | undefined {
  const match = /^offen (\d+)$/m.exec(text);
  return match ? Number(match[1]) : undefined;
}

const ORDER: State[] = [
  'offen',
  'rot',
  'teilweise',
  'grün',
  'verworfen',
  'ersetzt',
  'prozess',
];

/** The gap report: per group a table, then the open and deviating items. */
export function report(
  requirements: readonly Requirement[],
  scenarios: readonly Scenario[],
  matrix: Matrix,
  inventory: readonly string[],
  red: ReadonlySet<string>,
  states: Map<string, State>,
): string {
  const fromScenarios = scenarioTests(scenarios, inventory);
  const out: string[] = ['# Studie gegen Umsetzung', ''];
  const count = (list: readonly Requirement[]): string =>
    ORDER.map(
      (state) =>
        `${state} ${list.filter((item) => states.get(item.id) === state).length}`,
    ).join(' · ');
  out.push(`Gesamt ${requirements.length}: ${count(requirements)}`, '');
  const used = new Set<string>();
  const groups = [...new Set(requirements.map((item) => item.group))];
  for (const group of groups) {
    const list = requirements.filter((item) => item.group === group);
    out.push(`## ${group} (${list.length})`, '', count(list), '');
    out.push(
      '| Id | Titel | Stand | Tests | Lücken |',
      '|---|---|---|---|---|',
    );
    for (const item of list) {
      const entry = matrix.entries[item.id] ?? {};
      const tests = testsOf(item.id, entry, fromScenarios, inventory);
      for (const test of tests) used.add(test);
      const unchecked =
        states.get(item.id) === 'teilweise' &&
        !entry.luecken?.length &&
        !tests.some((test) => red.has(test));
      const gaps = [
        ...(entry.grund ? [entry.grund] : []),
        ...(entry.luecken ?? []),
        ...(unchecked
          ? ['Tests grün, Anforderung nicht als Ganzes geprüft']
          : []),
      ];
      const cell = (text: string): string =>
        text.replace(/\\/g, '\\\\').replace(/\|/g, '\\|');
      out.push(
        `| ${item.id} | ${cell(item.title)} | ${states.get(item.id) ?? '?'} | ${tests.length} | ${cell(gaps.join('; '))} |`,
      );
    }
    out.push('');
  }
  const unused = inventory.filter((test) => !used.has(test));
  out.push(`## Tests ohne Anforderung (${unused.length})`, '');
  for (const test of unused) out.push(`* ${test}`);
  out.push('');
  return out.join('\n');
}

function gitShow(ref: string, file: string): string {
  try {
    return execFileSync('git', ['show', `${ref}:${file}`], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
    });
  } catch {
    return '';
  }
}

function load(): Evaluation & {
  requirements: Requirement[];
  scenarios: Scenario[];
  matrix: Matrix;
  inventory: string[];
} {
  const { requirements, scenarios } = allRequirements();
  const inventory = readList(read(INVENTORY));
  const files = readFiles();
  const findings: string[] = [];
  const matrix = matrixOf(
    requirements,
    files,
    JSON.parse(read(MATRIX)) as Matrix,
    findings,
  );
  inheritTests(
    matrix,
    files,
    scenarioTests(scenarios, inventory),
    inventory,
    findings,
  );
  const evaluation = evaluate(
    requirements,
    scenarios,
    matrix,
    inventory,
    readList(read(RED_LIST)),
  );
  return {
    ...evaluation,
    findings: [...findings, ...evaluation.findings],
    requirements,
    scenarios,
    matrix,
    inventory,
  };
}

function main(args: string[]): number {
  const [command, argument] = args;
  if (command === 'check') {
    if (!argument) {
      console.error('usage: study-trace.ts check <base-ref>');
      return 2;
    }
    const state = load();
    const labels = (process.env.PR_LABELS ?? '').split(',');
    const base = baseStates(argument);
    const findings = [...state.findings];
    if (base) findings.push(...ratchetFindings(state.states, base, labels));
    else {
      // The base predates #179: compare with the count it kept in a file,
      // over the requirements its matrix knew (the new ones are open).
      const before = parseRatchet(gitShow(argument, RATCHET));
      const known = Object.keys(
        (JSON.parse(gitShow(argument, MATRIX) || '{"entries":{}}') as Matrix)
          .entries,
      );
      const open = known.filter((id) => state.states.get(id) === 'offen');
      if (
        before !== undefined &&
        open.length > before &&
        !labels.includes(OWNER_LABEL)
      )
        findings.push(
          `offene Anforderungen ${before} → ${open.length}: nur der Eigentümer hebt die Ratsche (Label ${OWNER_LABEL})`,
        );
    }
    const tally = ORDER.map(
      (name) =>
        `${name} ${[...state.states.values()].filter((value) => value === name).length}`,
    ).join(', ');
    console.log(`${state.requirements.length} Anforderungen: ${tally}.`);
    for (const finding of findings) console.error(`::error::${finding}`);
    return findings.length ? 1 : 0;
  }
  if (command === 'states') {
    const state = load();
    console.log(JSON.stringify(Object.fromEntries(state.states)));
    return 0;
  }
  if (command === 'report') {
    const state = load();
    const text = report(
      state.requirements,
      state.scenarios,
      state.matrix,
      state.inventory,
      new Set(readList(read(RED_LIST))),
      state.states,
    );
    if (argument) writeFileSync(argument, text);
    else console.log(text);
    return 0;
  }
  console.error('usage: study-trace.ts check|states|report …');
  return 2;
}

if (import.meta.url === `file://${process.argv[1]}`)
  process.exitCode = main(process.argv.slice(2));
