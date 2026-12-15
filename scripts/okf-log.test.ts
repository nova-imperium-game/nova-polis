import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parseEntry } from './okf-log.ts';

const entry = (head: string) =>
  `---\ntype: log-entry\n${head}\n---\n\nBuilt #150.\n`;

test('an entry with x-polis- keys and an RFC 3339 time', () => {
  const e = parseEntry(
    '2026-12-15-okf.md',
    entry(
      'x-polis-date: 2026-12-15T10:30:00Z\nx-polis-kind: Code\nx-polis-issues: [150]',
    ),
  );
  assert.deepEqual(
    { date: e.date, time: e.time, kind: e.kind, issues: e.issues },
    { date: '2026-12-15', time: '10:30', kind: 'Code', issues: [150] },
  );
});

test('the keys of OKF v0.2 and a time without "Z" are refused', () => {
  assert.throws(
    () =>
      parseEntry(
        '2026-12-15-okf.md',
        entry('date: 2026-12-15T10:30\nkind: Code\nissues: [150]'),
      ),
    /x-polis-date/,
  );
  assert.throws(
    () =>
      parseEntry(
        '2026-12-15-okf.md',
        entry(
          'x-polis-date: 2026-12-15T10:30\nx-polis-kind: Code\nx-polis-issues: [150]',
        ),
      ),
    /x-polis-date/,
  );
});

test('an entry before 2026-11-15 keeps the date only', () => {
  const e = parseEntry(
    '2026-11-14-old.md',
    entry(
      'x-polis-date: 2026-11-14\nx-polis-kind: Docs\nx-polis-issues: [150]',
    ),
  );
  assert.equal(e.time, undefined);
});
