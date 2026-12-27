#!/usr/bin/env node
// Runs every conformance/covenant/**/*.json case against a `pdks` executable, so any
// implementation of the judge is compared on the process boundary alone.
// Usage: node scripts/verify-covenant-fixtures.mjs --executable <absolute path>
//          [--cases <directory>] [<group>/<name> prefix]
// --cases runs the cases under another directory instead of conformance/covenant.
//
// A case is one `pdks covenant check <args>` run. `args` holds the argv after `covenant check`; the
// other fields are described in fixture-cases.mjs.
import { dirname, isAbsolute, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { runFixtures } from './fixture-cases.mjs';

const repo = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const argv = process.argv.slice(2);
const usage =
  'usage: node scripts/verify-covenant-fixtures.mjs --executable <absolute path> [--cases <directory>] [<group>/<name> prefix]';
function option(name) {
  const at = argv.indexOf(name);
  return at === -1 ? undefined : argv.splice(at, 2)[1];
}
const executable = option('--executable');
if (!executable || !isAbsolute(executable)) {
  console.error(usage);
  process.exit(2);
}
const casesDir = resolve(option('--cases') ?? join(repo, 'conformance/covenant'));
const prefix = argv[0] ?? '';

runFixtures({
  casesDir,
  prefix,
  kind: 'covenant',
  required: ['args'],
  argvOf: (spec) => [executable, 'covenant', 'check', ...spec.args],
});
