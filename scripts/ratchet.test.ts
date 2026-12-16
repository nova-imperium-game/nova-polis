import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  compare,
  magicNumbers,
  missedMutants,
  production,
  readCounts,
  shortNames,
} from './ratchet.ts';

test('tests, comments and strings are not production code', () => {
  const code = production(
    'let tick = 5; // 7\nlet text = "9";\n#[cfg(test)]\nmod tests { let x = 3; }',
    'a.rs',
  );
  assert.deepEqual(magicNumbers(code), ['5']);
});

test('0 and 1 are no magic numbers, suffixes and separators are', () => {
  assert.deepEqual(magicNumbers('a(0, 1, 1_000, 2u64, 0x1F, 3.5, x.0)'), [
    '1_000',
    '2',
    '0x1F',
    '3.5',
  ]);
});

test('short names in Rust and TypeScript', () => {
  assert.deepEqual(
    shortNames(
      'let mut abc = 1; fn go(x: u8, i: u8, long: u8) {} for el in v {}',
      'a.rs',
    ),
    ['abc', 'go', 'x', 'el'],
  );
  assert.deepEqual(
    shortNames(
      'const ab = 1; function ok(name) {} list.map((it) => it)',
      'a.ts',
    ),
    ['ab', 'ok', 'it'],
  );
});

test('a ratchet is tight and only the owner raises it', () => {
  const now = new Map([['a.rs', 2]]);
  assert.deepEqual(compare('m', now, readCounts('a.rs 2'), null, []), []);
  assert.deepEqual(compare('m', now, readCounts('a.rs 3'), null, []), [
    'm: a.rs hat nur noch 2, die Liste sagt 3 (write senkt sie)',
  ]);
  assert.deepEqual(compare('m', now, readCounts('a.rs'), null, []), [
    'm: a.rs hat 2, erlaubt sind 1',
  ]);
  assert.deepEqual(
    compare('m', now, readCounts('a.rs 2'), readCounts('a.rs'), []),
    ['m: a.rs von 1 auf 2 angehoben (nur mit dem Label owner-review)'],
  );
  assert.deepEqual(
    compare('m', now, readCounts('a.rs 2'), readCounts(''), ['owner-review']),
    [],
  );
  assert.deepEqual(
    compare('m', now, readCounts('a.rs 3'), null, [], true),
    [],
    'a partial run (merge queue) may show fewer than listed',
  );
  assert.deepEqual(compare('m', now, readCounts('a.rs'), null, [], true), [
    'm: a.rs hat 2, erlaubt sind 1',
  ]);
});

test('missed mutants are counted per file', () => {
  assert.deepEqual(
    missedMutants(
      'crates/a/src/b.rs:74:73: replace += with -= in play\ncrates/a/src/b.rs:9:1: x\nc.rs:1:1: y\n',
    ),
    new Map([
      ['crates/a/src/b.rs', 2],
      ['c.rs', 1],
    ]),
  );
});

test('a count of world copies may fall but only rise with the owner', () => {
  const now = readCounts('read 9\naction 2');
  const base = readCounts('read 7\naction 2');
  assert.deepEqual(compare('world-copies', now, now, base, []), [
    'world-copies: read von 7 auf 9 angehoben (nur mit dem Label owner-review)',
  ]);
  assert.deepEqual(
    compare('world-copies', now, now, base, ['owner-review']),
    [],
  );
  const lower = readCounts('read 5\naction 2');
  assert.deepEqual(compare('world-copies', lower, lower, base, []), []);
});
