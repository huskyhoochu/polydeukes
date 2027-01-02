/**
 * Compiles the executable crates' test targets once through Cargo, then runs all produced test
 * binaries concurrently in their own crate directories so Cargo's package lock and serial crate
 * runs do not stack independent wall-clock timers.
 */
import { spawn, spawnSync } from 'node:child_process';
import { basename, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const CRATES = ['pdks', 'pdks-antigravity', 'pdks-claude-code', 'pdks-codex', 'pdks-memory'];
const repository = fileURLToPath(new URL('..', import.meta.url));
const totalStart = performance.now();

function runCargoSync(args, stdio) {
  const result = spawnSync('cargo', args, {
    cwd: repository,
    stdio,
    encoding: 'utf8',
    maxBuffer: 32 * 1024 * 1024,
  });
  if (result.error) {
    console.error(`cargo ${args.join(' ')} failed to start: ${result.error.message}`);
    process.exit(1);
  }
  if (result.status !== 0) {
    process.exit(result.status ?? 1);
  }
  return result.stdout ?? '';
}

const crateFlags = CRATES.flatMap((crate) => ['-p', crate]);
const stdout = runCargoSync(
  ['test', '--no-run', '--message-format=json', ...crateFlags],
  ['inherit', 'pipe', 'inherit'],
);

// Adapter integration tests invoke `cargo build -p pdks`. Building all crates together can select
// other dependency features and leave a different `pdks` in place, so this build comes last: the
// tests' own calls then find it current instead of replacing it under running peers.
runCargoSync(['build', '-p', 'pdks'], 'inherit');

const requested = new Set(CRATES);
const binaries = new Map();
const coveredCrates = new Set();

for (const line of stdout.split('\n')) {
  const trimmed = line.trim();
  if (!trimmed) continue;
  let message;
  try {
    message = JSON.parse(trimmed);
  } catch {
    continue;
  }
  if (
    message.reason !== 'compiler-artifact' ||
    message.profile?.test !== true ||
    typeof message.executable !== 'string' ||
    message.executable.length === 0
  ) {
    continue;
  }
  const manifestDir = dirname(message.manifest_path);
  const crate = basename(manifestDir);
  if (!requested.has(crate)) continue;
  coveredCrates.add(crate);
  if (!binaries.has(message.executable)) {
    binaries.set(message.executable, {
      crate,
      target: message.target?.name ?? basename(message.executable),
      executable: message.executable,
      cwd: manifestDir,
    });
  }
}

const missingCrates = CRATES.filter((crate) => !coveredCrates.has(crate));
if (missingCrates.length > 0) {
  console.error(`Missing compiled test binaries for crates: ${missingCrates.join(', ')}`);
  process.exit(1);
}

/** Runs one compiled test binary in its crate directory and prints its buffered output on exit. */
function runBinary(entry) {
  const started = performance.now();
  return new Promise((resolve) => {
    const label = `${entry.crate}::${entry.target}`;
    const child = spawn(entry.executable, [], {
      cwd: entry.cwd,
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    const out = [];
    const err = [];
    let settled = false;
    child.stdout.on('data', (chunk) => out.push(chunk));
    child.stderr.on('data', (chunk) => err.push(chunk));

    const finish = (ok, statusLabel) => {
      if (settled) return;
      settled = true;
      const elapsed = ((performance.now() - started) / 1000).toFixed(2);
      const header = `==> ${label} (${statusLabel}, ${elapsed}s)`;
      const capturedOut = Buffer.concat(out).toString('utf8').trimEnd();
      const capturedErr = Buffer.concat(err).toString('utf8').trimEnd();
      const parts = [header];
      if (capturedOut) parts.push(capturedOut);
      if (capturedErr) parts.push(capturedErr);
      const stream = ok ? process.stdout : process.stderr;
      stream.write(`${parts.join('\n')}\n\n`);
      resolve({ label, ok, statusLabel });
    };

    child.on('error', (error) => {
      finish(false, `error: ${error.message}`);
    });

    child.on('close', (code, signal) => {
      if (signal) {
        finish(false, `signal ${signal}`);
      } else {
        finish(code === 0, `exit ${code ?? 1}`);
      }
    });
  });
}

const entries = [...binaries.values()];
const results = await Promise.all(entries.map(runBinary));
const failures = results.filter((result) => !result.ok);
const totalElapsed = ((performance.now() - totalStart) / 1000).toFixed(2);

if (failures.length > 0) {
  console.error(
    `Failed Rust test binaries (${failures.length}/${entries.length}) in ${totalElapsed}s: ${failures
      .map((f) => `${f.label} [${f.statusLabel}]`)
      .join(', ')}`,
  );
  process.exit(1);
}

console.log(`All ${entries.length} Rust test binaries passed in ${totalElapsed}s.`);
