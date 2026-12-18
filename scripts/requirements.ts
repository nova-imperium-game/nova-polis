// The requirements of Nova Polis (owner, 2026-12-16, #179): the content of
// each one is a Markdown file under okf/requirements/ (what it asks, links to
// the study and its OKF context, the tests that check it); its status lives
// in a GitHub issue of its own (label `anforderung`, a system label, status
// labels, part PRs with "Part of #N", the acceptance). A spec is merged on
// main before it is built. The test mapping stays in tests/study-trace/
// (code, outside okf/: tests, muster, luecken); okf/requirements/index.md is
// generated from the files; the board with the status is a report from the
// issues and never a gate (CI stays offline).
//
// Front matter of a requirement (own keys start with "x-polis-", OKF §4.1):
//   x-polis-id           the id of the requirement (§12, Kat/Q-02, Z/Z01, …)
//   x-polis-system       the system it belongs to (a section of the list)
//   x-polis-issue        the number of its GitHub issue (status, board)
//   x-polis-hand-state   verworfen, ersetzt or prozess, with x-polis-reason
//   x-polis-reason       the reason of a hand state
//   x-polis-fingerprint  for an [E] line: the text it must repeat
//   x-polis-source       for a requirement of okf/requirements/system/: who
//                        decided it and where (it has no other source)
//   x-polis-related      for such a requirement: the study requirements it
//                        rests on; without own tests it counts their tests
//
// Status labels of an issue: `status: in arbeit`, `status: abgenommen`
// (the issue is closed then, never by "Closes"), `status: abgelehnt`; a
// closed issue as "not planned" is a hand state.
//
//   node scripts/requirements.ts write   the list from the files
//   node scripts/requirements.ts check   fails when they are not in sync, a
//                                        requirement has no file or no issue
//   node scripts/requirements.ts report  the board from the issues (GitHub
//                                        API; a report, not a gate)
//   node scripts/requirements.ts report --json  one row per requirement:
//                                        tests (green or red), gaps, issue,
//                                        labels, `candidate` for acceptance
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { parseDocument } from 'yaml';
import {
  allRequirements,
  evaluate,
  MATRIX,
  readList,
  readMatrix,
  scenarioTests,
  type Mapping,
  testsOf,
  type Entry,
  type Matrix,
  type Requirement,
  type State,
} from './study-trace.ts';

export const DIR = 'okf/requirements';
/** The index of the folders; each folder has its own generated list. */
export const LIST = `${DIR}/index.md`;
export const listPath = (folder: string): string => `${DIR}/${folder}/index.md`;
const INVENTORY = 'tests/inventory.txt';
const RED_LIST = 'tests/red-list.txt';
const X = 'x-polis-';

/** The folder of a requirement by the group of its id. */
const FOLDERS: Record<string, string> = {
  '§': 'study',
  Kat: 'catalog',
  Gap: 'gaps',
  Z: 'couplings',
  D: 'design-rules',
  UX: 'ux',
  Frage: 'questions',
  E: 'decisions',
  Sys: 'system',
};

/** The columns of the board, left to right. */
const COLUMNS = [
  'In Arbeit',
  'Offen',
  'Rot',
  'Teilweise',
  'Abgelehnt',
  'Grün',
  'Verworfen, ersetzt, Prozess',
] as const;
export type Column = (typeof COLUMNS)[number];

/** The status of a requirement's issue, as the report reads it. */
export interface IssueStatus {
  open: boolean;
  labels: string[];
}

/** The column of a requirement from its test state and its issue. */
export function columnOf(state: State, issue?: IssueStatus): Column {
  const labels = issue?.labels ?? [];
  if (['verworfen', 'ersetzt', 'prozess'].includes(state))
    return 'Verworfen, ersetzt, Prozess';
  // grün needs the acceptance (the report sets it from the label) and
  // green tests; an accepted requirement whose tests turned red falls back.
  if (state === 'grün') return 'Grün';
  if (labels.includes('status: abgelehnt')) return 'Abgelehnt';
  if (labels.includes('status: in arbeit')) return 'In Arbeit';
  if (state === 'rot') return 'Rot';
  if (state === 'offen') return 'Offen';
  return 'Teilweise';
}

/** One requirement file as read. */
export interface RequirementFile {
  file: string;
  id: string;
  title: string;
  system: string;
  issue?: number;
  entry: Entry;
  related: string[];
  fields: Record<string, unknown>;
  front: string;
  body: string;
}

const group = (id: string): string =>
  id.startsWith('§') ? '§' : id.split('/')[0];

/** The file name of a requirement: its id in lower case, safe for a path. */
const slug = (text: string): string =>
  text
    .replace(/^§/, 's')
    .toLowerCase()
    .normalize('NFKD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/ß/g, 'ss')
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '');

export function fileOf(id: string): string {
  const folder = FOLDERS[group(id)] ?? 'other';
  return `${DIR}/${folder}/${slug(id)}.md`;
}

/** The mapping file of a system: one per system, so system PRs do not collide. */
export const mappingOf = (system: string): string =>
  `${MATRIX}/${slug(system) || 'ohne-system'}.json`;

const list = (value: unknown): string[] | undefined =>
  Array.isArray(value) && value.length ? value.map(String) : undefined;
const text = (value: unknown): string | undefined =>
  typeof value === 'string' && value.trim() ? value : undefined;

/** What a file adds to the matrix: its hand state and fingerprint. */
export function entryOf(fields: Record<string, unknown>): Entry {
  const entry: Entry = {};
  const hand = text(fields[`${X}hand-state`]);
  const reason = text(fields[`${X}reason`]);
  const fingerprint = text(fields[`${X}fingerprint`]);
  if (hand) entry.status = hand as Entry['status'];
  if (reason) entry.grund = reason;
  if (fingerprint) entry.text = fingerprint;
  return entry;
}

/** Keys of the test mapping (tests/study-trace/) that belong into the file (#179). */
const FILE_KEYS = ['status', 'grund', 'text', 'geprueft'] as const;
/** Keys of a file that belong into the matrix or the issue (#179). */
const FOREIGN_KEYS = [
  'tests',
  'patterns',
  'gaps',
  'checked',
  'acceptance',
  'state',
  'thread',
];

/** Split a file into its front matter (parsed) and its body. */
export function split(raw: string): {
  fields: Record<string, unknown>;
  front: string;
  body: string;
} {
  if (!raw.startsWith('---\n')) return { fields: {}, front: '', body: raw };
  const end = raw.indexOf('\n---\n', 3);
  const front = raw.slice(4, end + 1);
  const parsed = parseDocument(front).toJS() as Record<string, unknown> | null;
  return { fields: parsed ?? {}, front, body: raw.slice(end + 5) };
}

function walk(dir: string): string[] {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { withFileTypes: true }).flatMap((d) => {
    const full = `${dir}/${d.name}`;
    if (d.isDirectory()) return walk(full);
    return d.name.endsWith('.md') && d.name !== 'index.md' ? [full] : [];
  });
}

export function readFiles(): RequirementFile[] {
  return walk(DIR)
    .sort()
    .map((file) => {
      const raw = readFileSync(file, 'utf8');
      const { fields, front, body } = split(raw);
      return {
        file,
        id: String(fields[`${X}id`] ?? ''),
        title: String(fields.title ?? ''),
        system: String(fields[`${X}system`] ?? ''),
        issue: Number.isInteger(fields[`${X}issue`])
          ? (fields[`${X}issue`] as number)
          : undefined,
        entry: entryOf(fields),
        related: list(fields[`${X}related`]) ?? [],
        fields,
        front,
        body,
      };
    });
}

/**
 * The matrix to evaluate: the test mapping of tests/study-trace/ (code,
 * outside okf/, one file per system) with the hand state and fingerprint of
 * each file (okf/). A requirement without an entry is open, not an error.
 */
export function matrixOf(
  requirements: readonly Requirement[],
  files: readonly RequirementFile[],
  mapping: Mapping,
  findings: string[],
): Matrix {
  const mapped = mapping.matrix;
  const byId = new Map(files.map((f) => [f.id, f]));
  for (const [id, file] of mapping.placed) {
    const own = byId.get(id);
    if (own && file !== mappingOf(own.system))
      findings.push(
        `${id} steht in ${file}, gehört nach ${mappingOf(own.system)} (System ${own.system})`,
      );
  }
  const ids = new Set(requirements.map((r) => r.id));
  const entries: Record<string, Entry> = {};
  for (const [id, entry] of Object.entries(mapped.entries)) {
    if (!ids.has(id))
      findings.push(
        `Eintrag in ${MATRIX} ohne Anforderung: ${id} (die Spezifikation muss zuerst auf main sein)`,
      );
    for (const key of FILE_KEYS)
      if (entry[key] !== undefined)
        findings.push(
          `${MATRIX}: ${id} hat „${key}“; Handstatus und Fingerabdruck stehen in ${fileOf(id)}, die Abnahme im Issue`,
        );
  }
  for (const r of requirements) {
    const m = mapped.entries[r.id] ?? {};
    const entry: Entry = {};
    if (m.tests?.length) entry.tests = m.tests;
    if (m.muster?.length) entry.muster = m.muster;
    if (m.luecken?.length) entry.luecken = m.luecken;
    Object.assign(entry, byId.get(r.id)?.entry ?? {});
    entries[r.id] = entry;
  }
  return { entries };
}

const link = (from: string, file: string): string =>
  path.posix.relative(path.posix.dirname(from), file);

const bySystem = (files: readonly RequirementFile[]): string[] =>
  [...new Set(files.map((f) => f.system))].sort((a, b) =>
    a.localeCompare(b, 'de'),
  );
const plain = (title: string): string => title.replace(/[[\]]/g, '');

/** The titles of the folders, in the order of the index. */
const TITLES: Record<string, string> = {
  study: 'Sections of the study ideas (§)',
  catalog: 'Catalogue of requirements (Kat)',
  gaps: 'Gaps of the study (Gap)',
  couplings: 'Couplings (Z)',
  'design-rules': 'Design rules (D)',
  ux: 'UX checks (UX)',
  questions: 'Overview questions (Frage)',
  decisions: 'Decisions of the owner (E)',
  system: 'Functions discussed with the owner (Sys)',
};

const folderOf = (file: string): string =>
  path.posix.basename(path.posix.dirname(file));

/** The index of the folders (generated; a folder per group of ids). */
export function indexOf(folders: readonly string[]): string {
  const lines = [
    '# Anforderungen',
    '',
    'Generated by `node scripts/requirements.ts write` (owner, 2026-12-16, #179); do not edit. Each file of a folder holds what one requirement asks; its status is its GitHub issue (label `anforderung`), and the board of all of them is the report of `node scripts/requirements.ts report` ([Tests first](/architecture/testing.md)).',
    '',
  ];
  for (const folder of Object.keys(TITLES))
    if (folders.includes(folder))
      lines.push(
        `* [${TITLES[folder]}](${folder}/index.md) - the requirements of this group by system, each with its issue`,
      );
  return lines.join('\n');
}

/** The list of the requirements of one folder by system (generated). */
export function listOf(
  folder: string,
  files: readonly RequirementFile[],
): string {
  const mine = files.filter((f) => folderOf(f.file) === folder);
  const lines = [
    `# Anforderungen: ${TITLES[folder] ?? folder}`,
    '',
    'Generated by `node scripts/requirements.ts write` from the files of this folder (owner, 2026-12-16, #179); do not edit.',
    '',
  ];
  for (const sys of bySystem(mine)) {
    const own = mine.filter((f) => f.system === sys);
    lines.push(`## ${sys}`, '');
    for (const f of own)
      lines.push(
        `* [${plain(f.title)}](${link(listPath(folder), f.file)}) - Issue #${f.issue ?? '?'}`,
      );
    lines.push('');
  }
  return lines.join('\n');
}

/** The board: per system the requirements in columns (a report). */
export function board(
  files: readonly RequirementFile[],
  states: Map<string, State>,
  issues: Map<number, IssueStatus>,
): string {
  const column = (f: RequirementFile): Column =>
    columnOf(
      states.get(f.id) ?? 'offen',
      f.issue === undefined ? undefined : issues.get(f.issue),
    );
  const systems = bySystem(files);
  const count = (sys: string, c: Column) =>
    files.filter((f) => f.system === sys && column(f) === c).length;
  const lines = [
    '# Anforderungen: Board',
    '',
    `| System | ${COLUMNS.join(' | ')} | Summe |`,
    `|---|${COLUMNS.map(() => '---:').join('|')}|---:|`,
    ...systems.map(
      (sys) =>
        `| ${sys} | ${COLUMNS.map((c) => count(sys, c)).join(' | ')} | ${files.filter((f) => f.system === sys).length} |`,
    ),
    `| **Alle** | ${COLUMNS.map((c) => systems.reduce((n, s) => n + count(s, c), 0)).join(' | ')} | ${files.length} |`,
    '',
  ];
  for (const sys of systems) {
    lines.push(`## ${sys}`, '');
    for (const c of COLUMNS) {
      const mine = files.filter((f) => f.system === sys && column(f) === c);
      if (!mine.length) continue;
      lines.push(`### ${c} (${mine.length})`, '');
      for (const f of mine)
        lines.push(
          `* #${f.issue ?? '?'} ${plain(f.title)} - ${states.get(f.id) ?? 'offen'}`,
        );
      lines.push('');
    }
  }
  return lines.join('\n');
}

/** A requirement without own tests counts the tests of those it rests on. */
export function inheritTests(
  matrix: Matrix,
  files: readonly RequirementFile[],
  fromScenarios: Map<string, string[]>,
  inventory: readonly string[],
  findings: string[],
): void {
  for (const f of files) {
    if (!f.related.length) continue;
    const entry = matrix.entries[f.id];
    for (const id of f.related)
      if (!(id in matrix.entries))
        findings.push(
          `${f.file}: ${X}related nennt unbekannte Anforderung ${id}`,
        );
    if (entry.tests?.length || entry.muster?.length || entry.status) continue;
    const tests = [
      ...new Set(
        f.related.flatMap((id) =>
          id in matrix.entries
            ? testsOf(id, matrix.entries[id], fromScenarios, inventory)
            : [],
        ),
      ),
    ].sort();
    if (tests.length) entry.tests = tests;
  }
}

/** The findings on the files and the list they generate. */
export function generate(): {
  outputs: Map<string, string>;
  findings: string[];
  files: number;
} {
  const files = readFiles();
  const findings: string[] = [];
  const seen = new Set<string>();
  const issues = new Set<number>();
  for (const f of files) {
    if (!f.id) findings.push(`${f.file}: ohne ${X}id`);
    else if (seen.has(f.id)) findings.push(`${f.file}: ${f.id} doppelt`);
    seen.add(f.id);
    if (!f.system) findings.push(`${f.file}: ohne ${X}system`);
    if (f.id && f.file !== fileOf(f.id))
      findings.push(`${f.file}: gehört nach ${fileOf(f.id)}`);
    for (const key of FOREIGN_KEYS)
      if (f.fields[`${X}${key}`] !== undefined)
        findings.push(
          `${f.file}: ${X}${key} gehört nicht in die Datei (Tests und Lücken in ${MATRIX}, Status und Abnahme ins Issue)`,
        );
    if (f.issue === undefined)
      findings.push(`${f.file}: ohne ${X}issue (Nummer des GitHub-Issues)`);
    else if (issues.has(f.issue))
      findings.push(`${f.file}: Issue #${f.issue} doppelt`);
    else issues.add(f.issue);
  }
  const { requirements } = allRequirements();
  const ids = new Set(requirements.map((r) => r.id));
  for (const r of requirements)
    if (!seen.has(r.id))
      findings.push(
        `Anforderung ohne Datei: ${r.id} (${r.title}), erwartet ${fileOf(r.id)}`,
      );
  for (const f of files)
    if (f.id && !ids.has(f.id))
      findings.push(`${f.file}: ${f.id} steht in keiner Quelle`);
  const outputs = new Map<string, string>();
  const folders = [...new Set(files.map((f) => folderOf(f.file)))].sort();
  for (const folder of folders)
    outputs.set(listPath(folder), `${listOf(folder, files)}\n`);
  outputs.set(LIST, `${indexOf(folders)}\n`);
  return { outputs, findings, files: files.length };
}

/** The issues with label `anforderung`, by number (GitHub REST API). */
export function readIssues(): Map<number, IssueStatus> {
  const repo = process.env.REPO ?? 'nova-imperium-game/nova-polis';
  const issues = new Map<number, IssueStatus>();
  for (let page = 1; ; page++) {
    const raw = execFileSync(
      'gh',
      [
        'api',
        `repos/${repo}/issues?labels=anforderung&state=all&per_page=100&page=${page}`,
      ],
      { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 },
    );
    const batch = JSON.parse(raw) as {
      number: number;
      state: string;
      labels: { name: string }[];
    }[];
    for (const i of batch)
      issues.set(i.number, {
        open: i.state === 'open',
        labels: i.labels.map((l) => l.name),
      });
    if (batch.length < 100) return issues;
  }
}

/** The board from the files, the tests and the issues. */
/** One requirement of the machine-readable report (`report --json`). */
export interface ReportRow {
  id: string;
  file: string;
  issue?: number;
  system: string;
  state: State;
  column: Column;
  labels: string[];
  tests: { id: string; green: boolean }[];
  luecken: string[];
  /** Ready for the acceptance: tests all green, no gap, not accepted, not in work. */
  candidate: boolean;
}

/** The rows of the report: per file its tests, gaps, state and issue. */
export function rowsOf(
  files: readonly RequirementFile[],
  matrix: Matrix,
  states: Map<string, State>,
  issues: Map<number, IssueStatus>,
  testsFor: (id: string) => string[],
  red: ReadonlySet<string>,
): ReportRow[] {
  return files.map((f) => {
    const issue = f.issue === undefined ? undefined : issues.get(f.issue);
    const labels = issue?.labels ?? [];
    const state = states.get(f.id) ?? 'offen';
    const tests = testsFor(f.id).map((id) => ({ id, green: !red.has(id) }));
    const luecken = matrix.entries[f.id]?.luecken ?? [];
    const candidate =
      tests.length > 0 &&
      tests.every((t) => t.green) &&
      !luecken.length &&
      !['verworfen', 'ersetzt', 'prozess'].includes(state) &&
      !labels.includes('status: abgenommen') &&
      !labels.includes('status: in arbeit');
    return {
      id: f.id,
      file: f.file,
      issue: f.issue,
      system: f.system,
      state,
      column: columnOf(state, issue),
      labels,
      tests,
      luecken,
      candidate,
    };
  });
}

export function report(issues: Map<number, IssueStatus>, json = false): string {
  const files = readFiles();
  const { requirements, scenarios } = allRequirements();
  const inventory = readList(readFileSync(INVENTORY, 'utf8'));
  const matrix = matrixOf(requirements, files, readMatrix(MATRIX, []), []);
  inheritTests(
    matrix,
    files,
    scenarioTests(scenarios, inventory),
    inventory,
    [],
  );
  for (const f of files) {
    const issue = f.issue === undefined ? undefined : issues.get(f.issue);
    if (issue?.labels.includes('status: abgenommen') && matrix.entries[f.id])
      matrix.entries[f.id].geprueft = `Issue #${f.issue}`;
  }
  const red = readList(readFileSync(RED_LIST, 'utf8'));
  const { states } = evaluate(requirements, scenarios, matrix, inventory, red);
  if (!json) return board(files, states, issues);
  const fromScenarios = scenarioTests(scenarios, inventory);
  const rows = rowsOf(
    files,
    matrix,
    states,
    issues,
    (id) => testsOf(id, matrix.entries[id] ?? {}, fromScenarios, inventory),
    new Set(red),
  );
  return JSON.stringify(rows, null, 2);
}

function main(args: string[]): number {
  const [command] = args;
  if (command === 'write' || command === 'check') {
    const { outputs, findings, files: count } = generate();
    const stale = [...outputs].filter(
      ([file, content]) =>
        !existsSync(file) || readFileSync(file, 'utf8') !== content,
    );
    if (command === 'write')
      for (const [file, content] of stale) writeFileSync(file, content);
    else
      for (const [file] of stale)
        findings.push(
          `${file} passt nicht zu den Anforderungsdateien: node scripts/requirements.ts write`,
        );
    for (const finding of findings) console.error(`::error::${finding}`);
    console.log(
      `${count} Anforderungsdateien, ${command === 'write' ? `${stale.length} geschrieben` : `${stale.length} nicht im Gleichlauf`}.`,
    );
    return findings.length ? 1 : 0;
  }
  if (command === 'report') {
    if (args.includes('--json')) {
      console.log(report(readIssues(), true));
      return 0;
    }
    const text = report(readIssues());
    const summary = process.env.GITHUB_STEP_SUMMARY;
    if (summary) writeFileSync(summary, `${text}\n`, { flag: 'a' });
    else console.log(text);
    return 0;
  }
  console.error('usage: requirements.ts write|check|report');
  return 2;
}

if (import.meta.url === `file://${process.argv[1]}`)
  process.exitCode = main(process.argv.slice(2));
