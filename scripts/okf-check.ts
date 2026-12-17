// The OKF bundle in okf/ against the Open Knowledge Format v0.3 (owner,
// 2026-12-15, #150): https://github.com/open-knowledge-format/open-knowledge-format
// (SPEC.md, "Version 0.3"). The spec itself rejects almost nothing (§11.1:
// every front matter parses); this gate also turns its SHOULDs and the rules
// of this repository into errors, so the bundle stays readable by any
// consumer:
//
// - §3.1, §8, §9  index.md and log.md: only the root index.md has front
//   matter, with okf_version "0.3", title, description and license; a log.md
//   has none and its date headings are YYYY-MM-DD, newest first.
// - §3.2  every other .md in okf/ is a concept: front matter with a non-empty
//   `type` (a README without one belongs outside okf/).
// - §4    YAML 1.2 core schema, a mapping, no duplicate keys.
// - §4.1  every key the spec does not define starts with "x-".
// - §5    timestamps are RFC 3339 date-time with an offset or a full date;
//   `generated` has `by`, each `verified` event has `by` and `at`, each
//   `sources` entry has `resource` and a unique `id`; actors follow §7;
//   `status` is draft, stable or deprecated; `superseded_by` only with
//   deprecated and pointing to a concept.
// - §4.2  a footnote label names the `id` of a `sources` entry.
// - §6    links and path fields inside the bundle resolve to a file (the spec
//   allows broken links, this repository does not); no [[wikilinks]].
// - §8    every concept is listed in an index.md, except the update log
//   (one file per entry, owner 2026-12-15, #150; scripts/okf-log.ts).
// - §5.2  every concept except the update log has `generated` with `by` and
//   `at`: who made the current content and when it last changed
//   meaningfully. Pages written with the assistant use "agent:claude";
//   `verified` is only set when someone really checked a page (#150).
//
//   node scripts/okf-check.ts   the errors of okf/, exit 1 when there are any
import { existsSync, lstatSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { parseDocument } from 'yaml';

/** The version this gate checks against. */
export const OKF_VERSION = '0.3';
/** The type of the entries of the update log, not listed in an index. */
const LOG_TYPE = 'log-entry';
const STATUS = ['draft', 'stable', 'deprecated'];

/** The keys of a concept that the spec defines (§4.1, §5, §10). */
const CONCEPT_KEYS = new Set([
  'type',
  'title',
  'description',
  'resource',
  'tags',
  'sources',
  'usage_window',
  'generated',
  'verified',
  'status',
  'superseded_by',
  'stale_after',
  'runtime',
  'parameters',
  'computation',
  'executor',
  'attester',
]);
const ROOT_KEYS = new Set(['okf_version', 'title', 'description', 'license']);
const SOURCE_KEYS = new Set([
  'id',
  'resource',
  'title',
  'author',
  'usage_count',
  'last_modified',
  'usage_window',
]);
const EVENT_KEYS = new Set(['by', 'at']);
const WINDOW_KEYS = new Set(['from', 'to']);

/** §5: RFC 3339 date-time with an offset, or a full date. */
const TIMESTAMP =
  /^\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2}))?$/;
/** §7: <producer>/<version> or <scheme>:<id>. */
const ACTOR = /^(?:[^\s/:]+\/\S+|[a-z][a-z\d+.-]*:\S+)$/;
const DAY = /^\d{4}-\d{2}-\d{2}$/;

type Value = unknown;
type Fields = Record<string, Value>;

const isMap = (v: Value): v is Fields =>
  typeof v === 'object' &&
  v !== null &&
  !Array.isArray(v) &&
  !(v instanceof Date);
/** §11.2: null, "" and [] are absent; one item is a list of one. */
const absent = (v: Value): boolean =>
  v === undefined || v === null || v === '' || (Array.isArray(v) && !v.length);
const list = (v: Value): Value[] =>
  absent(v) ? [] : Array.isArray(v) ? v : [v];

/** A valid timestamp of §5: a date or a date-time with an offset. */
export function isTimestamp(v: Value): boolean {
  // The core schema has no timestamp type, so a value is always a string.
  if (typeof v !== 'string' || !TIMESTAMP.test(v)) return false;
  const [y, m, d] = v.slice(0, 10).split('-').map(Number) as [
    number,
    number,
    number,
  ];
  const day = new Date(Date.UTC(y, m - 1, d));
  if (day.getUTCMonth() !== m - 1 || day.getUTCDate() !== d) return false;
  return v.length === 10 || !Number.isNaN(Date.parse(v));
}

export const isActor = (v: Value): boolean =>
  typeof v === 'string' && ACTOR.test(v);

/** The keys of a mapping that are neither known nor extensions ("x-"). */
function unknownKeys(
  fields: Fields,
  known: Set<string>,
  where: string,
): string[] {
  return Object.keys(fields)
    .filter((k) => !known.has(k) && !k.startsWith('x-'))
    .map(
      (k) =>
        `${where}"${k}" is no OKF key; an extension starts with "x-" (§4.1)`,
    );
}

/** The front matter and the body; `head` is null without front matter. */
export function split(content: string): { head: string | null; body: string } {
  const text = content.replace(/\r\n/g, '\n');
  if (!text.startsWith('---\n')) return { head: null, body: text };
  const end = text.indexOf('\n---\n', 3);
  if (end < 0) return { head: '', body: '' };
  return { head: text.slice(4, end + 1), body: text.slice(end + 5) };
}

/** §4: YAML 1.2, core schema, a mapping, no duplicate keys. */
export function parseHead(head: string): { fields?: Fields; errors: string[] } {
  const doc = parseDocument(head, {
    version: '1.2',
    schema: 'core',
    uniqueKeys: true,
    prettyErrors: false,
  });
  const errors = [...doc.errors, ...doc.warnings].map(
    (e) => `front matter: ${e.message.split('\n')[0]} (§4)`,
  );
  if (errors.length) return { errors };
  const fields = doc.toJS() as Value;
  if (!isMap(fields))
    return { errors: ['front matter is no YAML mapping (§4)'] };
  // A local tag (`!thing`) is already an "Unresolved tag" warning above;
  // a `!` inside text is no tag.
  if (Object.keys(doc.tags ?? {}).length)
    return { errors: ['front matter uses a custom YAML tag (§4)'] };
  return { fields, errors: [] };
}

function checkWindow(v: Value, where: string): string[] {
  if (absent(v)) return [];
  if (!isMap(v)) return [`${where} must be { from, to } (§5.1)`];
  return [
    ...unknownKeys(v, WINDOW_KEYS, `${where}.`),
    ...['from', 'to']
      .filter((k) => !absent(v[k]) && !isTimestamp(v[k]))
      .map((k) => `${where}.${k} is no RFC 3339 timestamp (§5)`),
  ];
}

/** §5.2: generated and verified. */
function checkTrust(f: Fields): string[] {
  const errors: string[] = [];
  if (!absent(f.generated)) {
    const g = f.generated;
    if (!isMap(g)) errors.push('"generated" must be { by, at } (§5.2)');
    else {
      errors.push(...unknownKeys(g, EVENT_KEYS, 'generated.'));
      if (!isActor(g.by))
        errors.push('"generated.by" must be an actor (§5.2, §7)');
      if (!absent(g.at) && !isTimestamp(g.at))
        errors.push('"generated.at" is no RFC 3339 timestamp (§5)');
    }
  }
  list(f.verified).forEach((e, i) => {
    const where = `verified[${i}]`;
    if (!isMap(e)) return errors.push(`${where} must be { by, at } (§5.2)`);
    errors.push(...unknownKeys(e, EVENT_KEYS, `${where}.`));
    if (!isActor(e.by)) errors.push(`${where}.by must be an actor (§5.2, §7)`);
    if (!isTimestamp(e.at))
      errors.push(`${where}.at must be an RFC 3339 timestamp (§5)`);
  });
  return errors;
}

/** §5.1: sources; returns the ids for the footnotes. */
function checkSources(f: Fields): { ids: Set<string>; errors: string[] } {
  const ids = new Set<string>();
  const errors: string[] = [];
  list(f.sources).forEach((s, i) => {
    const where = `sources[${i}]`;
    if (!isMap(s)) return errors.push(`${where} must be a mapping (§5.1)`);
    errors.push(...unknownKeys(s, SOURCE_KEYS, `${where}.`));
    if (typeof s.resource !== 'string' || !s.resource)
      errors.push(`${where} needs a "resource" (§5.1)`);
    if (!absent(s.id)) {
      const id = String(s.id);
      if (ids.has(id))
        errors.push(`${where}: the id "${id}" is given twice (§5.1)`);
      ids.add(id);
    }
    if (!absent(s.author) && !isActor(s.author))
      errors.push(`${where}.author must be an actor (§7)`);
    if (!absent(s.last_modified) && !isTimestamp(s.last_modified))
      errors.push(`${where}.last_modified is no RFC 3339 timestamp (§5)`);
    if (!absent(s.usage_count) && !Number.isInteger(s.usage_count))
      errors.push(`${where}.usage_count must be a whole number (§5.1)`);
    errors.push(...checkWindow(s.usage_window, `${where}.usage_window`));
  });
  errors.push(...checkWindow(f.usage_window, 'usage_window'));
  return { ids, errors };
}

/** The front matter of a concept: type, keys, families. */
export function checkConcept(f: Fields): {
  ids: Set<string>;
  errors: string[];
} {
  const errors: string[] = [];
  if (typeof f.type !== 'string' || !f.type.trim())
    errors.push('a concept needs a non-empty "type" (§3.2, §4.1)');
  errors.push(...unknownKeys(f, CONCEPT_KEYS, ''));
  for (const k of ['title', 'description', 'resource'])
    if (!absent(f[k]) && typeof f[k] !== 'string')
      errors.push(`"${k}" must be a string (§4.1)`);
  if (list(f.tags).some((t) => typeof t !== 'string'))
    errors.push('"tags" must be a list of strings (§4.1)');
  if (!absent(f.status) && !STATUS.includes(f.status as string))
    errors.push(`"status" must be one of ${STATUS.join(', ')} (§5.4)`);
  if (!absent(f.superseded_by) && f.status !== 'deprecated')
    errors.push('"superseded_by" needs status deprecated (§5.4)');
  if (!absent(f.stale_after) && !isTimestamp(f.stale_after))
    errors.push('"stale_after" is no RFC 3339 timestamp (§5.5)');
  errors.push(...checkTrust(f));
  const sources = checkSources(f);
  errors.push(...sources.errors);
  return { ids: sources.ids, errors };
}

/** The body without fenced code and inline code, where links are text. */
export function prose(body: string): string {
  const out: string[] = [];
  let fence: string | null = null;
  for (const line of body.split('\n')) {
    const m = /^\s*(```+|~~~+)/.exec(line);
    if (m) {
      if (fence === null) fence = m[1]!.slice(0, 3);
      else if (m[1]!.startsWith(fence)) fence = null;
      out.push('');
      continue;
    }
    out.push(fence === null ? line.replace(/`[^`\n]*`/g, '``') : '');
  }
  return out.join('\n');
}

/** The targets of the inline links (and images) of a text. */
export function linkTargets(text: string): string[] {
  return [
    ...text.matchAll(/\]\(\s*(?:<([^>\n]+)>|([^)\s]+))(?:\s+"[^"]*")?\s*\)/g),
  ].map((m) => (m[1] ?? m[2])!);
}

/** The footnote labels a body uses. */
export const footnotes = (text: string): string[] => [
  ...new Set([...text.matchAll(/\[\^([^\]\s]+)\]/g)].map((m) => m[1]!)),
];

/**
 * §6: the file a target resolves to, relative to the root; null for a URL or
 * a fragment, "outside" when it leaves the bundle.
 */
export function resolve(target: string, fileDir: string): string | null {
  if (/^[a-z][a-z\d+.-]*:/i.test(target) || target.startsWith('#')) return null;
  let p = target.split('#')[0]!.split('?')[0]!;
  if (!p) return null;
  try {
    p = decodeURIComponent(p);
  } catch {
    return 'outside';
  }
  const rel = p.startsWith('/')
    ? path.posix.normalize(p.slice(1))
    : path.posix.normalize(path.posix.join(fileDir, p));
  return rel.startsWith('..') ? 'outside' : rel.replace(/\/$/, '');
}

interface Doc {
  rel: string;
  fields?: Fields;
  body: string;
  concept: boolean;
}

/** Every file of the bundle, relative to the root; dot names are left out. */
function walk(root: string, dir = ''): string[] {
  return readdirSync(path.join(root, dir))
    .filter((n) => !n.startsWith('.'))
    .sort()
    .flatMap((n) => {
      const rel = dir ? `${dir}/${n}` : n;
      const stat = lstatSync(path.join(root, rel));
      if (stat.isSymbolicLink()) return [rel];
      return stat.isDirectory() ? walk(root, rel) : [rel];
    });
}

function checkRootIndex(f: Fields | undefined): string[] {
  if (!f)
    return ['the root index.md needs front matter with okf_version (§8.1)'];
  const errors = unknownKeys(f, ROOT_KEYS, '');
  if (f.okf_version !== OKF_VERSION)
    errors.push(`okf_version must be the string "${OKF_VERSION}" (§8.1, §12)`);
  for (const k of ['title', 'description', 'license'])
    if (typeof f[k] !== 'string' || !(f[k] as string).trim())
      errors.push(`the root index.md needs a "${k}" (§8.1)`);
  return errors;
}

/** §8: every list entry of an index is "* [Title](target) - description". */
function checkIndexBody(body: string): string[] {
  return prose(body)
    .split('\n')
    .filter((l) => /^\s*[*+-]\s/.test(l))
    .filter((l) => !/^\s*[*+-] \[[^\]]+\]\([^)]+\) - \S/.test(l))
    .map(
      (l) =>
        `index entry is not "* [Title](target) - description": ${l.trim().slice(0, 60)} (§8)`,
    );
}

/** §9: a log.md has date headings YYYY-MM-DD, newest first. */
function checkLogBody(body: string): string[] {
  const days = prose(body)
    .split('\n')
    .filter((l) => /^## /.test(l))
    .map((l) => l.slice(3).trim());
  const errors = days
    .filter((d) => !DAY.test(d) || !isTimestamp(d))
    .map((d) => `log heading "${d}" is no date YYYY-MM-DD (§9)`);
  days.forEach((d, i) => {
    if (i && d >= days[i - 1]!)
      errors.push(`log date ${d} is not older than ${days[i - 1]} (§9)`);
  });
  return errors;
}

/** Every error of the bundle at `root`, as "<file>: <reason>". */
export function checkBundle(root: string): string[] {
  const errors: string[] = [];
  const files = walk(root);
  const exists = new Set(files);
  const dirs = new Set(
    files.flatMap((f) => {
      const parts = f.split('/');
      return parts.slice(0, -1).map((_, i) => parts.slice(0, i + 1).join('/'));
    }),
  );
  const docs: Doc[] = [];
  for (const rel of files) {
    if (lstatSync(path.join(root, rel)).isSymbolicLink()) {
      errors.push(`${rel}: a symbolic link is not read (§3.2)`);
      continue;
    }
    if (!rel.endsWith('.md')) continue;
    const base = path.posix.basename(rel);
    const { head, body } = split(readFileSync(path.join(root, rel), 'utf8'));
    const add = (e: string) => errors.push(`${rel}: ${e}`);
    const parsed = head === null ? { errors: [] as string[] } : parseHead(head);
    parsed.errors.forEach(add);
    const fields = parsed.fields;
    if (base === 'index.md') {
      if (rel === 'index.md') checkRootIndex(fields).forEach(add);
      else if (head !== null)
        add('only the root index.md has front matter (§8)');
      checkIndexBody(body).forEach(add);
    } else if (base === 'log.md') {
      if (head !== null) add('log.md has no front matter (§9)');
      checkLogBody(body).forEach(add);
    } else if (head === null) {
      add(
        'every .md in the bundle is a concept with front matter and "type" (§3.2)',
      );
    } else if (fields) {
      const { ids, errors: e } = checkConcept(fields);
      e.forEach(add);
      for (const label of footnotes(prose(body)))
        if (!ids.has(label))
          add(`footnote [^${label}] names no "sources" id (§4.2, §5.1)`);
    }
    docs.push({
      rel,
      fields,
      body,
      concept: !['index.md', 'log.md'].includes(base) && !!fields?.type,
    });
  }

  const concepts = new Set(docs.filter((d) => d.concept).map((d) => d.rel));
  const listed = new Set<string>();
  for (const doc of docs) {
    const dir =
      path.posix.dirname(doc.rel) === '.' ? '' : path.posix.dirname(doc.rel);
    const text = prose(doc.body);
    if (/\[\[[^\]]+\]\]/.test(text))
      errors.push(
        `${doc.rel}: [[wikilinks]] are no OKF links; use [text](target) (§6.1)`,
      );
    const targets = linkTargets(text).map((t) => ({ t, field: '' }));
    if (doc.fields) {
      const f = doc.fields;
      for (const [k, v] of [
        ['resource', f.resource],
        ['superseded_by', f.superseded_by],
        ['computation', f.computation],
        [
          'executor.resource',
          isMap(f.executor) ? f.executor.resource : undefined,
        ],
        [
          'attester.resource',
          isMap(f.attester) ? f.attester.resource : undefined,
        ],
      ] as const)
        if (typeof v === 'string') targets.push({ t: v, field: k });
      list(f.sources).forEach((s, i) => {
        // A scope descriptor with spaces is no path (§5.1).
        if (
          isMap(s) &&
          typeof s.resource === 'string' &&
          !/\s/.test(s.resource)
        )
          targets.push({ t: s.resource, field: `sources[${i}].resource` });
      });
    }
    for (const { t, field } of targets) {
      const target = resolve(t, dir);
      const what = field ? `"${field}" ${t}` : `link ${t}`;
      if (target === null) continue;
      if (target === 'outside') {
        errors.push(`${doc.rel}: ${what} leaves the bundle (§6)`);
        continue;
      }
      if (!exists.has(target) && !dirs.has(target) && target !== '')
        errors.push(`${doc.rel}: ${what} resolves to nothing (§6)`);
      if (field === 'superseded_by' && !concepts.has(target))
        errors.push(
          `${doc.rel}: "superseded_by" must point to a concept (§5.4)`,
        );
      if (path.posix.basename(doc.rel) === 'index.md') listed.add(target);
    }
  }
  for (const doc of docs)
    if (doc.concept && doc.fields?.type !== LOG_TYPE && !listed.has(doc.rel))
      errors.push(`${doc.rel}: the concept is listed in no index.md (§8)`);
  for (const doc of docs)
    if (doc.concept && doc.fields?.type !== LOG_TYPE) {
      const g = doc.fields?.generated;
      if (!isMap(g) || absent(g.by) || absent(g.at))
        errors.push(
          `${doc.rel}: the concept needs generated: { by, at }, the actor and time of its last meaningful change (§5.2)`,
        );
    }
  return errors;
}

if (import.meta.main) {
  const root = path.resolve(import.meta.dirname, '../okf');
  if (!existsSync(root)) {
    console.error('okf/ is missing');
    process.exit(2);
  }
  const errors = checkBundle(root);
  for (const error of errors) console.log(`::error::okf/${error}`);
  if (errors.length) {
    console.log(`${errors.length} errors against OKF v${OKF_VERSION} in okf/.`);
    process.exit(1);
  }
  console.log(`okf/ follows OKF v${OKF_VERSION}.`);
}
