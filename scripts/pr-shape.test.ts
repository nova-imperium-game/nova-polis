import assert from 'node:assert/strict';
import { test } from 'node:test';
import { counted, judge, mixed } from './pr-shape.ts';

const HOUR = 3_600_000;
const now = Date.parse('2026-12-17T12:00:00Z');

test('lockfiles, generated lists and the update log are not counted', () => {
  assert.equal(counted('Cargo.lock'), false);
  assert.equal(counted('server/package-lock.json'), false);
  assert.equal(counted('tests/red-list.txt'), false);
  assert.equal(counted('tests/red-list/e2e-map.txt'), false);
  assert.equal(counted('tests/inventory/sim.txt'), false);
  assert.equal(counted('tests/study-trace/system.json'), false);
  assert.equal(counted('tests/study-trace.json'), false);
  assert.equal(counted('ratchets/mutants-missed.txt'), false);
  assert.equal(counted('okf/log/2026-12-16-x.md'), false);
  assert.equal(counted('crates/polis-core/src/world.rs'), true);
  assert.equal(counted('okf/features/trade.md'), true);
});

test('more than 1500 changed lines warn, never fail', () => {
  const big = judge({ lines: 1501, firstCommit: now - HOUR, now, labels: [] });
  assert.equal(big.failed, false);
  assert.equal(big.warnings.length, 1);
  const small = judge({
    lines: 1500,
    firstCommit: now - HOUR,
    now,
    labels: [],
  });
  assert.deepEqual(small.warnings, []);
});

test('a first commit older than 24 hours fails, unless the owner allows it', () => {
  const old = judge({
    lines: 10,
    firstCommit: now - 25 * HOUR,
    now,
    labels: [],
  });
  assert.equal(old.failed, true);
  assert.match(old.errors[0]!, /24 h/);
  assert.equal(
    judge({
      lines: 10,
      firstCommit: now - 25 * HOUR,
      now,
      labels: ['owner-review'],
    }).failed,
    false,
  );
  assert.equal(
    judge({ lines: 10, firstCommit: now - 23 * HOUR, now, labels: [] }).failed,
    false,
  );
});

test('no commit of its own is no age', () => {
  assert.equal(
    judge({ lines: 0, firstCommit: null, now, labels: [] }).failed,
    false,
  );
});

test('a pull request changes okf/ or code, never both', () => {
  assert.equal(mixed(['okf/a.md', 'okf/log/x.md']), false);
  assert.equal(mixed(['server/src/a.rs', 'tests/red-list.txt']), false);
  assert.equal(mixed(['okf/a.md', 'server/src/a.rs']), true);
  assert.equal(mixed(['okf/a.md', 'AGENTS.md']), true);
  assert.equal(mixed([]), false);
});

test('a mixed pull request fails, unless the owner allows it', () => {
  const base = {
    lines: 10,
    firstCommit: now - HOUR,
    now,
    labels: [] as string[],
  };
  assert.equal(judge({ ...base, mixed: true }).failed, true);
  assert.match(judge({ ...base, mixed: true }).errors[0]!, /okf/);
  assert.equal(
    judge({ ...base, mixed: true, labels: ['owner-review'] }).failed,
    false,
  );
  assert.equal(judge({ ...base, mixed: false }).failed, false);
});
