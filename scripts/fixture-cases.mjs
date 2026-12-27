// Runs the conformance cases of one directory, each as one process in a fresh root (the cwd) with
// HOME set to a separate fresh directory. The child environment is PATH, HOME and the case's env
// only:
//   description  one sentence naming the behavior the case pins
//   env          extra environment variables (optional)
//   tree         root-relative path -> content (a string as is, anything else as JSON text)
//   links        root-relative path -> symlink target text, created after the tree (optional)
//   stdin        a string as is, anything else as JSON text
//   stdinBase64  the input as base64 bytes, for input that is not text (instead of stdin)
//   expect.exit  the exit code
//   expect.stdout          the exact stdout (default ""), as JSON text: on Windows a path that starts
//                          with @@ROOT@@ or @@HOME@@ is expected with escaped `\` separators
//   expect.stderr          substrings that must occur; [] means stderr must be empty
//   expect.stderrExcludes  substrings that must not occur (optional)
//   expect.log   root-relative telemetry log (default .polydeukes/roi.log)
//   expect.rows  the rows this run appended, each without its leading timestamp field, in order;
//                that field is dropped from the comparison but must be an ISO-8601 UTC instant
//                (2026-10-30T01:23:45.678Z)
// Strings in the command, env, tree, links, stdin and expect have @@ROOT@@ (the root's realpath,
// which is what the child's cwd reports), @@HOME@@, @@NOW_MS@@ / @@NOW_MS-<n>@@ (milliseconds) and
// @@NOW_ISO@@ / @@NOW_ISO-<n>@@ (the same instant as an ISO-8601 UTC string; <n> is milliseconds
// earlier) replaced, the clock being read once just before the run. stdin numbers that need the
// clock are written inside a string stdin, since a JSON object would keep the placeholder quoted.
import { spawnSync } from 'node:child_process';
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, relative } from 'node:path';

function walk(dir) {
  return readdirSync(dir, { withFileTypes: true })
    .sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0))
    .flatMap((entry) =>
      entry.isDirectory()
        ? walk(join(dir, entry.name))
        : entry.name.endsWith('.json')
          ? [join(dir, entry.name)]
          : [],
    );
}

function substitute(value, vars) {
  if (typeof value === 'string')
    return value
      .replaceAll('@@ROOT@@', vars.root)
      .replaceAll('@@HOME@@', vars.home)
      .replace(/@@NOW_MS(?:-(\d+))?@@/g, (_, n) => String(vars.now - Number(n ?? 0)))
      .replace(/@@NOW_ISO(?:-(\d+))?@@/g, (_, n) =>
        new Date(vars.now - Number(n ?? 0)).toISOString(),
      );
  if (Array.isArray(value)) return value.map((item) => substitute(item, vars));
  if (value && typeof value === 'object')
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, substitute(v, vars)]));
  return value;
}

// Windows paths mix `\` and `/`; both separate names there, so a comparison reads them alike.
const comparable = (value) => (process.platform === 'win32' ? value.replaceAll('\\', '/') : value);
// Stdout is JSON, so the expected text spells a Windows path the way JSON escapes it.
const nativePaths = (json) =>
  process.platform === 'win32'
    ? json.replace(/@@(?:ROOT|HOME)@@[^\s"\\]*/g, (path) => path.replaceAll('/', '\\\\'))
    : json;
const text = (value) => (typeof value === 'string' ? value : JSON.stringify(value));
const lines = (path) =>
  existsSync(path)
    ? readFileSync(path, 'utf8')
        .split('\n')
        .filter((line) => line !== '')
    : [];

function runCase(file, required, argvOf) {
  const spec = JSON.parse(readFileSync(file, 'utf8'));
  const missing = ['description', 'tree', 'expect', ...required]
    .filter((key) => spec[key] === undefined)
    .concat(
      spec.stdin === undefined && spec.stdinBase64 === undefined ? ['stdin'] : [],
      ['exit', 'stderr', 'rows']
        .filter((key) => spec.expect?.[key] === undefined)
        .map((k) => `expect.${k}`),
    );
  if (missing.length) return [`missing required keys: ${missing.join(', ')}`];

  const root = realpathSync.native(mkdtempSync(join(tmpdir(), 'pdks-fixture-root-')));
  const home = realpathSync.native(mkdtempSync(join(tmpdir(), 'pdks-fixture-home-')));
  try {
    const vars = { root, home, now: Date.now() };
    // Trees and payloads that name the root or home are JSON text, where `\` is an escape.
    const inJson = (path) => JSON.stringify(path).slice(1, -1);
    const jsonVars = { ...vars, root: inJson(root), home: inJson(home) };
    for (const [path, content] of Object.entries(spec.tree)) {
      const target = join(root, path);
      mkdirSync(dirname(target), { recursive: true });
      writeFileSync(target, substitute(text(content), jsonVars));
    }
    for (const [path, target] of Object.entries(spec.links ?? {})) {
      mkdirSync(dirname(join(root, path)), { recursive: true });
      symlinkSync(substitute(target, vars), join(root, path));
    }
    const expect = substitute(spec.expect, vars);
    const expectedStdout = substitute(nativePaths(spec.expect.stdout ?? ''), jsonVars);
    const logPath = join(root, expect.log ?? '.polydeukes/roi.log');
    const before = lines(logPath).length;
    const [executable, ...args] = substitute(argvOf(spec), vars);
    const result = spawnSync(executable, args, {
      cwd: root,
      env: { PATH: process.env.PATH, HOME: home, ...substitute(spec.env ?? {}, vars) },
      input:
        spec.stdinBase64 === undefined
          ? substitute(text(spec.stdin), jsonVars)
          : Buffer.from(spec.stdinBase64, 'base64'),
      encoding: 'utf8',
      timeout: 30000,
      maxBuffer: 8 * 1024 * 1024,
    });
    if (result.error) return [`spawn failed: ${result.error.message}`];
    const stderr = comparable(result.stderr);
    const appended = lines(logPath)
      .slice(before)
      .map((line) => comparable(line).split('\t'));
    const rows = appended.map((fields) => fields.slice(1));
    const diffs = [];
    if (result.status !== expect.exit)
      diffs.push(`exit: expected ${expect.exit}, actual ${result.status}`);
    if (result.stdout !== expectedStdout)
      diffs.push(
        `stdout: expected ${JSON.stringify(expectedStdout)}, actual ${JSON.stringify(result.stdout)}`,
      );
    const badStamps = appended
      .map((fields) => fields[0])
      .filter((stamp) => !/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$/.test(stamp));
    if (badStamps.length)
      diffs.push(
        `rows: first field expected an ISO-8601 UTC instant, actual ${JSON.stringify(badStamps)}`,
      );
    if (
      expect.stderr.length === 0
        ? stderr !== ''
        : expect.stderr.some((s) => !stderr.includes(comparable(s)))
    )
      diffs.push(
        `stderr: expected ${expect.stderr.length === 0 ? 'empty' : `to contain ${JSON.stringify(expect.stderr)}`}, actual ${JSON.stringify(stderr)}`,
      );
    const present = (expect.stderrExcludes ?? []).filter((s) => stderr.includes(comparable(s)));
    if (present.length)
      diffs.push(
        `stderr: expected to exclude ${JSON.stringify(present)}, actual ${JSON.stringify(stderr)}`,
      );
    const expectedRows = expect.rows.map((fields) => fields.map(comparable));
    if (JSON.stringify(rows) !== JSON.stringify(expectedRows))
      diffs.push(`rows: expected ${JSON.stringify(expectedRows)}, actual ${JSON.stringify(rows)}`);
    return diffs;
  } finally {
    rmSync(root, { recursive: true, force: true });
    rmSync(home, { recursive: true, force: true });
  }
}

/** Runs every case whose name starts with `prefix` and exits 1 unless at least one ran and all pass. */
export function runFixtures({ casesDir, prefix, kind, required = [], argvOf }) {
  const nameOf = (file) => relative(casesDir, file).replace(/\.json$/, '');
  let passed = 0;
  let failed = 0;
  for (const file of walk(casesDir)) {
    const name = nameOf(file);
    if (!name.startsWith(prefix)) continue;
    let diffs;
    try {
      diffs = runCase(file, required, argvOf);
    } catch (error) {
      diffs = [`error: ${error.message}`];
    }
    if (diffs.length === 0) passed++;
    else {
      failed++;
      console.log(`FAIL ${name}`);
      for (const diff of diffs) console.log(`  ${diff}`);
    }
  }
  if (passed + failed === 0) {
    console.log(`no case matched prefix ${JSON.stringify(prefix)}`);
    process.exit(1);
  }
  if (failed) {
    console.log(`${failed} failed, ${passed} passed`);
    process.exit(1);
  }
  console.log(`${passed} ${kind} fixture cases passed.`);
}
