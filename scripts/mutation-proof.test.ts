import assert from 'node:assert/strict';
import { test } from 'node:test';
import { type Run, proof } from './mutation-proof.ts';

const REPO = 'nova-imperium-game/nova-polis';
const SHA = 'a'.repeat(40);
const green: Run = {
  id: 7,
  event: 'schedule',
  status: 'completed',
  conclusion: 'success',
  head_sha: SHA,
  head_branch: 'main',
  path: '.github/workflows/mutation-daily.yml',
  html_url: 'https://github.com/x/runs/7',
  head_repository: { full_name: REPO },
};

test('a green daily run on exactly the commit of main proves it', () => {
  assert.equal(proof([green], SHA, REPO)?.id, 7);
  assert.equal(
    proof([{ ...green, event: 'workflow_dispatch' }], SHA, REPO)?.id,
    7,
  );
});

test('anything else proves nothing (fail closed)', () => {
  const not = (change: Partial<Run>): void =>
    assert.equal(proof([{ ...green, ...change }], SHA, REPO), null);
  not({ conclusion: 'failure' });
  not({ conclusion: 'cancelled' });
  not({ status: 'in_progress', conclusion: null });
  not({ head_sha: 'b'.repeat(40) });
  not({ head_branch: 'feature' });
  not({ event: 'pull_request' });
  not({ event: 'merge_group' });
  not({ path: '.github/workflows/ci.yml' });
  not({ head_repository: { full_name: 'someone/fork' } });
  not({ head_repository: null });
  assert.equal(proof([], SHA, REPO), null);
  assert.equal(proof([green], 'short', REPO), null);
});

test('the newest green run is named when several prove it', () => {
  assert.equal(proof([{ ...green, id: 3 }, green], SHA, REPO)?.id, 7);
});
