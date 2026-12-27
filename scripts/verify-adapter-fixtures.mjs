#!/usr/bin/env node
// Runs every conformance/adapter/<host>/**/*.json case (claude-code unless --cases-dir names
// another) against an adapter hook command, so any implementation of an adapter is compared on
// the process boundary alone.
// Usage: node scripts/verify-adapter-fixtures.mjs --command '<JSON argv array>'
//          [--cases-dir <directory>] [<group>/<name> prefix]
//
//   --command    the adapter's argv as a JSON array of strings; every @@ROOT@@ in it is replaced
//                by the case root. The first element is the executable.
//   --cases-dir  read the cases from this directory instead of conformance/adapter/claude-code;
//                case names are relative to it. A relative path resolves against the process cwd.
//
// A case is one hook invocation, with the host payload as stdin; its fields are described in
// fixture-cases.mjs.
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { runFixtures } from './fixture-cases.mjs';

const repo = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const argv = process.argv.slice(2);
const usage =
  "usage: node scripts/verify-adapter-fixtures.mjs --command '<JSON argv array>' [--cases-dir <directory>] [<group>/<name> prefix]";
const optionOf = (name) => {
  const at = argv.indexOf(name);
  return at === -1 ? { at, value: undefined } : { at, value: argv[at + 1] };
};
const cmd = optionOf('--command');
const dir = optionOf('--cases-dir');
let command;
try {
  command = JSON.parse(cmd.value ?? '');
} catch {
  command = undefined;
}
if (
  !Array.isArray(command) ||
  command.length === 0 ||
  command.some((word) => typeof word !== 'string') ||
  (dir.at !== -1 && !dir.value)
) {
  console.error(usage);
  process.exit(2);
}
const casesDir = dir.value ? resolve(dir.value) : join(repo, 'conformance/adapter/claude-code');
const used = new Set([cmd, dir].filter((o) => o.at !== -1).flatMap((o) => [o.at, o.at + 1]));
const prefix = argv.filter((_, i) => !used.has(i))[0] ?? '';

runFixtures({ casesDir, prefix, kind: 'adapter', argvOf: () => command });
