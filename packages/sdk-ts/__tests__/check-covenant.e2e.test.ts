import { describe, expect, it } from 'vitest';
import { checkCovenant } from '../src/check-covenant.ts';
import type { CovenantInput } from '../src/ir.ts';
import { PROTECTED_DIR, projectRoot, rows, scaffoldConsumer } from './consumer.ts';

// `checkCovenant` against the BUILT `pdks`: a throwaway tree scaffolded by `pdks init`,
// with one protected path of its own. Only a
// real spawn proves that the SDK invokes the selected executable, that the
// child reads the consumer's config, and that the row the child writes is the judge's own.
// check-covenant.test.ts pins the same contract through the injected seam.

/** Injected fixture values — the consumer's roster, its protected directory, its targets. */
const WRITE_FILE = 'writeFile';
const RM = 'rm';
const EXEC = 'exec';
const COMMAND_ARG = 'command';
const PROTECTED_TARGET = `${PROTECTED_DIR}/policy.json`;
const ORDINARY_TARGET = 'src/answer.ts';
/** The meta-covenant that judges a write under a protected path. */
const SELF_MOD_LABEL = 'self-mod';

/** The consumer-built IR for one `writeFile` under its own roster — no `session`, no `actor`. */
function writeInput(path: string, content: string): CovenantInput {
  return {
    toolCalls: [
      {
        name: WRITE_FILE,
        args: { path, content },
        fileChange: { kind: 'create', path, post: content },
      },
    ],
    subagentSpawns: [],
    userMessages: [],
    tools: { mutating: [WRITE_FILE, RM], shell: [EXEC], commandArgs: [COMMAND_ARG] },
  };
}

describe('checkCovenant against the built pdks', () => {
  it('a writeFile under the protected path → blocked, with the reason and one self-mod row', async () => {
    // The exact row separates a verdict from a fail-closed crash on the same status: a
    // crash records under the runner's label, never under self-mod. The reason must name
    // the protected entry, because that text is all an unattended consumer can act on.
    scaffoldConsumer();

    const verdict = await checkCovenant({
      repoRoot: projectRoot,
      input: writeInput(PROTECTED_TARGET, '{}\n'),
    });

    expect(verdict).toMatchObject({ verdict: 'blocked' });
    expect(verdict).toHaveProperty('reason', expect.stringContaining(PROTECTED_DIR));
    expect(rows()).toContainEqual(['blocked', SELF_MOD_LABEL, PROTECTED_DIR]);
    expect(rows().filter(([event]) => event === 'blocked')).toHaveLength(1);
  });

  it('a writeFile outside every protected path → upheld, and no blocked row', async () => {
    // The over-blocking end, and the repoRoot end: a child anchored on the runner's cwd
    // would read THIS checkout's config, under which `src/` edits meet the disciplines.
    scaffoldConsumer();

    const verdict = await checkCovenant({
      repoRoot: projectRoot,
      input: writeInput(ORDINARY_TARGET, 'export const answer = 42;\n'),
    });

    expect(verdict).toMatchObject({ verdict: 'upheld' });
    expect(rows().filter(([event]) => event === 'blocked')).toEqual([]);
  });
});
