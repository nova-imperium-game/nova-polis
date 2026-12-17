import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  decisionRequirements,
  evaluate,
  fingerprint,
  ideasRequirements,
  parseRatchet,
  ratchetFindings,
  report,
  scenarioTests,
  stateOf,
  tableRequirements,
  testsOf,
  type Requirement,
} from './study-trace.ts';

const IDEAS = [
  '## 1. First',
  'text',
  '## 90. Further mechanics',
  '### Money: credit',
  '* **[V]** **Letters of credit.** A realm borrows.',
  '* **[V]** **Convoy insurance.** The Hanse insures.',
  '### Succession: an extension',
  '* **[V]** Section 76 already has more.',
  '## 91. Smaller',
  '### Rules',
  '* **[V]** **K1 Coarse markets.** One per system.',
  '## 92. Later',
].join('\n');

test('reads the sections and splits sections 90 and 91 into their mechanics', () => {
  assert.deepEqual(
    ideasRequirements(IDEAS).map((item) => item.id),
    [
      '§1',
      '§90/Letters of credit',
      '§90/Convoy insurance',
      '§90/Succession',
      '§91/K1 Coarse markets',
      '§92',
    ],
  );
});

test('reads ids from tables and lists', () => {
  const text = '| Q-01 | **Klassisch.** Mehr | x |\n| S-02 | **Karte** | y |';
  assert.deepEqual(
    tableRequirements(
      text,
      'k.md',
      'Kat',
      /^\| ([QS]-\d+) \| (?:[^|]*\| )?\*\*(.+?)\*\*/,
    ).map((item) => [item.id, item.title]),
    [
      ['Kat/Q-01', 'Klassisch.'],
      ['Kat/S-02', 'Karte'],
    ],
  );
});

test('an [E] line keeps a fingerprint without owner and date', () => {
  assert.equal(
    fingerprint('* **[E]** (owner, 2026-12-05) Politics comes into the game'),
    'Politics comes into the game',
  );
  assert.equal(
    fingerprint('**[E]** (owner, 2026-12-14, #141) Dropped'),
    'Dropped',
  );
  assert.deepEqual(
    decisionRequirements(
      '**[E]** Owner, 2026-12-06: one\nplain\n* **[E]** (owner, 2026-12-05) two\n| D1 | [E] in a table |',
      'okf/features/v3-x.md',
    ).map((item) => [item.id, item.text]),
    [
      ['E/v3-x/1', 'one'],
      ['E/v3-x/2', 'two'],
    ],
  );
});

test('a decision of okf/design keeps its path in the id', () => {
  assert.deepEqual(
    decisionRequirements(
      '* **[E]** (owner, 2026-12-10) four',
      'okf/design/components/dock.md',
    ).map((item) => item.id),
    ['E/design/components/dock/1'],
  );
});

test('a prefix takes every test that starts with it', () => {
  const inventory = ['e2e:u.spec.ts: A x', 'e2e:u.spec.ts: A y', 'sim:z'];
  assert.deepEqual(
    testsOf('r', { muster: ['e2e:u.spec.ts: A '] }, new Map(), inventory),
    ['e2e:u.spec.ts: A x', 'e2e:u.spec.ts: A y'],
  );
  const result = evaluate(
    [requirement('r')],
    [],
    { entries: { r: { muster: ['e2e:none '] } } },
    inventory,
    [],
  );
  assert.deepEqual(result.findings, [
    'Muster trifft keinen Test im Inventar: e2e:none  in r',
  ]);
});

test('a scenario counts for every section it names', () => {
  const inventory = ['e2e:scenarios.spec.ts: Szenario a: A', 'sim:x'];
  const map = scenarioTests(
    [
      { id: 'a', req: ['S1', 'S2'] },
      { id: 'b', req: ['S1'] },
    ],
    inventory,
  );
  assert.deepEqual(map.get('§1'), ['e2e:scenarios.spec.ts: Szenario a: A']);
  assert.deepEqual(map.get('§2'), ['e2e:scenarios.spec.ts: Szenario a: A']);
});

test('the state follows the tests, the gaps and the check', () => {
  const red = new Set(['r']);
  assert.equal(stateOf({}, [], red), 'offen');
  assert.equal(stateOf({}, ['r'], red), 'rot');
  assert.equal(stateOf({}, ['r', 'g'], red), 'teilweise');
  assert.equal(stateOf({}, ['g'], red), 'teilweise');
  assert.equal(stateOf({ geprueft: 'heute' }, ['g'], red), 'grün');
  assert.equal(
    stateOf({ geprueft: 'heute', luecken: ['x'] }, ['g'], red),
    'teilweise',
  );
  assert.equal(stateOf({ status: 'prozess' }, [], red), 'prozess');
});

const requirement = (id: string, text?: string): Requirement => ({
  id,
  group: 'g',
  title: id,
  source: 's',
  text,
});

test('every requirement needs an entry and every entry a requirement', () => {
  const result = evaluate(
    [requirement('a'), requirement('b')],
    [],
    { entries: { a: {}, c: {} } },
    [],
    [],
  );
  assert.deepEqual(result.findings, [
    'Anforderung ohne Eintrag in tests/study-trace.json: b (b)',
    'Eintrag ohne Anforderung in den Quellen: c',
  ]);
  assert.equal(result.open, 1);
});

test('tests must exist, a hand status needs a reason, [E] text must match', () => {
  const result = evaluate(
    [requirement('a'), requirement('b'), requirement('c', 'new text')],
    [],
    {
      entries: {
        a: { tests: ['sim:gone'] },
        b: { status: 'verworfen' },
        c: { text: 'old text' },
      },
    },
    ['sim:here'],
    [],
  );
  assert.deepEqual(result.findings, [
    'Test nicht im Inventar (tests/inventory.txt): sim:gone in a',
    'Status verworfen ohne Grund: b',
    'Text passt nicht mehr zur Quelle, die Liste hat sich verschoben: c ist jetzt „new text“',
  ]);
});

test('the open count is a tight ratchet that only the owner raises', () => {
  assert.deepEqual(ratchetFindings(3, 3, 4, []), []);
  assert.equal(ratchetFindings(3, 4, 4, []).length, 1);
  assert.equal(ratchetFindings(5, 5, 4, []).length, 1);
  assert.deepEqual(ratchetFindings(5, 5, 4, ['owner-review']), []);
  assert.deepEqual(ratchetFindings(5, 5, undefined, []), []);
  assert.equal(parseRatchet('# x\noffen 12\n'), 12);
  assert.equal(parseRatchet(''), undefined);
});

test('the report names states, gaps and tests without a requirement', () => {
  const text = report(
    [requirement('a'), requirement('b')],
    [],
    { entries: { a: { tests: ['sim:x'] }, b: { luecken: ['fehlt'] } } },
    ['sim:x', 'sim:y'],
    new Set(),
    new Map([
      ['a', 'teilweise'],
      ['b', 'offen'],
    ]),
  );
  assert.match(
    text,
    /\| a \| a \| teilweise \| 1 \| Tests grün, Anforderung nicht als Ganzes geprüft \|/,
  );
  assert.match(text, /\| b \| b \| offen \| 0 \| fehlt \|/);
  const escaped = report(
    [requirement('c')],
    [],
    { entries: { c: { luecken: ['a|b\\c'] } } },
    [],
    new Set(),
    new Map([['c', 'offen']]),
  );
  assert.ok(escaped.includes('a\\|b\\\\c'));
  assert.match(text, /## Tests ohne Anforderung \(1\)\n\n\* sim:y/);
});
