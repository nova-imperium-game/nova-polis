import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  board,
  columnOf,
  entryOf,
  fileOf,
  inheritTests,
  indexOf,
  listOf,
  matrixOf,
  rowsOf,
  split,
  type RequirementFile,
} from './requirements.ts';
import type { Matrix, State } from './study-trace.ts';

const file = (
  id: string,
  system: string,
  extra: Partial<RequirementFile> = {},
): RequirementFile => ({
  file: fileOf(id),
  id,
  title: id,
  system,
  entry: {},
  related: [],
  fields: {},
  front: '',
  body: '',
  ...extra,
});

test('a requirement has one file, named after its id, in the folder of its group', () => {
  assert.equal(fileOf('§12'), 'okf/requirements/study/s12.md');
  assert.equal(
    fileOf('§90/Letters of credit of the Hanse'),
    'okf/requirements/study/s90-letters-of-credit-of-the-hanse.md',
  );
  assert.equal(fileOf('Kat/Q-02'), 'okf/requirements/catalog/kat-q-02.md');
  assert.equal(fileOf('Z/Z01'), 'okf/requirements/couplings/z-z01.md');
  assert.equal(
    fileOf('E/design/click-paths/1'),
    'okf/requirements/decisions/e-design-click-paths-1.md',
  );
  assert.equal(
    fileOf('Sys/Bauansicht der Welt 3D'),
    'okf/requirements/system/sys-bauansicht-der-welt-3d.md',
  );
  assert.equal(
    fileOf('Sys/Ehen und Dynastien – groß'),
    'okf/requirements/system/sys-ehen-und-dynastien-gross.md',
  );
});

test('the file gives hand state and fingerprint, the matrix the tests', () => {
  const { fields, body } = split(
    '---\ntype: requirement\nx-polis-id: §1\nx-polis-hand-state: verworfen\nx-polis-reason: Peter\nx-polis-fingerprint: The commander\n---\n\n# §1\n',
  );
  assert.equal(body, '\n# §1\n');
  const entry = entryOf(fields);
  assert.deepEqual(entry, {
    status: 'verworfen',
    grund: 'Peter',
    text: 'The commander',
  });
  const findings: string[] = [];
  const matrix = matrixOf(
    [
      { id: '§1', group: '§', title: '', source: '' },
      { id: '§2', group: '§', title: '', source: '' },
    ],
    [file('§1', 'Karte', { entry })],
    {
      entries: {
        '§1': { tests: ['e2e:a: A'], luecken: ['no 3D'] },
        '§2': { status: 'prozess', grund: 'x' },
        '§9': { tests: ['e2e:a: A'] },
      },
    },
    findings,
  );
  assert.deepEqual(matrix.entries['§1'], {
    tests: ['e2e:a: A'],
    luecken: ['no 3D'],
    status: 'verworfen',
    grund: 'Peter',
    text: 'The commander',
  });
  // §2 keeps no hand state from the matrix: it belongs into the file.
  assert.deepEqual(matrix.entries['§2'], {});
  assert.equal(findings.length, 3);
  assert.match(findings[0], /§2 hat „status“/);
  assert.match(findings[2], /ohne Anforderung: §9/);
});

test('a requirement without tests counts the tests of those it rests on', () => {
  const matrix: Matrix = {
    entries: {
      '§1': { tests: ['e2e:x: A'] },
      '§2': { muster: ['e2e:y: '] },
      'Sys/F': {},
      'Sys/G': { tests: ['e2e:z: C'] },
    },
  };
  const findings: string[] = [];
  inheritTests(
    matrix,
    [
      file('Sys/F', 'Karte', { related: ['§1', '§2', '§9'] }),
      file('Sys/G', 'Karte', { related: ['§1'] }),
    ],
    new Map([['§1', ['e2e:scenarios: S']]]),
    ['e2e:x: A', 'e2e:y: B', 'e2e:z: C', 'e2e:scenarios: S'],
    findings,
  );
  assert.deepEqual(matrix.entries['Sys/F'].tests, [
    'e2e:scenarios: S',
    'e2e:x: A',
    'e2e:y: B',
  ]);
  assert.deepEqual(matrix.entries['Sys/G'].tests, ['e2e:z: C']);
  assert.equal(findings.length, 1);
  assert.match(findings[0], /unbekannte Anforderung §9/);
});

test('a file whose id is in no source does not stop the inheritance', () => {
  const matrix: Matrix = { entries: { '§1': { tests: ['e2e:x: A'] } } };
  const findings: string[] = [];
  inheritTests(
    matrix,
    [file('Sys/Weg', 'Karte', { related: ['§1'] })],
    new Map(),
    ['e2e:x: A'],
    findings,
  );
  assert.deepEqual(findings, []);
  assert.equal(matrix.entries['Sys/Weg'], undefined);
});

test('front matter without its closing line or with CRLF gives no fields', () => {
  for (const raw of [
    '---\nx-polis-id: §1\n# §1\n',
    '---\r\nx-polis-id: §1\r\n---\r\n# §1\r\n',
  ]) {
    const { fields, front, body } = split(raw);
    assert.deepEqual(fields, {});
    assert.equal(front, '');
    assert.equal(body, raw);
  }
});

test('the column follows the tests and the issue; grün needs the acceptance', () => {
  const issue = (...labels: string[]) => ({ open: true, labels });
  assert.equal(columnOf('offen'), 'Offen');
  assert.equal(columnOf('rot', issue('status: in arbeit')), 'In Arbeit');
  assert.equal(columnOf('teilweise', issue('status: abgelehnt')), 'Abgelehnt');
  assert.equal(columnOf('grün', issue('status: abgenommen')), 'Grün');
  // Accepted, but a test turned red: back to its test state.
  assert.equal(columnOf('teilweise', issue('status: abgenommen')), 'Teilweise');
  assert.equal(
    columnOf('verworfen', issue('status: in arbeit')),
    'Verworfen, ersetzt, Prozess',
  );
});

test('the board counts per system; the list links each file and its issue', () => {
  const states = new Map<string, State>([
    ['§1', 'offen'],
    ['§2', 'rot'],
    ['§3', 'grün'],
    ['§4', 'verworfen'],
  ]);
  const files = [
    file('§1', 'Karte', { issue: 201 }),
    file('§2', 'Karte', { issue: 202 }),
    file('§3', 'Handel', { issue: 203 }),
    file('§4', 'Handel', { issue: 204 }),
  ];
  const text = board(
    files,
    states,
    new Map([[202, { open: true, labels: ['status: in arbeit'] }]]),
  );
  assert.match(text, /\| Karte \| 1 \| 1 \| 0 \| 0 \| 0 \| 0 \| 0 \| 2 \|/);
  assert.match(text, /### In Arbeit \(1\)\n\n\* #202 §2 - rot/);
  assert.ok(text.indexOf('## Handel') < text.indexOf('## Karte'));
  const list = listOf('study', files);
  assert.match(list, /## Karte\n\n\* \[§1\]\(s1\.md\) - Issue #201/);
  assert.match(
    indexOf(['study']),
    /\* \[Sections of the study ideas \(§\)\]\(study\/index\.md\)/,
  );
});

test('a candidate for the acceptance has green tests, no gap and no status', () => {
  const files = [
    file('§1', 'Karte', { issue: 1 }),
    file('§2', 'Karte', { issue: 2 }),
    file('§3', 'Karte', { issue: 3 }),
    file('§4', 'Karte', { issue: 4 }),
  ];
  const rows = rowsOf(
    files,
    { entries: { '§3': { luecken: ['no 3D'] } } },
    new Map<string, State>([
      ['§1', 'teilweise'],
      ['§2', 'teilweise'],
      ['§3', 'teilweise'],
      ['§4', 'rot'],
    ]),
    new Map([[2, { open: true, labels: ['status: in arbeit'] }]]),
    (id) => (id === '§4' ? ['e2e:r: R'] : ['e2e:g: G']),
    new Set(['e2e:r: R']),
  );
  assert.deepEqual(
    rows.map((r) => r.candidate),
    [true, false, false, false],
  );
  assert.deepEqual(rows[3].tests, [{ id: 'e2e:r: R', green: false }]);
});
