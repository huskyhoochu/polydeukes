import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

// The documentation package is built with its own directory as the working directory.
const REPO_ROOT = resolve(process.cwd(), '../..');

const readRepo = (path: string) => readFileSync(join(REPO_ROOT, path), 'utf8');

/** One judged call from a recipe's conformance fixture, as the landing page shows it. */
export interface LandingCase {
  /** The recipe's directory name. */
  recipe: string;
  /** The verdict word of the first telemetry row. */
  verdict: string;
  /** The exit code the judge returned. */
  exit: number;
  /** The lines the judge printed to stderr. */
  stderr: string[];
  /** The tool the agent called and the target file or shell label. */
  tool: string;
  path: string;
  /** Optional subagent actor type when the fixture specifies one. */
  actor?: string;
  /** Shell command text when the call is a shell command rather than a file diff. */
  command?: string;
  /** Short label placed beside the Castor star on the constellation chart. */
  starLabel: string;
  /** The edit as changed lines: those only in the old text, then those only in the new. */
  removed: string[];
  added: string[];
}

const shorten = (name: string) =>
  name.length > 18 ? `${name.slice(0, 4)}…${name.slice(-10)}` : name;

const readCase = (recipe: string, file: string): LandingCase => {
  const fixture = JSON.parse(readRepo(`conformance/covenant/recipes/${recipe}/${file}`));
  const call = fixture.stdin.toolCalls[0];
  const actor: string | undefined = fixture.stdin.actor?.agentType;
  if (call.fileChange) {
    const before: string[] = call.fileChange.pre.split('\n');
    const after: string[] = call.fileChange.post.split('\n');
    const filePath: string = call.fileChange.path;
    return {
      recipe,
      verdict: fixture.expect.rows[0][0],
      exit: fixture.expect.exit,
      stderr: fixture.expect.stderr,
      tool: call.name,
      path: filePath,
      actor,
      starLabel: shorten(filePath.split('/').pop() ?? filePath),
      removed: before.filter((line) => line && !after.includes(line)),
      added: after.filter((line) => line && !before.includes(line)),
    };
  }
  const command: string = call.args.command;
  const shortCommand = command.split(/\s+/).slice(0, 3).join(' ');
  return {
    recipe,
    verdict: fixture.expect.rows[0][0],
    exit: fixture.expect.exit,
    stderr: fixture.expect.stderr,
    tool: call.name,
    path: '-',
    actor,
    command,
    starLabel: shorten(shortCommand),
    removed: [],
    added: [],
  };
};

/**
 * The four conformance fixtures the landing page shows, read from the repository at build
 * time: two the judge advises on (session history, subagent actor), then two it blocks
 * (destructive shell command, generated migration ownership).
 */
export const cases: LandingCase[] = [
  readCase('new-imports-follow-a-docs-lookup', 'landing-no-lookup-advised.json'),
  readCase('tests-are-the-writers', 'implementer-advised.json'),
  readCase('work-stays-recoverable', 'violating-blocked.json'),
  readCase('migrations-are-generated', 'edited-migration-blocked.json'),
];

/** One install route and the first command the install guide gives for it. */
export interface InstallRoute {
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

/** One host tab in the hero quick-start snippet, derived from the install and surface guides. */
export interface HeroHost {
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

/** Hero host selector tabs with install + connect commands verified against the guides. */
export const heroHosts: HeroHost[] = [
  { id: 'claude-code', label: 'Claude Code', command: `${brewClaude} && ${initClaude}` },
  { id: 'codex', label: 'Codex', command: `${brewCodex} && ${initCodex}` },
  { id: 'git-diff', label: 'Git diff', command: `${brewPdks} && ${gitDiffCheck}` },
];

/**
 * One complete discipline entry, as a reader pastes it into `polydeukes.config.yaml`: the
 * configuration the third case (`work-stays-recoverable`) was judged with, read from its
 * conformance fixture.
 */
export const entry: string = JSON.parse(
  readRepo('conformance/covenant/recipes/work-stays-recoverable/violating-blocked.json'),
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
export interface WitnessFlow {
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
