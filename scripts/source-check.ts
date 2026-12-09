// Every [E] names its source, every pull request links a clarified issue
// (#554; owner, 2026-12-01): a check against decisions recorded as the
// owner's without an issue or a „Geklärt“ comment behind them (#505, #512).
//
//   node scripts/source-check.ts okf <base-sha>   every new or changed [E]
//        in okf/ names its source: an issue (#N or its address), or the
//        owner with a date
//   node scripts/source-check.ts pr               the pull request links an
//        issue with a comment that starts with „Geklärt“; from the
//        environment: PR_BODY, PR_NUMBER, PR_AUTHOR, PR_HEAD, PR_LABELS,
//        GITHUB_REPOSITORY, GITHUB_TOKEN
//   node scripts/source-check.ts count            the [E] of okf/ without a
//        source today (a report, never a failure)
//
// The exceptions [V]: Renovate, the release pull request and the label
// `kein-issue` (CI and docs only).
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';

/** The label of a pull request that needs no clarified issue (CI and docs only). */
export const SKIP_LABEL = 'kein-issue';

/** One block of a Markdown file: a list item, a paragraph or a table row. */
export interface Block {
  /** The first and last line, counted from 1. */
  from: number;
  to: number;
  text: string;
  /** The text of the list items it stands in, for their source. */
  context: string;
}

const ITEM = /^(\s*)(?:[*+-]|\d+\.)\s/;
const FENCE = /^\s*(?:```|~~~)/;

/** The first line after the front matter, counted from 0. */
function bodyStart(lines: readonly string[]): number {
  if (lines[0] !== '---') return 0;
  return lines.indexOf('---', 1) + 1;
}

/** Reads the lines of a Markdown text into blocks, one line at a time. */
class BlockReader {
  blocks: Block[] = [];
  // The open list items by indent, for the context of a nested one.
  private readonly parents: { indent: number; block: Block }[] = [];
  private current: Block | null = null;
  private fenced = false;

  read(line: string, n: number): void {
    if (FENCE.test(line)) this.fenced = !this.fenced;
    if (this.fenced || FENCE.test(line) || !line.trim()) {
      this.current = null;
      return;
    }
    const item = ITEM.exec(line);
    if (item || line.trimStart().startsWith('|') || !this.current)
      this.open(line, n, item ? item[1]!.length : null);
    else {
      this.current.text += `\n${line}`;
      this.current.to = n;
    }
  }

  /** A new block; `indent` is that of a list item, null for any other. */
  private open(line: string, n: number, indent: number | null): void {
    const level = indent ?? 0;
    while (this.parents.length && this.parents.at(-1)!.indent >= level)
      this.parents.pop();
    const block: Block = {
      from: n,
      to: n,
      text: line,
      // Any other block stands at the left and closed every item above.
      context: this.parents.map((p) => p.block.text).join('\n'),
    };
    this.blocks.push(block);
    this.current = block;
    if (indent === null) this.parents.length = 0;
    else this.parents.push({ indent, block });
  }
}

/** The blocks of a Markdown text, without its front matter and code. */
export function blocksOf(markdown: string): Block[] {
  const lines = markdown.split('\n');
  const reader = new BlockReader();
  for (let i = bodyStart(lines); i < lines.length; i++)
    reader.read(lines[i]!, i + 1);
  return reader.blocks;
}

/** Whether a text is a decision of the owner, [E]. */
export const isDecision = (text: string): boolean => text.includes('[E]');

const ISSUE = /(?<![\w&/])#\d+\b/;
const DATE = /\b20\d\d-\d\d-\d\d\b/;

/** The repository of the check when GITHUB_REPOSITORY does not name one. */
export const DEFAULT_REPO = 'nova-imperium-game/nova-imperium';

/** A text as the literal part of a regular expression. */
export const escapeRegExp = (text: string): string =>
  text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/**
 * The address of an issue or pull request of `repo` itself, with its number:
 * `https://github.com/<repo>/issues/N` (or `/pull/N`) at the start of a line
 * or after a space, „(“, „[“ or „<“; owner and name in any case. Another
 * repository or another host is no source.
 */
export const issueUrl = (repo: string, global = false): RegExp =>
  new RegExp(
    `(?:^|[\\s(\\[<])https://github\\.com/${escapeRegExp(repo)}/(?:issues|pull)/(\\d+)\\b`,
    global ? 'gim' : 'im',
  );

/** Whether a text names a source: an issue of `repo`, or the owner with a date. */
export const hasSource = (text: string, repo = DEFAULT_REPO): boolean =>
  ISSUE.test(text) ||
  issueUrl(repo).test(text) ||
  (/\bowner\b/i.test(text) && DATE.test(text));

/** The lines of a hunk header of `-U0` on the new side: the added ones, or those around a removal. */
function hunkLines(line: string): number[] {
  const hunk = /^@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@/.exec(line);
  if (!hunk) return [];
  const at = Number(hunk[1]);
  const count = hunk[2] === undefined ? 1 : Number(hunk[2]);
  // A removal touches the lines around the place it left.
  if (count === 0) return [at, at + 1];
  return Array.from({ length: count }, (_, k) => at + k);
}

/** The file of a line `+++ b/…` of a diff, or undefined for any other line. */
const newFile = (line: string): string | undefined =>
  line.startsWith('+++ ') ? line.slice(4).replace(/^b\//, '') : undefined;

/** The set of the lines of `file`, none for a removed file. */
function track(
  out: Map<string, Set<number>>,
  file: string,
): Set<number> | null {
  if (file === '/dev/null') return null;
  const lines = new Set<number>();
  out.set(file, lines);
  return lines;
}

/** The lines of the new side of a diff with `-U0` that were added or next to a removal, by file. */
export function changedLines(diff: string): Map<string, Set<number>> {
  const out = new Map<string, Set<number>>();
  let lines: Set<number> | null = null;
  for (const line of diff.split('\n')) {
    const file = newFile(line);
    if (file !== undefined) lines = track(out, file);
    else for (const n of hunkLines(line)) lines?.add(n);
  }
  return out;
}

/** The new or changed [E] of a file without a source, as „file:line“ with the line. */
export function unsourced(
  file: string,
  markdown: string,
  touched: ReadonlySet<number> | null,
  repo = DEFAULT_REPO,
): string[] {
  return blocksOf(markdown)
    .filter((b) => isDecision(b.text))
    .filter((b) => {
      if (!touched) return true;
      for (let n = b.from; n <= b.to; n++) if (touched.has(n)) return true;
      return false;
    })
    .filter((b) => !hasSource(`${b.context}\n${b.text}`, repo))
    .map((b) => `${file}:${b.from}: ${b.text.split('\n')[0]!.trim()}`);
}

/** What the pull request check reads. */
export interface PullRequest {
  number: number;
  body: string;
  author: string;
  head: string;
  labels: readonly string[];
  repo: string;
}

/**
 * The release App of the repository: the author of the pull request
 * `release/main` on GitHub (seen 2026-12-02). Its pull requests, the
 * hotfix and its merge-back are written by a workflow, not by a person [V].
 */
export const RELEASE_BOT = 'nova-imperium-release[bot]';

/** The branches only the release bot may use without an issue, with the reason. */
const OF_THE_BOT: readonly [prefix: string, why: string][] = [
  ['release/', 'the release pull request'],
  ['sec-fix/', 'the automatic hotfix of the release App'],
  ['hotfix-back/', 'the automatic hotfix of the release App'],
];

/**
 * Why a pull request needs no clarified issue, or null when it needs one [V].
 * Only the author counts for a bot: Renovate by its login, the release, the
 * hotfix and its merge-back by branch AND the login of the release bot. A
 * branch of that name from a person or another bot is a pull request like
 * any other (review of #652).
 */
export function exemption(pr: PullRequest): string | null {
  if (pr.labels.includes(SKIP_LABEL)) return `the label ${SKIP_LABEL}`;
  if (pr.author === 'renovate[bot]') return 'Renovate';
  if (pr.author !== RELEASE_BOT) return null;
  return OF_THE_BOT.find(([prefix]) => pr.head.startsWith(prefix))?.[1] ?? null;
}

/** The issues a body names, in order, each once, without the pull request itself. */
export function issueRefs(body: string, repo: string, own: number): number[] {
  const refs: number[] = [];
  for (const m of body.matchAll(/(?<![\w&/])#(\d+)\b/g))
    refs.push(Number(m[1]));
  for (const m of body.matchAll(issueUrl(repo, true))) refs.push(Number(m[1]));
  return [...new Set(refs)].filter((n) => n !== own);
}

/** Whether one of the comments starts with „Geklärt“. */
export const clarified = (comments: readonly string[]): boolean =>
  comments.some((c) => c.trimStart().startsWith('Geklärt'));

export type Fetch = (url: string, init: RequestInit) => Promise<Response>;

/** The bodies of the comments of an issue, every page. */
async function commentsOf(
  fetcher: Fetch,
  repo: string,
  issue: number,
  token: string,
): Promise<string[]> {
  const bodies: string[] = [];
  for (let page = 1; ; page++) {
    const res = await fetcher(
      `https://api.github.com/repos/${repo}/issues/${issue}/comments?per_page=100&page=${page}`,
      {
        headers: {
          accept: 'application/vnd.github+json',
          authorization: `Bearer ${token}`,
          'user-agent': 'nova-imperium-source-check',
        },
      },
    );
    if (res.status === 404) return bodies;
    if (!res.ok)
      throw new Error(`GitHub: comments of #${issue}: ${res.status}`);
    const list = (await res.json()) as { body?: string }[];
    bodies.push(...list.map((c) => c.body ?? ''));
    if (list.length < 100) return bodies;
  }
}

/**
 * What the failed check tells the author to do (#842): a thread that opened
 * the issue itself for an error, a test or a safeguard writes the comment
 * without waiting for the owner; feature and design questions stay with him.
 */
export const HOW_TO_CLARIFY =
  'An issue you opened yourself for an error, a test or a safeguard: write the comment now, "Geklärt (on behalf of the owner)" followed by the decisions of the body. A feature or design issue waits for the owner.';

/** The failure of the pull request check, or null when it passes. */
export async function prFailure(
  pr: PullRequest,
  fetcher: Fetch,
  token: string,
): Promise<string | null> {
  const free = exemption(pr);
  if (free) {
    console.log(`No clarified issue needed: ${free}.`);
    return null;
  }
  const refs = issueRefs(pr.body, pr.repo, pr.number);
  if (!refs.length)
    return `The pull request links no issue. Link the issue with its „Geklärt“ comment, or set the label ${SKIP_LABEL} for CI and docs only.`;
  for (const n of refs.slice(0, 20))
    if (clarified(await commentsOf(fetcher, pr.repo, n, token))) {
      console.log(`#${n} is clarified.`);
      return null;
    }
  return `None of the linked issues (${refs.map((n) => `#${n}`).join(', ')}) has a comment that starts with „Geklärt“. ${HOW_TO_CLARIFY}`;
}

function markdownFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) return markdownFiles(p);
    return e.name.endsWith('.md') ? [p] : [];
  });
}

/** Where the command line runs: its folder, its environment, its fetch and its output. */
export interface Cli {
  cwd: string;
  env: Record<string, string | undefined>;
  fetcher: Fetch;
  out: (line: string) => void;
}

/** The repository of the check: GITHUB_REPOSITORY, else this one. */
const repoOf = (cli: Cli): string => cli.env.GITHUB_REPOSITORY || DEFAULT_REPO;

/** `okf <base>`: the new or changed [E] of okf/ since the base without a source. */
export function okf(cli: Cli, base: string | undefined): number {
  if (!base) {
    cli.out('usage: source-check.ts okf <base-sha>');
    return 2;
  }
  const diff = execFileSync(
    'git',
    ['diff', '-U0', `${base}...HEAD`, '--', 'okf/'],
    { cwd: cli.cwd, encoding: 'utf8' },
  );
  const missing = [...changedLines(diff)]
    .filter(([file]) => file.endsWith('.md'))
    .flatMap(([file, lines]) =>
      unsourced(
        file,
        readFileSync(path.join(cli.cwd, file), 'utf8'),
        lines,
        repoOf(cli),
      ),
    );
  for (const m of missing)
    cli.out(
      `::error::${m} — an [E] names its source (#N, or owner with a date)`,
    );
  cli.out(`${missing.length} new or changed [E] without a source.`);
  return missing.length ? 1 : 0;
}

/** `count`: every [E] of okf/ without a source today; a report, never a failure. */
export function count(cli: Cli): number {
  const missing = markdownFiles(path.join(cli.cwd, 'okf')).flatMap((file) => {
    const name = path.relative(cli.cwd, file);
    return unsourced(name, readFileSync(file, 'utf8'), null, repoOf(cli));
  });
  for (const m of missing) cli.out(m);
  cli.out(`${missing.length} [E] in okf/ without a source today.`);
  return 0;
}

/** `pr`: the pull request of the environment links a clarified issue. */
export async function pr(cli: Cli): Promise<number> {
  const env = cli.env;
  const failure = await prFailure(
    {
      number: Number(env.PR_NUMBER),
      body: env.PR_BODY ?? '',
      author: env.PR_AUTHOR ?? '',
      head: env.PR_HEAD ?? '',
      labels: (env.PR_LABELS ?? '').split(',').filter(Boolean),
      repo: repoOf(cli),
    },
    cli.fetcher,
    env.GITHUB_TOKEN ?? '',
  );
  if (failure) cli.out(`::error::${failure}`);
  return failure ? 1 : 0;
}

/** The command line: its exit code. */
export async function main(cli: Cli, args: readonly string[]): Promise<number> {
  const [command, arg] = args;
  if (command === 'okf') return okf(cli, arg);
  if (command === 'pr') return pr(cli);
  if (command === 'count') return count(cli);
  cli.out('usage: source-check.ts okf <base-sha> | pr | count');
  return 2;
}

if (import.meta.main)
  process.exit(
    await main(
      {
        cwd: process.cwd(),
        env: process.env,
        fetcher: fetch,
        out: (line) => console.log(line),
      },
      process.argv.slice(2),
    ),
  );
