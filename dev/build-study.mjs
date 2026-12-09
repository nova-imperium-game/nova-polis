// Writes the study with the dev bridge built in, for publishing the live-follow
// copy of the artifact. DEV ONLY.  node dev/build-study.mjs <study.html> <out.html>
import { readFileSync, writeFileSync } from 'node:fs';
import { injectBridge } from './run.mjs';
const [from, to] = process.argv.slice(2);
writeFileSync(to, injectBridge(readFileSync(from, 'utf8')));
