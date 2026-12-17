// Every container image comes from ghcr.io (owner, 2026-12-16, #173):
// anonymous Docker Hub pulls broke the merge queue. Only
// mirror-images.yml reads Docker Hub, to copy the official images.
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { test } from 'node:test';

/** Images still on Docker Hub until the mirror has copied them once. */
const WAITING = new Set(['postgres:18-alpine', 'redis:8-alpine']);

const FILES = [
  ...readdirSync('.github/workflows')
    .filter((name) => name !== 'mirror-images.yml')
    .map((name) => `.github/workflows/${name}`),
  'deploy/compose.yaml',
];

/** The images a file pulls: `image:` lines and `docker run` arguments. */
export function images(text: string): string[] {
  const found = [...text.matchAll(/^\s*image:\s*(\S+)/gm)].map(
    (match) => match[1]!,
  );
  for (const match of text.matchAll(
    /docker run[^\n]*?\s([\w./-]+:[\w.-]+(?:@sha256:[0-9a-f]+)?)\s/g,
  ))
    found.push(match[1]!);
  return found;
}

test('images are found in image lines and docker run', () => {
  assert.deepEqual(
    images(
      '    image: ghcr.io/a/b:1\n  docker run --rm -v "x:y" ghcr.io/c/d:v2@sha256:ab -c x\n',
    ),
    ['ghcr.io/a/b:1', 'ghcr.io/c/d:v2@sha256:ab'],
  );
});

test('no image comes from Docker Hub', () => {
  const hub = FILES.flatMap((file) =>
    images(readFileSync(file, 'utf8'))
      .filter((image) => !image.startsWith('ghcr.io/') && !WAITING.has(image))
      .map((image) => `${file}: ${image}`),
  );
  assert.deepEqual(hub, []);
});
