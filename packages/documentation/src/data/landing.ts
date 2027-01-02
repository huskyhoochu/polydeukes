import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

// The documentation package is built with its own directory as the working directory.
const REPO_ROOT = resolve(process.cwd(), '../..');

const readRepo = (path: string) => readFileSync(join(REPO_ROOT, path), 'utf8');

const recipeFile = (recipe: string, name: string) =>
  `conformance/covenant/recipes/${recipe}/${name}.json`;
const exampleFile = (recipe: string) => `packages/documentation/src/data/examples/${recipe}.json`;

// Each fixture binds a call on Castor to its verdict on Pollux. The pairs leave space for labels.
const registry = {
  'new-imports-follow-a-docs-lookup': {
    file: exampleFile('new-imports-follow-a-docs-lookup'),
    code: 'τ',
    record: 'δ',
  },
  'comments-stay-short': {
    file: recipeFile('comments-stay-short', 'narrating-comment-run-advised'),
    code: 'ε',
    record: 'ζ',
  },
  'packages-meet-at-the-entry-point': {
    file: exampleFile('packages-meet-at-the-entry-point'),
    code: 'ν',
    record: 'ξ',
  },
  'migrations-are-generated': {
    file: recipeFile('migrations-are-generated', 'snapshot-edit-blocked'),
    code: 'η',
    record: 'γ',
  },
};

/** A recipe the landing page shows, named by its directory. */
export type Recipe = keyof typeof registry;

/** The recipe whose case the landing page selects first. */
export const defaultRecipe: Recipe = 'packages-meet-at-the-entry-point';

/** One judged call from a verified fixture, as the landing page shows it. */
interface LandingCase {
  recipe: Recipe;
  /** The designations of the Castor and Pollux stars that carry this call. */
  code: string;
  record: string;
  /** The `polydeukes.config.yaml` the call was judged with. */
  config: string;
  /** The verdict word of the first telemetry row. */
  verdict: 'blocked' | 'advised';
  /** The exit code the judge returned. */
  exit: number;
  /** The lines the judge printed to stderr. */
  stderr: string[];
  /** The tool the agent called and the target file or shell label. */
  tool: string;
  path: string;
  snippet: string;
  /** The edit as changed lines: those only in the old text, then those only in the new. */
  removed: string[];
  added: string[];
}

const fixtureAt = (file: string) => JSON.parse(readRepo(file));

/** Each chart pair and its displayed result come from the same judged edit. */
export const cases: LandingCase[] = (Object.keys(registry) as Recipe[]).map((recipe) => {
  const { file, code, record } = registry[recipe];
  const fixture = fixtureAt(file);
  const call = fixture.stdin.toolCalls[0];
  const { path, pre, post }: { path: string; pre: string; post: string } = call.fileChange;
  const before = pre.split('\n');
  const after = post.split('\n');
  const added = after.filter((line) => line && !before.includes(line));
  const edit = added.map((line) => line.trimStart()).join('\n');
  const snippet =
    recipe === 'migrations-are-generated'
      ? `…/${path.split('/').pop()}`
      : recipe === 'packages-meet-at-the-entry-point'
        ? `${path}\n${edit}`
        : edit;
  return {
    recipe,
    code,
    record,
    path,
    added,
    snippet,
    tool: call.name,
    removed: before.filter((line) => line && !after.includes(line)),
    config: fixture.tree['polydeukes.config.yaml'].trimEnd(),
    verdict: fixture.expect.rows[0][0],
    exit: fixture.expect.exit,
    stderr: fixture.expect.stderr,
  };
});

/** One install route and the first command the install guide gives for it. */
interface InstallRoute {
  /** The anchor id of the route's section in the install guide. */
  id: 'homebrew' | 'cargo' | 'npm' | 'pypi';
  /** The command line. */
  command: string;
}

const installGuide = readRepo('docs/how-to/install.md').split('\n');
const connectGuide = readRepo('docs/how-to/connect-surfaces.md');

const firstCommand = (id: InstallRoute['id'], prefix: string): InstallRoute => {
  const anchor = installGuide.indexOf(`<a id="${id}"></a>`);
  const command =
    anchor < 0 ? undefined : installGuide.slice(anchor).find((l) => l.startsWith(prefix));
  if (!command) throw new Error(`docs/how-to/install.md has no "${prefix}" line after #${id}`);
  return { id, command: command.trim() };
};

const findExactLine = (lines: string[], target: string, source: string): string => {
  const found = lines.find((l) => l.trim() === target);
  if (!found) throw new Error(`${source} has no "${target}" line`);
  return found.trim();
};

/** The four install routes in display order, with commands taken from the install guide. */
export const install: InstallRoute[] = [
  firstCommand('homebrew', 'brew install '),
  firstCommand('cargo', 'cargo install '),
  firstCommand('npm', 'npm install '),
  firstCommand('pypi', 'uv tool install '),
];

/** One host tab in the installation quick-start snippet, derived from the install and surface guides. */
interface HeroHost {
  id: 'claude-code' | 'codex' | 'git-diff';
  label: string;
  command: string;
}

const brewPdks = install[0].command;
const brewClaude = findExactLine(
  installGuide,
  'brew install huskyhoochu/polydeukes/pdks-claude-code',
  'docs/how-to/install.md',
);
const brewCodex = findExactLine(
  installGuide,
  'brew install huskyhoochu/polydeukes/pdks-codex',
  'docs/how-to/install.md',
);
const initClaude = findExactLine(
  connectGuide.split('\n'),
  'pdks-claude-code init',
  'docs/how-to/connect-surfaces.md',
);
const initCodex = findExactLine(
  connectGuide.split('\n'),
  'pdks-codex init',
  'docs/how-to/connect-surfaces.md',
);
const gitDiffCheck = 'git diff HEAD | pdks covenant check --diff';
if (!connectGuide.includes(`\`${gitDiffCheck}\``)) {
  throw new Error(`docs/how-to/connect-surfaces.md lacks "${gitDiffCheck}"`);
}

/** Host selector tabs with install + connect commands verified against the guides. */
export const installHosts: HeroHost[] = [
  { id: 'claude-code', label: 'Claude Code', command: `${brewClaude} && ${initClaude}` },
  { id: 'codex', label: 'Codex', command: `${brewCodex} && ${initCodex}` },
  { id: 'git-diff', label: 'Git diff', command: `${brewPdks} && ${gitDiffCheck}` },
];

/**
 * One complete discipline entry, as a reader pastes it into `polydeukes.config.yaml`: the
 * configuration the `work-stays-recoverable` fixture was judged with.
 */
export const entry: string = fixtureAt(
  recipeFile('work-stays-recoverable', 'violating-blocked'),
).tree['polydeukes.config.yaml'].trimEnd();

/**
 * Compact overview of `entry` shown before expanding the full algebra declaration, with the
 * localized YAML comment standing in for the omitted lines.
 */
export const summarizeEntry = (comment: string): string =>
  [...entry.split('\n').slice(0, 7), `      ${comment}`, ...entry.split('\n').slice(-1)].join('\n');

/**
 * Real witness valve flow read from two fixtures in `conformance/covenant/witness/`: the same
 * call before (`blocks-discipline-before-witness.json`) and after
 * (`opens-discipline-block.json`) the human token.
 */
interface WitnessFlow {
  discipline: string;
  tool: string;
  path: string;
  content: string;
  token: string;
  ttlMinutes: number;
  humanMessage: string;
  blockedStderr: string[];
  stderr: string[];
  blockedExit: number;
  witnessedExit: number;
  blockedVerdict: string;
  witnessedVerdict: string;
}

const witnessFixture = JSON.parse(
  readRepo('conformance/covenant/witness/opens-discipline-block.json'),
);
const blockedFixture = JSON.parse(
  readRepo('conformance/covenant/witness/blocks-discipline-before-witness.json'),
);
const witnessConfig = witnessFixture.tree['polydeukes.config.yaml'];
// The fixture runner substitutes these timestamps; the page does not show them.
const parseStdin = (stdin: string) => JSON.parse(stdin.replace(/@@NOW_MS-\d+@@/g, '0'));
const witnessStdin = parseStdin(witnessFixture.stdin);
const witnessCall = parseStdin(blockedFixture.stdin).toolCalls[0];

export const witnessFlow: WitnessFlow = {
  discipline: witnessConfig.disciplines[0].id,
  tool: witnessCall.name,
  path: witnessCall.fileChange.path,
  content: witnessCall.fileChange.post,
  token: witnessConfig.witness.token,
  ttlMinutes: witnessConfig.witness.ttlMinutes,
  humanMessage: witnessStdin.session.userMessages[0].text,
  blockedStderr: blockedFixture.expect.stderr,
  stderr: witnessFixture.expect.stderr,
  blockedExit: blockedFixture.expect.exit,
  witnessedExit: witnessFixture.expect.exit,
  blockedVerdict: blockedFixture.expect.rows[0][0],
  witnessedVerdict: witnessFixture.expect.rows[0][0],
};
