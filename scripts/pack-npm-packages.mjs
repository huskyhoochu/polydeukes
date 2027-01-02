// Builds the five npm packages from a release's Rust executable archives:
//   node scripts/pack-npm-packages.mjs <archives-dir> <version> <out-dir>
// Each package carries the macOS arm64, Linux x64, Linux arm64, Windows x64 and Windows arm64
// executables and a Node launcher that runs the one for the current platform. The script builds the packages outside
// the pnpm workspace.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const [archives, version, out] = process.argv.slice(2);
assert(
  archives && version && out,
  'usage: pack-npm-packages.mjs <archives-dir> <version> <out-dir>',
);

const repository = fileURLToPath(new URL('..', import.meta.url));
/** Node's `${process.platform} ${process.arch}` for each release archive target. */
const PLATFORMS = {
  'darwin arm64': 'aarch64-apple-darwin',
  'linux x64': 'x86_64-unknown-linux-musl',
  'linux arm64': 'aarch64-unknown-linux-musl',
  'win32 x64': 'x86_64-pc-windows-msvc',
  'win32 arm64': 'aarch64-pc-windows-msvc',
};
const TARGETS = Object.values(PLATFORMS);
const executable = (name, triple) => (triple.includes('-windows-') ? `${name}.exe` : name);
const PACKAGES = [
  { crate: 'pdks', npm: 'polydeukes' },
  { crate: 'pdks-antigravity', npm: '@polydeukes/adapter-antigravity' },
  { crate: 'pdks-claude-code', npm: '@polydeukes/adapter-claude-code' },
  { crate: 'pdks-codex', npm: '@polydeukes/adapter-codex' },
  { crate: 'pdks-memory', npm: '@polydeukes/memory' },
];
/** The license files each archive holds; `pdks-memory` adds its model's and dictionary's. */
const LICENSES = { 'pdks-memory': ['LICENSE', 'GARU-LICENSE', 'EN-KO-LICENSE'] };
const rootManifest = readFileSync(join(repository, 'Cargo.toml'), 'utf8');
const { author } = JSON.parse(readFileSync(join(repository, 'package.json'), 'utf8'));

/** The quoted value of `key = "..."` in a manifest's text, or undefined. */
const field = (text, key) => text.match(new RegExp(`^${key} = "([^"]*)"$`, 'm'))?.[1];

// The launcher's own failures exit 1, never 2: a host reads 2 from a hook as a block.
const launcher = (name, npm) => `#!/usr/bin/env node
import { spawnSync } from 'node:child_process';
import { existsSync, realpathSync } from 'node:fs';
import { constants } from 'node:os';
import { delimiter, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const name = ${JSON.stringify(name)};
const targets = ${JSON.stringify(PLATFORMS)};
const target = targets[\`\${process.platform} \${process.arch}\`];
if (target === undefined) {
  process.stderr.write(\`\${name}: no prebuilt executable for \${process.platform} \${process.arch}\\n\`);
  process.exit(1);
}
// An extension's \`init\` registers its own argv[0] when it is a path and looks a bare name up on
// PATH; it registers the first pdks on PATH. Inside the project, the node_modules/<package>
// spelling keeps its path across an npm or pnpm upgrade and the hook runs without Node. Outside
// it (a global install), this file's real path can name a pnpm store version, so the bare name
// finds the package manager's bin entry instead. On Windows that entry is a .cmd file, which a
// host cannot start without a shell, so the executable's own path is registered there.
const windows = process.platform === 'win32';
const suffix = windows ? '.exe' : '';
const own = fileURLToPath(new URL(\`./\${target}/\${name}\${suffix}\`, import.meta.url));
const local = join(process.cwd(), 'node_modules', ${JSON.stringify(npm)}, 'bin', target, name + suffix);
const inProject = existsSync(local) && realpathSync(local) === realpathSync(own);
const judge = join(process.cwd(), 'node_modules', 'polydeukes', 'bin', target);
const env = existsSync(join(judge, 'pdks' + suffix))
  ? { ...process.env, PATH: [judge, process.env.PATH].filter(Boolean).join(delimiter) }
  : process.env;
const result = spawnSync(inProject ? local : own, process.argv.slice(2), {
  stdio: 'inherit',
  env,
  argv0: inProject ? local : windows ? own : name,
});
if (result.error) {
  process.stderr.write(\`\${name}: cannot run the \${target} executable: \${result.error.message}\\n\`);
  process.exit(1);
}
process.exit(result.signal ? 128 + (constants.signals[result.signal] ?? 0) : result.status);
`;

const scratch = mkdtempSync(join(tmpdir(), 'pdks-npm-pack-'));
try {
  for (const { crate, npm } of PACKAGES) {
    const manifest = readFileSync(join(repository, 'packages', crate, 'Cargo.toml'), 'utf8');
    const target = resolve(out, crate);
    rmSync(target, { recursive: true, force: true });
    mkdirSync(join(target, 'bin'), { recursive: true });
    for (const triple of TARGETS) {
      const stem = `${crate}-${triple}-v${version}`;
      const archive = resolve(archives, `${stem}.tar.gz`);
      assert(existsSync(archive), `missing archive ${archive}`);
      // GNU tar reads the drive letter of a Windows `-f` path as a host name.
      const result = spawnSync('tar', ['-xzf', '-'], {
        cwd: scratch,
        input: readFileSync(archive),
        encoding: 'utf8',
      });
      assert.equal(result.status, 0, `tar failed for ${archive}: ${result.stderr}`);
      mkdirSync(join(target, 'bin', triple));
      const file = executable(crate, triple);
      copyFileSync(join(scratch, stem, file), join(target, 'bin', triple, file));
      chmodSync(join(target, 'bin', triple, file), 0o755);
      // Every target's archive carries the same license files.
      for (const license of LICENSES[crate] ?? ['LICENSE'])
        copyFileSync(join(scratch, stem, license), join(target, license));
    }
    writeFileSync(join(target, 'bin', `${crate}.js`), launcher(crate, npm), { mode: 0o755 });
    copyFileSync(join(repository, 'packages', crate, 'README.md'), join(target, 'README.md'));
    const pkg = {
      name: npm,
      version,
      description: field(manifest, 'description'),
      license: field(manifest, 'license') ?? field(rootManifest, 'license'),
      author,
      homepage: 'https://polydeukes.dev',
      repository: {
        type: 'git',
        url: 'git+https://github.com/huskyhoochu/polydeukes.git',
        directory: `packages/${crate}`,
      },
      type: 'module',
      bin: { [crate]: `bin/${crate}.js` },
    };
    writeFileSync(join(target, 'package.json'), `${JSON.stringify(pkg, null, 2)}\n`);
  }
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
