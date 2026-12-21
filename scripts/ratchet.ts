// Code checks as ratchets, as in nova-imperium (okf/ops/code-checks.md there;
// owner, 2026-12-11, #94). A ratchet file lists today's findings per file,
// `<path> <count>`; the check is tight (a file has exactly the findings its
// line says), no line may be higher than on the base of the change, and only
// the owner raises a line (label `owner-review`). `write` lowers the files.
//
//   magic-numbers  every number of the game is data (crates/polis-config/params/, admin
//                  panel); a numeric literal other than 0 and 1 in the
//                  production code of the rules, the simulation, the server
//                  or the frontend is a finding. Tests are not checked.
//                  Constants fixed from outside (an algorithm, a unit) go on
//                  ratchets/magic-number-allow.txt, `<path> <literal>`.
//   short-names    names of at least 4 characters (i, j, k and id are fine):
//                  bindings, parameters, functions and fields. Names fixed
//                  from outside (a trait method of std, a convention such as
//                  `new`) go on ratchets/name-allow.txt, one per line.
//
//   coverage-floor the line coverage of the Rust workspace in percent
//                  (cargo llvm-cov --fail-under-lines); it may only rise.
//   mutants-missed the mutants cargo-mutants misses per file
//                  (mutants.out/missed.txt); checked by the mutation job.
//   world-copies   copies of the whole world per request of the load run;
//                  the test server/tests/costs.rs holds the file tight, the
//                  check here keeps a line from rising.
//   ci-minutes     runner minutes per CI run and event; scripts/ci-time.ts
//                  measures them daily, the check here keeps a line from
//                  rising (#173).
//
//   node scripts/ratchet.ts check <base-ref>
//   node scripts/ratchet.ts mutants <base-ref> <missed.txt>
//   node scripts/ratchet.ts write
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';

export const OWNER_LABEL = 'owner-review';
const ROOTS = [
  'crates/polis-config/src',
  'crates/polis-core/src',
  'crates/polis-sim/src',
  'server/src',
  'server/resources/js',
];
const SHORT_OK = new Set(['i', 'j', 'k', 'id', '_', 'self', 'Self']);
const MIN_NAME = 4;

/** The production part of a source: Rust test modules and comments cut. */
export function production(text: string, file: string): string {
  let code = text;
  if (file.endsWith('.rs')) {
    const tests = code.indexOf('#[cfg(test)]');
    if (tests >= 0) code = code.slice(0, tests);
  }
  return code
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\/\/.*$/gm, '')
    .replace(/"(?:[^"\\]|\\.)*"/g, '""')
    .replace(/'(?:[^'\\\n]|\\.)*'/g, "''")
    .replace(/`(?:[^`\\]|\\.)*`/g, '``');
}

/** The numeric literals of a production source, other than 0 and 1. */
export function magicNumbers(code: string): string[] {
  const found: string[] = [];
  for (const match of code.matchAll(
    /(?<![\w.])(\d[\d_]*(?:\.\d+)?|0x[\da-fA-F_]+)(?:[iu](?:8|16|32|64|128|size)|f32|f64)?(?![\w.])/g,
  )) {
    const literal = match[1]!.replace(/_/g, '');
    if (literal !== '0' && literal !== '1') found.push(match[1]!);
  }
  return found;
}

/** The names shorter than four characters a source defines. */
export function shortNames(code: string, file: string): string[] {
  const patterns = file.endsWith('.rs')
    ? [
        /\blet\s+(?:mut\s+)?([a-z_]\w*)/g,
        /\bfn\s+([a-z_]\w*)/g,
        /[(,]\s*(?:mut\s+)?([a-z_]\w*)\s*:(?!:)/g,
        /\|\s*([a-z_]\w*)\s*[|,]/g,
        /\bfor\s+([a-z_]\w*)\s+in\b/g,
      ]
    : [
        /\b(?:const|let|var)\s+([A-Za-z_$][\w$]*)/g,
        /\bfunction\s+([A-Za-z_$][\w$]*)/g,
        /\(\s*([A-Za-z_$][\w$]*)\s*\)\s*=>/g,
        /\b([A-Za-z_$][\w$]*)\s*=>/g,
      ];
  const found: string[] = [];
  for (const pattern of patterns) {
    for (const match of code.matchAll(pattern)) {
      const name = match[1]!;
      if (name.length < MIN_NAME && !SHORT_OK.has(name)) found.push(name);
    }
  }
  return found;
}

function sources(root: string): string[] {
  let entries: string[];
  try {
    entries = readdirSync(root);
  } catch {
    return [];
  }
  return entries.flatMap((entry) => {
    const full = path.join(root, entry);
    if (statSync(full).isDirectory()) return sources(full);
    return /\.(rs|ts|tsx)$/.test(entry) ? [full] : [];
  });
}

/** `<path> <count>` lines; a count of 1 may be left out. */
export function readCounts(text: string): Map<string, number> {
  const counts = new Map<string, number>();
  for (const raw of text.split('\n')) {
    const line = raw.replace(/#.*$/, '').trim();
    if (!line) continue;
    const [file, count] = line.split(/\s+/);
    counts.set(file!, count ? Number(count) : 1);
  }
  return counts;
}

function formatCounts(counts: Map<string, number>, header: string): string {
  const lines = [...counts]
    .filter(([, count]) => count > 0)
    .sort(([left], [right]) => left.localeCompare(right))
    .map(([file, count]) => `${file} ${count}`);
  return `# ${header}\n${lines.join('\n')}${lines.length ? '\n' : ''}`;
}

/** The findings of every ratchet today. */
export function measure(): Record<string, Map<string, number>> {
  const allow = new Set(
    readFileSync('ratchets/magic-number-allow.txt', 'utf8')
      .split('\n')
      .map((line) => line.replace(/#.*$/, '').trim())
      .filter(Boolean),
  );
  const names = new Set(
    readFileSync('ratchets/name-allow.txt', 'utf8')
      .split('\n')
      .map((line) => line.replace(/#.*$/, '').trim())
      .filter(Boolean),
  );
  const magic = new Map<string, number>();
  const short = new Map<string, number>();
  for (const file of ROOTS.flatMap(sources).sort()) {
    const code = production(readFileSync(file, 'utf8'), file);
    const numbers = magicNumbers(code).filter(
      (literal) => !allow.has(`${file} ${literal}`),
    );
    if (numbers.length) magic.set(file, numbers.length);
    const shorts = shortNames(code, file).filter((name) => !names.has(name));
    if (shorts.length) short.set(file, shorts.length);
  }
  return { 'magic-numbers': magic, 'short-names': short };
}

/** The findings of one ratchet against its file and its base. */
export function compare(
  name: string,
  now: Map<string, number>,
  listed: Map<string, number>,
  base: Map<string, number> | null,
  labels: readonly string[],
  partial = false,
): string[] {
  const findings: string[] = [];
  for (const file of new Set([...now.keys(), ...listed.keys()])) {
    const count = now.get(file) ?? 0;
    const line = listed.get(file) ?? 0;
    if (count > line)
      findings.push(`${name}: ${file} hat ${count}, erlaubt sind ${line}`);
    if (count < line && !partial)
      findings.push(
        `${name}: ${file} hat nur noch ${count}, die Liste sagt ${line} (write senkt sie)`,
      );
    const before = base ? (base.get(file) ?? 0) : line;
    if (line > before && !labels.includes(OWNER_LABEL))
      findings.push(
        `${name}: ${file} von ${before} auf ${line} angehoben (nur mit dem Label ${OWNER_LABEL})`,
      );
  }
  return findings;
}

function gitShow(ref: string, file: string): string | null {
  try {
    return execFileSync('git', ['show', `${ref}:${file}`], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
    });
  } catch {
    return null;
  }
}

/** The missed mutants of cargo-mutants per file. */
export function missedMutants(text: string): Map<string, number> {
  const counts = new Map<string, number>();
  for (const line of text.split('\n')) {
    const file = /^([^:\s]+\.rs):\d+/.exec(line)?.[1];
    if (file) counts.set(file, (counts.get(file) ?? 0) + 1);
  }
  return counts;
}

function main(args: string[]): number {
  const [command, base, missed] = args;
  const labels = (process.env.PR_LABELS ?? '').split(',');
  if (command === 'mutants' && base && missed) {
    const file = 'ratchets/mutants-missed.txt';
    const old = gitShow(base, file);
    const findings = compare(
      'mutants-missed',
      missedMutants(readFileSync(missed, 'utf8')),
      readCounts(readFileSync(file, 'utf8')),
      old === null ? null : readCounts(old),
      labels,
      // The merge queue mutates only the changed lines (MUTANTS_IN_DIFF):
      // fewer missed than listed is no shrink there, more still is a rise.
      process.env.MUTANTS_IN_DIFF === '1',
    );
    for (const finding of findings) console.error(`::error::${finding}`);
    if (!findings.length) console.log('Mutations-Ratsche eingehalten.');
    return findings.length ? 1 : 0;
  }
  const today = measure();
  if (command === 'write') {
    for (const [name, counts] of Object.entries(today)) {
      const file = `ratchets/${name}.txt`;
      const listed = readCounts(readFileSync(file, 'utf8'));
      const lowered = new Map(
        [...listed].map(([key, line]) => [
          key,
          Math.min(line, counts.get(key) ?? 0),
        ]),
      );
      writeFileSync(
        file,
        formatCounts(
          lowered,
          `Ratchet ${name}: may only shrink (scripts/ratchet.ts).`,
        ),
      );
    }
    return 0;
  }
  if (command !== 'check' || !base) {
    console.error('usage: ratchet.ts check <base-ref> | write');
    return 2;
  }
  const findings = Object.entries(today).flatMap(([name, counts]) => {
    const file = `ratchets/${name}.txt`;
    const old = gitShow(base, file);
    return compare(
      name,
      counts,
      readCounts(readFileSync(file, 'utf8')),
      old === null ? null : readCounts(old),
      labels,
    );
  });
  for (const name of ['world-copies', 'ci-minutes']) {
    const file = `ratchets/${name}.txt`;
    const listed = readCounts(readFileSync(file, 'utf8'));
    const old = gitShow(base, file);
    findings.push(
      ...compare(
        name,
        listed,
        listed,
        old === null ? null : readCounts(old),
        labels,
      ),
    );
  }
  const floor = Number(readFileSync('ratchets/coverage-floor.txt', 'utf8'));
  const oldFloor = Number(gitShow(base, 'ratchets/coverage-floor.txt') ?? 0);
  if (floor < oldFloor && !labels.includes(OWNER_LABEL))
    findings.push(
      `coverage-floor: von ${oldFloor} auf ${floor} gesenkt (nur mit dem Label ${OWNER_LABEL})`,
    );
  for (const finding of findings) console.error(`::error::${finding}`);
  if (!findings.length) console.log('Ratschen eingehalten.');
  return findings.length ? 1 : 0;
}

if (import.meta.url === `file://${process.argv[1]}`)
  process.exitCode = main(process.argv.slice(2));
