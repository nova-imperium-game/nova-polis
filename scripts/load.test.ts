import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import { cookiesOf, judge, type LoadFile, median, quantile } from './load.ts';

const file = JSON.parse(
  readFileSync('tests/load-kpis.json', 'utf8'),
) as LoadFile;

test('the p95 is the nearest rank', () => {
  const samples = Array.from({ length: 100 }, (_, index) => index + 1);
  assert.equal(quantile(samples, 0.95), 95);
  assert.equal(quantile([7], 0.95), 7);
  assert.ok(Number.isNaN(quantile([], 0.95)));
});

test('the shipped file holds 2,000 players and every limit', () => {
  assert.equal(file.run.players, 2000);
  const results = judge(file, [
    {
      actions: [10],
      reads: [10],
      errors: 0,
      takeoverMs: 10,
    },
  ]);
  assert.deepEqual(
    results.map((result) => [result.id, result.passed]),
    [
      ['load:tick', true],
      ['load:actions', true],
      ['load:failover', true],
    ],
  );
});

test('slow answers, errors and a missing takeover fail', () => {
  const results = judge(file, [
    {
      actions: [10_000],
      reads: [],
      errors: 1,
      takeoverMs: null,
    },
  ]);
  assert.ok(results.every((result) => !result.passed));
  assert.match(results[0]!.detail, /keine Messung/);
  assert.match(results[2]!.detail, /keine Übernahme/);
  const errorsOnly = judge(file, [
    {
      actions: [1],
      reads: [1],
      errors: 1,
      takeoverMs: 1,
    },
  ]);
  assert.equal(errorsOnly[1]!.passed, false);
});

test('the median of the runs judges, errors count in every run', () => {
  assert.equal(median([3, 1, 2]), 2);
  assert.equal(median([4, 1, 3, 2]), 3);
  assert.ok(Number.isNaN(median([])));
  const run = (ms: number, errors = 0, takeoverMs: number | null = 10) => ({
    actions: [ms],
    reads: [ms / 2],
    errors,
    takeoverMs,
  });
  const results = judge(file, [run(150), run(749), run(137)]);
  assert.deepEqual(
    results.map((result) => [result.id, result.passed, result.detail]),
    [
      [
        'load:tick',
        true,
        'p95 75 ms im Median von 3 Läufen (75 ms, 375 ms, 69 ms) bei 3 Lesungen',
      ],
      [
        'load:actions',
        true,
        'p95 150 ms im Median von 3 Läufen (150 ms, 749 ms, 137 ms) bei 3 Aktionen, 0 Fehler',
      ],
      [
        'load:failover',
        true,
        'Übernahme nach 10 ms im Median von 3 Läufen (10 ms, 10 ms, 10 ms)',
      ],
    ],
  );
  const slow = judge(file, [run(300), run(749), run(137)]);
  assert.equal(slow[1]!.passed, false);
  const erring = judge(file, [run(1), run(1, 1), run(1)]);
  assert.equal(erring[1]!.passed, false);
  const lost = judge(file, [run(1, 0, null), run(1, 0, null), run(1)]);
  assert.equal(lost[2]!.passed, false);
  assert.equal(lost[2]!.detail, 'keine Übernahme gesehen');
  const once = judge(file, [run(1, 0, null), run(1), run(1)]);
  assert.match(once[2]!.detail, /\(keine, 10 ms, 10 ms\)/);
});

test('a missing limit is named', () => {
  assert.throws(
    () =>
      judge({ ...file, kpi: {} }, [
        { actions: [], reads: [], errors: 0, takeoverMs: null },
      ]),
    /p95_ms_max/,
  );
});

test('the cookies become one header and the XSRF token is decoded', () => {
  const cookies = cookiesOf([
    'XSRF-TOKEN=ab%3D; expires=x; path=/',
    'nova_session=xyz; path=/; httponly',
  ]);
  assert.equal(cookies.header, 'XSRF-TOKEN=ab%3D; nova_session=xyz');
  assert.equal(cookies.xsrf, 'ab=');
});
