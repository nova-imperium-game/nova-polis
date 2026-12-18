import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import {
  mkdtempSync,
  readdirSync,
  readFileSync,
  writeFileSync,
  mkdirSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import {
  partition,
  readLists,
  readListsAt,
  sourceOf,
  writeLists,
} from './test-lists.ts';

test('a test belongs to the file of its spec or kind', () => {
  assert.equal(sourceOf('e2e:map.spec.ts: Die Karte zeigt'), 'e2e-map');
  assert.equal(sourceOf('e2e:ux-fenster.spec.ts: a: b'), 'e2e-ux-fenster');
  assert.equal(sourceOf('sim:trade-loop-sink'), 'sim');
  assert.equal(sourceOf('load:tick'), 'load');
  assert.equal(sourceOf('cost:mix'), 'cost');
});

test('partition sorts files and ids and drops duplicates', () => {
  const files = partition([
    'sim:b',
    'e2e:z.spec.ts: x',
    'sim:a',
    'e2e:a.spec.ts: y',
    'sim:a',
  ]);
  assert.deepEqual([...files.keys()], ['e2e-a.txt', 'e2e-z.txt', 'sim.txt']);
  assert.deepEqual(files.get('sim.txt'), ['sim:a', 'sim:b']);
});

test('writeLists writes one file per source and removes stale files', () => {
  const root = mkdtempSync(path.join(tmpdir(), 'lists-'));
  writeLists('tests/red-list', ['sim:a', 'e2e:m.spec.ts: t'], root);
  writeLists('tests/red-list', ['sim:a'], root);
  assert.deepEqual(readdirSync(path.join(root, 'tests/red-list')), ['sim.txt']);
  assert.match(
    readFileSync(path.join(root, 'tests/red-list/sim.txt'), 'utf8'),
    /^# Generated[^\n]*\nsim:a\n$/,
  );
  assert.deepEqual(readLists('tests/red-list', root), ['sim:a']);
  assert.deepEqual(readLists('tests/none', root), []);
});

test('readListsAt reads the folder, or the single file from before the split', () => {
  const root = mkdtempSync(path.join(tmpdir(), 'lists-git-'));
  const git = (...args: string[]) =>
    execFileSync('git', ['-C', root, ...args], { encoding: 'utf8' });
  git('init', '-q');
  git('config', 'user.email', 'test@example.invalid');
  git('config', 'user.name', 'test');
  mkdirSync(path.join(root, 'tests'));
  writeFileSync(path.join(root, 'tests/inventory.txt'), '# h\nsim:old\n');
  git('add', '.');
  git('commit', '-qm', 'one file');
  const before = git('rev-parse', 'HEAD').trim();
  writeLists('tests/inventory', ['sim:new', 'e2e:a.spec.ts: x'], root);
  git('add', '.');
  git('commit', '-qm', 'folder');
  const cwd = process.cwd();
  process.chdir(root);
  try {
    assert.deepEqual(readListsAt(before, 'tests/inventory'), ['sim:old']);
    assert.deepEqual(readListsAt('HEAD', 'tests/inventory'), [
      'e2e:a.spec.ts: x',
      'sim:new',
    ]);
  } finally {
    process.chdir(cwd);
  }
});
