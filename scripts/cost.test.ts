import assert from 'node:assert/strict';
import { test } from 'node:test';
import { type BudgetFile, instructions, judge, mix } from './cost.ts';
import type { LoadFile } from './load.ts';

const load = {
  run: { reads_per_s: 20, actions_per_s: 100 },
} as unknown as LoadFile;
const budget: BudgetFile = {
  load: 'tests/load-kpis.json',
  requests: 10,
  first_port: 8200,
  mix_instructions_per_s_max: 8_000_000_000,
};

test('the mix weighs each request with its rate in the load run', () => {
  assert.equal(mix(load, { read: 300e6, action: 16e6 }), 7_600_000_000);
});

test('the budget holds the mix, a rise above it is red', () => {
  assert.equal(
    judge(budget, load, { read: 300e6, action: 16e6 })[0]!.passed,
    true,
  );
  assert.equal(
    judge(budget, load, { read: 360e6, action: 16e6 })[0]!.passed,
    false,
  );
  assert.equal(
    judge(budget, load, { read: Number.NaN, action: 0 })[0]!.passed,
    false,
  );
});

test('only the dumps of the label count', () => {
  const dump = (trigger: string, ir: number): string =>
    `version: 1\ndesc: Trigger: ${trigger}\nevents: Ir\nsummary: ${ir}\ntotals: ${ir}\n`;
  const files = [
    dump('dump reads', 30),
    dump('dump actions', 5),
    dump('Program termination', 99),
  ];
  assert.equal(instructions(files, 'reads'), 30);
  assert.equal(instructions(files, 'actions'), 5);
});
