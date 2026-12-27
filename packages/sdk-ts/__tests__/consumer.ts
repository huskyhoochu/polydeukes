import { spawnSync } from 'node:child_process';
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { afterEach, beforeEach, expect, vi } from 'vitest';

// A throwaway tree scaffolded by the built `pdks init`, fresh for each test of the importing file.

const checkoutRoot = resolve(import.meta.dirname, '../../..');
const PDKS_BIN = process.env.POLYDEUKES_E2E_PDKS ?? resolve(checkoutRoot, 'target/debug/pdks');

export const PROTECTED_DIR = 'pipeline/gates';
const TELEMETRY_REL = 'roi.log';

export let projectRoot: string;

beforeEach(() => {
  vi.stubEnv('PATH', '');
  projectRoot = realpathSync(mkdtempSync(join(tmpdir(), 'pdks-sdk-ts-e2e-')));
});

afterEach(() => {
  // rmSync removes symlinks themselves, never what they point at.
  vi.unstubAllEnvs();
  rmSync(projectRoot, { recursive: true, force: true });
});

/**
 * `pdks init` for the scaffold, then the consumer's own config over the scaffolded one: one
 * protected directory and a telemetry path inside the fixture, so the rows this suite reads
 * are this tree's alone. The executable sits in the fixture root, which is the only PATH entry.
 */
export function scaffoldConsumer(): void {
  expect(existsSync(PDKS_BIN), `${PDKS_BIN} is missing: run \`cargo build -p pdks\` first`).toBe(
    true,
  );
  symlinkSync(PDKS_BIN, join(projectRoot, 'pdks'));
  vi.stubEnv('PATH', projectRoot);
  const init = spawnSync(PDKS_BIN, ['init'], { cwd: projectRoot, encoding: 'utf-8' });
  expect(init.status, init.stderr).toBe(0);
  writeFileSync(
    join(projectRoot, 'polydeukes.config.yaml'),
    [
      'protectedPaths:',
      `  - '${PROTECTED_DIR}'`,
      'telemetry:',
      `  logPath: '${join(projectRoot, TELEMETRY_REL)}'`,
      '',
    ].join('\n'),
  );
}

/** Every telemetry row at an absolute path as [event, label, subject]; rows are tab-separated `timestamp event label subject`. */
export function rowsAt(path: string): [string, string, string][] {
  if (!existsSync(path)) return [];
  return readFileSync(path, 'utf-8')
    .split('\n')
    .filter((line) => line.trim() !== '')
    .map((line) => {
      const [, event = '', label = '', subject = ''] = line.split('\t');
      return [event, label, subject];
    });
}

export function rows(): [string, string, string][] {
  return rowsAt(join(projectRoot, TELEMETRY_REL));
}
