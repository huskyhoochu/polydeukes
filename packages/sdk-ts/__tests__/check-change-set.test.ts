import { chmodSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { checkChangeSet } from '../src/check-change-set.ts';
import type { SpawnSpec } from '../src/process.ts';

// `checkChangeSet` is the second verb: one unified diff in, one `pdks covenant check --diff`
// spawn, the child's status and stderr back as a verdict value. It judges nothing, writes no
// row, and neither reads nor rewrites the diff. Every case injects the `spawn` seam and reads
// what the seam was handed. Umbrella resolution, the default spawn, and the status table are
// shared with `checkCovenant` and pinned in check-covenant.test.ts; the cases here pin this
// verb's own arguments and stdin. standalone-contract.test.ts runs the status table and the
// missing executable once more for this verb.
//
// PATH is fixture-owned so a machine-wide pdks cannot answer an unavailable case.

/** Injected fixture values — a target under the consumer's tree and its content. */
const TARGET = 'src/answer.ts';
const CONTENT = 'export const answer = 42;';
/** What the child must be asked to run, under each posture. */
const BLOCK_ARGS = ['covenant', 'check', '--diff', '--enforce', 'block'];
const ADVISE_ARGS = ['covenant', 'check', '--diff', '--enforce', 'advise'];
/** Injected fixture values — a host layer and a row file, both outside the judged tree. */
const LAYER_PATH = '/host/policy/discipline-layer.json';
const TELEMETRY_PATH = '/host/logs/roi.log';

type SpawnResult = { status: number | null; stderr: string };

let repoRoot: string;

beforeEach(() => {
  // Realpath'd: macOS hands out `/var/...` for a tmpdir whose real location is
  // `/private/var/...`, and the bin path resolution and the cwd assertion must agree.
  vi.stubEnv('PATH', '');
  repoRoot = realpathSync(mkdtempSync(join(tmpdir(), 'pdks-sdk-ts-diff-')));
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

/** A unified diff creating one file, in the form `git diff` emits for a new file. */
function creationDiff(path: string, line: string): string {
  return [
    `diff --git a/${path} b/${path}`,
    'new file mode 100644',
    '--- /dev/null',
    `+++ b/${path}`,
    '@@ -0,0 +1 @@',
    `+${line}`,
    '',
  ].join('\n');
}

describe('checkChangeSet — what the seam is handed', () => {
  it.each([
    ['nothing', {}, BLOCK_ARGS],
    ["enforce: 'advise'", { enforce: 'advise' as const }, ADVISE_ARGS],
    ["enforce: 'block'", { enforce: 'block' as const }, BLOCK_ARGS],
    ['configLayer', { configLayer: LAYER_PATH }, [...BLOCK_ARGS, '--config-layer', LAYER_PATH]],
    [
      'telemetryPath',
      { telemetryPath: TELEMETRY_PATH },
      [...BLOCK_ARGS, '--telemetry-path', TELEMETRY_PATH],
    ],
  ])(
    'with %s set, spawns that argv from repoRoot with the diff verbatim',
    async (_, options, args) => {
      // Without `--diff` the child parses the diff as an IR and fails closed on every call;
      // `advise` by default turns every break into exit 0 with no one reading stderr; a cwd off
      // the repoRoot reads another config; a diff JSON-encoded or trimmed on the way is a change
      // set this package edited; a field left off this verb's spec-to-runner mapping is a host
      // policy that applies to one surface only.
      installExecutable();
      const diff = creationDiff(TARGET, CONTENT);
      const { calls, spawn } = recordingSpawn({ status: 0, stderr: '' });

      await checkChangeSet({ repoRoot, diff, spawn, ...options });

      expect(calls).toHaveLength(1);
      expect(calls[0]?.args).toEqual(args);
      expect(calls[0]?.cwd).toBe(repoRoot);
      expect(new TextDecoder().decode(calls[0]?.stdin)).toBe(diff);
    },
  );

  it('hands an empty diff to the child unchanged instead of deciding about it here', async () => {
    // Whether a diff of nothing is a change set is the judge's call. An SDK that answers
    // `unjudged` or `upheld` for an empty string without spawning has judged once.
    installExecutable();
    const { calls, spawn } = recordingSpawn({ status: 0, stderr: '' });

    await checkChangeSet({ repoRoot, diff: '', spawn });

    expect(calls).toHaveLength(1);
    expect(calls[0]?.stdin.byteLength).toBe(0);
  });
});
