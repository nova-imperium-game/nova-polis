import assert from 'node:assert/strict';
import { test } from 'node:test';
import { check, readList, readReport, written } from './red-list.ts';

const sim = (id: string, passed: boolean) => ({ id: `sim:${id}`, passed });

test('reads both kinds of report', () => {
  assert.deepEqual(readReport('[{"id":"sim:a","passed":true,"title":"x"}]'), [
    { id: 'sim:a', passed: true },
  ]);
  const playwright = {
    suites: [
      {
        suites: [
          {
            specs: [
              {
                title: 'T',
                file: 'a.spec.ts',
                tests: [
                  { results: [{ status: 'failed' }, { status: 'passed' }] },
                ],
              },
            ],
          },
        ],
      },
    ],
  };
  assert.deepEqual(readReport(JSON.stringify(playwright)), [
    { id: 'e2e:a.spec.ts: T', passed: true },
  ]);
});

test('reads a list with comments', () => {
  assert.deepEqual(readList('# head\nsim:a  # why\n\nsim:b\n'), [
    'sim:a',
    'sim:b',
  ]);
});

test('a red test must be on the list, a green one must leave it', () => {
  const results = [sim('a', false), sim('b', true), sim('c', false)];
  assert.deepEqual(check(results, ['sim:a', 'sim:b'], [], [], []), [
    'grün geworden, von der Rotliste nehmen: sim:b',
    'rot, aber nicht auf der Rotliste: sim:c',
  ]);
  assert.deepEqual(check(results, ['sim:a', 'sim:c'], [], [], []), []);
});

test('an entry needs a test of its kind', () => {
  assert.deepEqual(
    check([sim('a', false)], ['sim:a', 'sim:gone', 'e2e:x: y'], [], [], []),
    ['auf der Rotliste, aber kein solcher Test: sim:gone'],
  );
});

test('an old green test may not turn red without the owner', () => {
  const results = [sim('old', false)];
  assert.deepEqual(check(results, ['sim:old'], ['sim:old'], [], []), [
    'war grün und ist jetzt rot (nur mit dem Label owner-review): sim:old',
  ]);
  assert.deepEqual(
    check(results, ['sim:old'], ['sim:old'], [], ['owner-review']),
    [],
  );
  assert.deepEqual(
    check(results, ['sim:old'], ['sim:old'], ['sim:old'], []),
    [],
  );
});

test('write drops green tests and keeps other kinds', () => {
  const lists = written(
    [sim('a', true), sim('b', false)],
    ['sim:a', 'e2e:x: y'],
    ['e2e:x: y'],
  );
  assert.deepEqual(lists.red, ['e2e:x: y', 'sim:b']);
  assert.deepEqual(lists.inventory, ['e2e:x: y', 'sim:a', 'sim:b']);
});
