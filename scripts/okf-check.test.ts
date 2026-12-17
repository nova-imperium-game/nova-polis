import assert from 'node:assert/strict';
import {
  mkdirSync,
  mkdtempSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import {
  checkBundle,
  isActor,
  isTimestamp,
  linkTargets,
  parseHead,
  prose,
  resolve,
} from './okf-check.ts';

const ROOT_INDEX = `---
okf_version: "0.3"
title: Test
description: A test bundle.
license: LicenseRef-UNLICENSED
---

# Concepts

* [A](/a.md) - the concept a
`;

/** A bundle in a temporary folder from path → content; returns its errors. */
function bundle(files: Record<string, string>): string[] {
  const root = mkdtempSync(path.join(tmpdir(), 'okf-'));
  try {
    for (const [rel, content] of Object.entries({
      'index.md': ROOT_INDEX,
      ...files,
    })) {
      mkdirSync(path.dirname(path.join(root, rel)), { recursive: true });
      writeFileSync(path.join(root, rel), content);
    }
    return checkBundle(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

const A =
  '---\ntype: Specification\ngenerated: { by: "agent:claude", at: "2026-12-15T10:00:00Z" }\n---\n\nText.\n';

test('a minimal v0.3 bundle has no errors', () => {
  assert.deepEqual(bundle({ 'a.md': A }), []);
});

test('the root index needs okf_version "0.3" as a string and the metadata', () => {
  const errors = bundle({
    'a.md': A,
    'index.md': ROOT_INDEX.replace('"0.3"', '0.3').replace(
      'license: LicenseRef-UNLICENSED\n',
      '',
    ),
  });
  assert.deepEqual(errors, [
    'index.md: okf_version must be the string "0.3" (§8.1, §12)',
    'index.md: the root index.md needs a "license" (§8.1)',
  ]);
  assert.match(
    bundle({ 'a.md': A, 'index.md': ROOT_INDEX.replace('"0.3"', '"0.2"') })[0]!,
    /okf_version/,
  );
});

test('only the root index has front matter, a log.md none', () => {
  const errors = bundle({
    'a.md': A,
    'sub/index.md': '---\ntitle: x\n---\n',
    'log.md':
      '---\ntitle: x\n---\n## 2026-12-14\n\n## 2026-12-15\n\n## 15.12.2026\n',
  });
  assert.deepEqual(errors, [
    'log.md: log.md has no front matter (§9)',
    'log.md: log heading "15.12.2026" is no date YYYY-MM-DD (§9)',
    'log.md: log date 2026-12-15 is not older than 2026-12-14 (§9)',
    'sub/index.md: only the root index.md has front matter (§8)',
  ]);
});

test('index entries are "* [Title](target) - description"', () => {
  const errors = bundle({
    'a.md': A,
    'index.md': `${ROOT_INDEX}* [B](/a.md)\n`,
  });
  assert.equal(errors.length, 1);
  assert.match(errors[0]!, /index entry is not/);
});

test('every .md is a concept with a type; README and AGENTS too', () => {
  assert.deepEqual(bundle({ 'a.md': A, 'README.md': '# Read me\n' }), [
    'README.md: every .md in the bundle is a concept with front matter and "type" (§3.2)',
  ]);
  assert.deepEqual(bundle({ 'a.md': '---\ntitle: A\n---\n' }), [
    'a.md: a concept needs a non-empty "type" (§3.2, §4.1)',
  ]);
});

test('YAML 1.2 core: duplicate keys, no mapping and custom tags fail', () => {
  assert.match(parseHead('type: a\ntype: b\n').errors[0]!, /§4/);
  assert.deepEqual(parseHead('- a\n').errors, [
    'front matter is no YAML mapping (§4)',
  ]);
  assert.match(parseHead('type: !thing a\n').errors[0]!, /§4/);
  assert.match(
    parseHead('a:\n  - !thing b\n').errors[0]!,
    /Unresolved tag: !thing/,
  );
  for (const plain of [
    'description: Watch out !Now\n',
    'title: "a !b"\n',
    'x: !!str c\n',
  ])
    assert.deepEqual(parseHead(plain).errors, [], plain);
  // Core schema: yes stays a string, 0.3 a number.
  assert.deepEqual(parseHead('type: yes\nv: 0.3\n').fields, {
    type: 'yes',
    v: 0.3,
  });
});

test('a key the spec does not define starts with x-, also nested', () => {
  const errors = bundle({
    'a.md':
      '---\ntype: T\ngenerated: { by: agent:claude, at: 2026-12-15 }\ndate: 2026-12-15\nx-polis-kind: Code\nsources:\n  - resource: https://e.org\n    weight: 3\n---\n',
  });
  assert.deepEqual(errors, [
    'a.md: "date" is no OKF key; an extension starts with "x-" (§4.1)',
    'a.md: sources[0]."weight" is no OKF key; an extension starts with "x-" (§4.1)',
  ]);
});

test('timestamps: RFC 3339 with an offset, or a full date', () => {
  for (const ok of [
    '2026-12-15',
    '2026-12-15T10:00:00Z',
    '2026-12-15T10:00:00.5+01:00',
  ])
    assert.ok(isTimestamp(ok), ok);
  for (const bad of [
    '2026-12-15T10:00',
    '2026-12-15T10:00:00',
    '2026-02-30',
    '15.12.2026',
    20261215,
  ])
    assert.ok(!isTimestamp(bad), String(bad));
});

test('actors: producer/version or scheme:id', () => {
  for (const ok of [
    'human:Heiss',
    'team:owners',
    'process:ci',
    'claude/opus-5-5',
  ])
    assert.ok(isActor(ok), ok);
  for (const bad of ['Heiss', 'human: x', '', 3])
    assert.ok(!isActor(bad), String(bad));
});

test('trust, sources and lifecycle families', () => {
  const errors = bundle({
    'a.md': `---
type: T
status: final
superseded_by: /b.md
stale_after: soon
generated: { by: someone, at: "2026-12-15" }
verified:
  - { by: "human:Heiss" }
sources:
  - { id: s1, resource: "https://e.org", author: "human:x" }
  - { id: s1, title: no resource }
---

A claim.[^s1] Another.[^s9]

[^s1]: e.org
`,
  });
  assert.deepEqual(errors, [
    'a.md: "status" must be one of draft, stable, deprecated (§5.4)',
    'a.md: "superseded_by" needs status deprecated (§5.4)',
    'a.md: "stale_after" is no RFC 3339 timestamp (§5.5)',
    'a.md: "generated.by" must be an actor (§5.2, §7)',
    'a.md: verified[0].at must be an RFC 3339 timestamp (§5)',
    'a.md: sources[1] needs a "resource" (§5.1)',
    'a.md: sources[1]: the id "s1" is given twice (§5.1)',
    'a.md: footnote [^s9] names no "sources" id (§4.2, §5.1)',
    'a.md: "superseded_by" /b.md resolves to nothing (§6)',
    'a.md: "superseded_by" must point to a concept (§5.4)',
  ]);
});

test('a bare verified mapping is one event (§5.2)', () => {
  assert.deepEqual(
    bundle({
      'a.md':
        '---\ntype: T\ngenerated: { by: agent:claude, at: 2026-12-15 }\nverified: { by: "human:Heiss", at: "2026-12-15T10:00:00Z" }\n---\n',
    }),
    [],
  );
});

test('links resolve from the root or the file, inside the bundle', () => {
  assert.equal(resolve('https://e.org/x.md', 'a'), null);
  assert.equal(resolve('#part', 'a'), null);
  assert.equal(resolve('/b/c.md#x', 'a'), 'b/c.md');
  assert.equal(resolve('../c.md', 'a/b'), 'a/c.md');
  assert.equal(resolve('my%20c.md', ''), 'my c.md');
  assert.equal(resolve('../../x.md', 'a'), 'outside');
  const errors = bundle({
    'a.md': `${A}[ok](sub/b.md) [rel](./sub/b.md) [gone](/c.md) [out](../x.md) [[b]]\n\`[code](/nothing.md)\`\n\n\`\`\`\n[fenced](/nothing.md)\n\`\`\`\n`,
    'sub/b.md': A,
    'sub/index.md': '* [B](b.md) - the concept b\n',
  });
  assert.deepEqual(errors, [
    'a.md: [[wikilinks]] are no OKF links; use [text](target) (§6.1)',
    'a.md: link /c.md resolves to nothing (§6)',
    'a.md: link ../x.md leaves the bundle (§6)',
  ]);
});

test('every concept is listed in an index.md, except log entries', () => {
  const errors = bundle({
    'a.md': A,
    'b.md': A,
    'log/2026-12-15-x.md': '---\ntype: log-entry\n---\n\nText.\n',
  });
  assert.deepEqual(errors, ['b.md: the concept is listed in no index.md (§8)']);
});

test('dot files are not part of the bundle, symbolic links are refused', () => {
  const root = mkdtempSync(path.join(tmpdir(), 'okf-'));
  try {
    writeFileSync(path.join(root, 'index.md'), ROOT_INDEX);
    writeFileSync(path.join(root, 'a.md'), A);
    writeFileSync(path.join(root, '.draft.md'), 'no front matter');
    symlinkSync('/etc/hostname', path.join(root, 'b.md'));
    assert.deepEqual(checkBundle(root), [
      'b.md: a symbolic link is not read (§3.2)',
    ]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('prose drops code, linkTargets finds inline links', () => {
  assert.equal(prose('a `[x](y)` b'), 'a `` b');
  assert.deepEqual(linkTargets('[a](/b.md) [c](<d e.md>) [f](g.md "t")'), [
    '/b.md',
    'd e.md',
    'g.md',
  ]);
});

test('every concept but a log entry needs generated with by and at', () => {
  const errors = bundle({
    'a.md': '---\ntype: T\ngenerated: { by: "agent:claude" }\n---\n',
    'log/2026-12-15-x.md': '---\ntype: log-entry\n---\n\nText.\n',
  });
  assert.deepEqual(errors, [
    'a.md: the concept needs generated: { by, at }, the actor and time of its last meaningful change (§5.2)',
  ]);
});
