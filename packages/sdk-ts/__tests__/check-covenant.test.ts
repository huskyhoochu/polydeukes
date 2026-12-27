import { chmodSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { checkCovenant } from '../src/check-covenant.ts';
import type { CovenantInput } from '../src/ir.ts';
import type { SpawnSpec } from '../src/process.ts';

// `checkCovenant` forwards one IR in, one `pdks covenant check` spawn, the
// child's status and stderr back as a verdict value. It judges nothing, writes no row, and
// neither adds to nor removes from the IR. Every case injects the `spawn` seam and reads
// what the seam was handed — command, args, cwd, stdin — because those four values are the
// contract between this package and the judge process, and the status → verdict table.
//
// PATH is fixture-owned so a machine-wide pdks cannot make an unavailable case pass.

/** Injected fixture values — the consumer's own tool roster and a target it writes. */
const WRITE_FILE = 'writeFile';
const RM = 'rm';
const EXEC = 'exec';
const COMMAND_ARG = 'command';
const TARGET = 'src/answer.ts';
const CONTENT = 'export const answer = 42;\n';
/** What the child must be asked to run, under each posture. */
const BLOCK_ARGS = ['covenant', 'check', '--enforce', 'block', '--unattended'];
const ADVISE_ARGS = ['covenant', 'check', '--enforce', 'advise', '--unattended'];
/** Injected fixture values — a host layer and a row file, both outside the judged tree. */
const LAYER_PATH = '/host/policy/discipline-layer.json';
const TELEMETRY_PATH = '/host/logs/roi.log';

type SpawnResult = { status: number | null; stderr: string };

let repoRoot: string;

beforeEach(() => {
  // Realpath'd: macOS hands out `/var/...` for a tmpdir whose real location is
  // `/private/var/...`, and the bin path resolution and the cwd assertion must agree.
  vi.stubEnv('PATH', '');
  repoRoot = realpathSync(mkdtempSync(join(tmpdir(), 'pdks-sdk-ts-')));
});

afterEach(() => {
  vi.unstubAllEnvs();
  rmSync(repoRoot, { recursive: true, force: true });
});

/** An executable `pdks` that is the only PATH candidate. */
function installExecutable(): void {
  const pathBin = join(repoRoot, 'pdks');
  writeFileSync(pathBin, '#!/bin/sh\nexit 0\n');
  chmodSync(pathBin, 0o755);
  vi.stubEnv('PATH', repoRoot);
}

/** A recording seam answering `result` for every spawn. */
function recordingSpawn(result: SpawnResult) {
  const calls: SpawnSpec[] = [];
  return {
    calls,
    spawn: async (spec: SpawnSpec) => {
      calls.push({ ...spec, args: [...spec.args] });
      return {
        status: result.status,
        stdout: new Uint8Array(),
        stderr: new TextEncoder().encode(result.stderr),
      };
    },
  };
}

/** The consumer-built IR: one write under the consumer's own roster, no `session`, no `actor`. */
function writeInput(): CovenantInput {
  return {
    toolCalls: [
      {
        name: WRITE_FILE,
        args: { path: TARGET, content: CONTENT },
        fileChange: { kind: 'create', path: TARGET, post: CONTENT },
      },
    ],
    subagentSpawns: [],
    userMessages: [],
    tools: { mutating: [WRITE_FILE, RM], shell: [EXEC], commandArgs: [COMMAND_ARG] },
  };
}

describe('checkCovenant — what the seam is handed', () => {
  it.each([
    ['nothing', {}, BLOCK_ARGS],
    ["enforce: 'advise'", { enforce: 'advise' as const }, ADVISE_ARGS],
    ['configLayer', { configLayer: LAYER_PATH }, [...BLOCK_ARGS, '--config-layer', LAYER_PATH]],
    [
      'telemetryPath',
      { telemetryPath: TELEMETRY_PATH },
      [...BLOCK_ARGS, '--telemetry-path', TELEMETRY_PATH],
    ],
    [
      'every option',
      { enforce: 'advise' as const, configLayer: LAYER_PATH, telemetryPath: TELEMETRY_PATH },
      [...ADVISE_ARGS, '--config-layer', LAYER_PATH, '--telemetry-path', TELEMETRY_PATH],
    ],
    // A presence check (`'configLayer' in spec`) pushes the flag with `undefined` as its value.
    ['undefined paths', { configLayer: undefined, telemetryPath: undefined }, BLOCK_ARGS],
  ])(
    'with %s set, spawns that argv from repoRoot with the IR verbatim',
    async (_, options, args) => {
      // Another executable is another project's judge, and a launcher in front of it moves the
      // verb; `advise` by default turns every break into
      // exit 0 with no one reading stderr; a cwd off the repoRoot reads another config; a
      // re-serialised IR is an IR this package edited; a path resolved here, dropped, or put
      // under the other flag hands the child another file or none.
      installExecutable();
      const input = writeInput();
      const { calls, spawn } = recordingSpawn({ status: 0, stderr: '' });

      await checkCovenant({ repoRoot, input, spawn, ...options });

      expect(calls).toHaveLength(1);
      expect(calls[0]?.command).toBe(join(repoRoot, 'pdks'));
      expect(calls[0]?.args).toEqual(args);
      expect(calls[0]?.cwd).toBe(repoRoot);
      expect(new TextDecoder().decode(calls[0]?.stdin)).toBe(JSON.stringify(input));
    },
  );

  it('forwards an IR with no `session`, `actor`, or `tools` key without adding one', async () => {
    // The host proves session evidence; this package is not a host. An SDK that fills in
    // `session: { userMessages: [], toolCalls: [] }` or an `actor` makes the judge read a
    // proof nobody gave.
    installExecutable();
    const input: CovenantInput = { toolCalls: [], subagentSpawns: [], userMessages: [] };
    const { calls, spawn } = recordingSpawn({ status: 0, stderr: '' });

    await checkCovenant({ repoRoot, input, spawn });

    expect(JSON.parse(new TextDecoder().decode(calls[0]?.stdin))).toEqual(input);
  });
});

describe('checkCovenant — the child status is the verdict', () => {
  const crash = 'TypeError: covenant.x is not a function';
  const refused = 'covenant check failed closed: input carries no subagentSpawns array\n';

  it.each([
    [0, 'advised: no-todo\n', { verdict: 'upheld', advisories: 'advised: no-todo\n' }],
    [2, 'self-mod: .codex\n', { verdict: 'blocked', reason: 'self-mod: .codex\n' }],
    [1, crash, { verdict: 'unjudged', reason: crash }],
    [3, refused, { verdict: 'unjudged', reason: refused }],
    [3, '', { verdict: 'unjudged', reason: 'the judge exited with status 3 instead of a verdict' }],
    [null, '', { verdict: 'unjudged', reason: 'the judge was killed by a signal' }],
  ])('status %s with stderr %j → %j', async (status, stderr, expected) => {
    // Only 0 upholds and only 2 is a break: a crash, an unreadable input, or a child killed
    // before it left a status is no verdict. Stderr is the value a consumer with no TTY acts
    // on, so it comes back verbatim; with nothing on it the status is all there is to report.
    installExecutable();
    const { spawn } = recordingSpawn({ status, stderr });

    expect(await checkCovenant({ repoRoot, input: writeInput(), spawn })).toEqual(expected);
  });
});

describe('checkCovenant — executable availability', () => {
  it('spawns nothing when PATH has no executable and returns unjudged', async () => {
    // With no bin there is nothing to spawn and no writer for a row. `upheld` here is the
    // cheapest bypass in the package — an absent judge passing every call.
    const { calls, spawn } = recordingSpawn({ status: 0, stderr: '' });

    const verdict = await checkCovenant({ repoRoot, input: writeInput(), spawn });

    expect(calls).toEqual([]);
    expect(verdict).toMatchObject({ verdict: 'unjudged' });
    expect(verdict).toHaveProperty('reason', expect.stringContaining('pdks'));
  });
});

describe('the spawn itself failing is a verdict value, never a throw', () => {
  it('a seam that rejects resolves to unjudged carrying the failure', async () => {
    installExecutable();
    const verdict = await checkCovenant({
      repoRoot,
      input: writeInput(),
      spawn: () => Promise.reject(new Error('spawn EACCES')),
    });
    expect(verdict.verdict).toBe('unjudged');
    expect((verdict as { reason: string }).reason).toContain('spawn EACCES');
  });

  it('an input that cannot be serialized resolves to unjudged, and remains unjudged without an executable', async () => {
    // `args` is `Record<string, unknown>`, so a BigInt typechecks. Serializing before the
    // umbrella resolves, or outside the spawn's failure branch, rejects the promise instead.
    const unserializable = {
      ...writeInput(),
      toolCalls: [{ name: WRITE_FILE, args: { size: 10n } }],
    } as CovenantInput;
    const { calls, spawn } = recordingSpawn({ status: 0, stderr: '' });

    const absent = await checkCovenant({ repoRoot, input: unserializable, spawn });
    installExecutable();
    const installed = await checkCovenant({ repoRoot, input: unserializable, spawn });

    expect(absent).toMatchObject({ verdict: 'unjudged' });
    expect(absent).toHaveProperty('reason', expect.any(String));
    expect(installed).toMatchObject({ verdict: 'unjudged' });
    expect(installed).toHaveProperty('reason', expect.stringContaining('BigInt'));
    expect(calls).toEqual([]);
  });

  it('the default spawn returns the child status when the child exits before reading a large stdin', async () => {
    // A child that fails fast leaves the parent's in-flight stdin write to raise EPIPE on
    // the stream; unhandled, that is an uncaughtException in the caller's process.
    installExecutable();
    writeFileSync(
      join(repoRoot, 'pdks'),
      `#!${process.execPath}\nprocess.stderr.write('fast fail\\n'); process.exit(2);\n`,
    );
    const large = { ...writeInput(), userMessages: [{ text: 'x'.repeat(4 * 1024 * 1024) }] };

    const verdict = await checkCovenant({ repoRoot, input: large });

    expect(verdict).toEqual({ verdict: 'blocked', reason: 'fast fail\n' });
  });
});
