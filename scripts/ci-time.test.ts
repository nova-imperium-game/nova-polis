import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  checkedCode,
  CODE_JOB,
  type Job,
  jobKey,
  judge,
  median,
  runnerMinutes,
} from './ci-time.ts';

const job = (start: string, end: string, conclusion = 'success'): Job => ({
  name: 'x',
  conclusion,
  started_at: `2026-12-16T${start}:00Z`,
  completed_at: `2026-12-16T${end}:00Z`,
});

test('runner minutes add the time every job ran, not the wait', () => {
  assert.equal(
    runnerMinutes([job('10:00', '10:05'), job('10:30', '10:32')]),
    7,
  );
});

test('skipped jobs and jobs that never started cost nothing', () => {
  assert.equal(
    runnerMinutes([
      job('10:00', '10:05'),
      job('10:00', '10:00', 'skipped'),
      { name: 'y', conclusion: null, started_at: null, completed_at: null },
    ]),
    5,
  );
});

test('the median of an even count is the mean of the middle two', () => {
  assert.equal(median([4, 1, 3, 2]), 2.5);
  assert.equal(median([5, 1, 3]), 3);
  assert.ok(Number.isNaN(median([])));
});

test('a median above the budget is red, below it green', () => {
  const budget = new Map([
    ['pull_request', 35],
    ['merge_group', 50],
  ]);
  const ok = judge(
    budget,
    new Map([
      ['pull_request', [30, 31, 29, 40, 28]],
      ['merge_group', [45, 44, 46, 43, 42]],
    ]),
  );
  assert.deepEqual(
    ok.map((line) => line.passed),
    [true, true],
  );
  const red = judge(
    budget,
    new Map([
      ['pull_request', [36, 37, 38, 20, 40]],
      ['merge_group', [45, 44, 46, 43, 42]],
    ]),
  );
  assert.deepEqual(
    red.map((line) => line.passed),
    [false, true],
  );
});

test('too few runs say so and do not judge', () => {
  const lines = judge(
    new Map([['pull_request', 35]]),
    new Map([['pull_request', [90, 90]]]),
  );
  assert.equal(lines[0]!.passed, true);
  assert.match(lines[0]!.text, /zu wenige/);
});

test('okf-only runs, which skip the code jobs, do not count', () => {
  const rust = (conclusion: string): Job => ({
    ...job('10:00', '10:20', conclusion),
    name: CODE_JOB,
  });
  assert.equal(checkedCode([job('10:00', '10:02'), rust('success')]), true);
  assert.equal(checkedCode([job('10:00', '10:02'), rust('skipped')]), false);
  assert.equal(checkedCode([job('10:00', '10:02')]), false);
});

test('the shards of a job are one entry', () => {
  assert.equal(jobKey('Mutation tests / Shard 3'), 'Mutation tests / Shard *');
  assert.equal(jobKey('Mutation tests (shard 12)'), 'Mutation tests (shard *)');
  assert.equal(jobKey('E2E'), 'E2E');
});
