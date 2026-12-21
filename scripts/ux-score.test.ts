import assert from 'node:assert/strict';
import { test } from 'node:test';
import { findings, mean, parse, raised, scores } from './ux-score.ts';

const report = {
  suites: [
    {
      suites: [
        {
          specs: [
            {
              title: 'Entscheidungsreife a: A',
              tests: [
                {
                  results: [
                    {
                      annotations: [
                        { type: 'entscheidungsreife', description: '80' },
                      ],
                    },
                  ],
                },
              ],
            },
            { title: 'Entscheidungsreife b: B', tests: [{ results: [{}] }] },
            { title: 'Szenario a: A', tests: [{ results: [{}] }] },
          ],
        },
      ],
    },
  ],
};

test('a scenario without a score counts 0, other tests do not count', () => {
  const all = scores(JSON.stringify(report));
  assert.deepEqual(
    [...all.entries()],
    [
      ['Entscheidungsreife a: A', 80],
      ['Entscheidungsreife b: B', 0],
    ],
  );
  assert.equal(mean(all.values()), 40);
  assert.equal(mean([]), 0);
});

test('the mean may not sink, and a gain must be written', () => {
  assert.deepEqual(findings(40, 40), []);
  assert.equal(findings(39.9, 40).length, 1);
  assert.equal(findings(40.1, 40).length, 1);
  assert.equal(findings(40, undefined).length, 1);
  assert.equal(parse('# x\nmittel 41.5\n'), 41.5);
});

test('write raises the ratchet and never lowers it', () => {
  assert.equal(raised(41, 40), 41);
  assert.equal(raised(39, 40), 40);
  assert.equal(raised(39, undefined), 39);
});
