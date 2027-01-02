# Write disciplines

**English** · [한국어](../how-to/write-disciplines.ko.md)

<a id="discipline-draft"></a>
## Describe a recurring mistake to your agent

Tell your agent what keeps going wrong and where an exception makes sense. You can start without
knowing YAML or regular expressions.

> Use `discipline-draft` to help us keep our shared timeout. We keep calling `fetch()` directly in
> TypeScript files under `src/`. Allow it in `src/http/client.ts`. Everywhere else, suggest
> `request()` instead. Test both calls.

The skill ships with the [agent adapters](./install.md). For a new project, run
[your adapter’s `init`](./connect-surfaces.md) at the project root.

The agent reads `pdks docs discipline` for your installed version and adds the discipline to the
project configuration. In the [example checks](#test-request-entry), look for the same discipline ID
with `advised` for a direct call and `passed` for `request()`. An excluded file cannot prove a pass.
The discipline starts with advice. Decide whether to block after reviewing the results.

<a id="authoring"></a>
## Write a discipline by hand

Start from the discipline “Use the shared timeout” and
[identify a covenant](../concepts/judgment.md#terms).

1. State one observable promise, such as “An edit must not add a direct `fetch()` call under
   `src/`.”
2. Choose a keyword by the evidence you need.

| What to stop                            | Keyword            |
| --------------------------------------- | ------------------ |
| A shell command                         | `forbid.command`   |
| New matching text                       | `forbid.added`     |
| A disallowed path                       | `forbid.path`      |
| A subagent editing or running a command | `forbid.actor`     |
| Edits except by an allowed agent        | `forbid.edit`      |
| Action without a prior successful call  | `requireBefore`    |
| Removal of a marker                     | `keepLines`        |
| A change missing its companion          | `requireCompanion` |
| Mismatched JSON values                  | `matchJson`        |

Sessions see commands, actors and available history. File edits supply whole files before and after.
A diff sees the complete set of changed paths, but only removed and added lines for a modification.

3. Copy the [keyword example](../reference/configuration/index.md#disciplines) into the root
   `disciplines` list. Give it a unique `id` and keep the default `advise`.
4. Run `pdks explain` to check the ID and surface.
5. Try one violation and one valid change in scope. Use the connected session or run
   `git diff | pdks covenant check --diff` for each change. Look for `advised` and `passed` in
   `.polydeukes/roi.log`. For `forbid.edit`, test a path outside scope for `passed`.

The person responsible for the project chooses `enforce: block` and `locked: true` separately. Use
`declare` when the keywords cannot express the promise.

<a id="convert-declarations"></a>
## Convert declarations to keywords

1. Upgrade the `pdks` executable first. Keep the original configuration in the Git index.
2. Rewrite one `declare` entry under `disciplines`, keeping its ID.
3. Before staging, run `pdks covenant compare --worktree`. An ID absent from `changes` compiles to
   the same declaration. For a listed ID, check one violation and one pass. Renaming an extraction
   or relation also counts as a change.
4. Apply the owner’s lock choice, stage and commit the entry, then repeat.

<a id="added-line-check"></a>
## Keep requests in the request wrapper

This entry reports when a file in scope has more lines containing `fetch(` after a change than
before it. It covers TypeScript files under `src/` except `src/http/client.ts`. Requests through
that wrapper use its timeout.

Install the [`pdks` executable](./install.md), then create an empty Git project for this example:

```sh
mkdir pdks-request-example
cd pdks-request-example
git init
```

Save the complete YAML below as `polydeukes.config.yaml` in the example project.

In an existing project, copy only the discipline entry under `disciplines:`. Keep your existing
telemetry and protection settings, including the top-level `witness` for the human witness valve.
Adjust `files` and `exclude` to the project's paths and `pattern` to its direct-call syntax. Rewrite
`id` and `why` in that project's terms too.

```yaml
telemetry:
  logPath: ".polydeukes/roi.log"
disciplines:
  - id: "requests-go-through-the-client"
    why: "a request made outside src/http/client.ts skips the timeout that file applies"
    forbid:
      added:
        files: '^src/.+\.ts$'
        exclude: '^src/http/client\.ts$'
        pattern: '\bfetch\('
        message: "adds a direct request: {value}"
```

`files` selects TypeScript paths under `src/`; `exclude` leaves the wrapper out of scope. `pattern`
counts matching lines before and after, using only the first match per line. Replacing one matching
line with another keeps the count. Creating a file can add matches; deleting adds none. `message`
reports the matching line as `{value}`. With `enforce` omitted, violations are advice.

See the [`forbid.added` reference](../reference/configuration/index.md#forbid-added) for its fields.
`pdks explain --ir` prints the compiled declaration, whose syntax is in the
[declaration language reference](../reference/declaration-language/index.md).

<a id="check-request-entry"></a>
### Check the registration

Run [`pdks explain`](../reference/cli/explain.md). Look for `requests-go-through-the-client` as
`declare` under both session and diff inputs. The
[diff check](../reference/cli/covenant-check.md#diff-translation) compares matching lines in the
changed hunks.

<a id="test-request-entry"></a>
### Test a violation, a fix and an excluded path

Commit a baseline in the example project. This requires a local Git identity.

```sh
mkdir -p src/http
printf 'export const request = (url: string) => fetch(url, { signal: AbortSignal.timeout(5000) });\n' > src/http/client.ts
printf "import { request } from './http/client';\n\nexport const loadOrders = () => request('/orders');\n" > src/orders.ts
git add src
git commit -m 'docs: prepare request example'
```

Add a direct request and check the diff:

```sh
printf "\nexport const loadUsers = () => fetch('/users');\n" >> src/orders.ts
git diff HEAD | pdks covenant check --diff
```

The command exits 0 and writes these lines to standard error:

```text
discipline 'requests-go-through-the-client' broken on src/orders.ts: adds a direct request: export const loadUsers = () => fetch('/users'); — why: a request made outside src/http/client.ts skips the timeout that file applies
covenant advisory: 1 verdict(s) recorded as advised, not blocked
```

Repair the change by using the wrapper and check again:

```sh
git restore -- src/orders.ts
printf "\nexport const loadUsers = () => request('/users');\n" >> src/orders.ts
git diff HEAD | pdks covenant check --diff
```

The command prints nothing and exits 0. Now try an out-of-scope change in the wrapper itself:

```sh
git restore -- src/orders.ts
printf "export const ping = () => fetch('/ping');\n" >> src/http/client.ts
git diff HEAD | pdks covenant check --diff
```

The command prints nothing and exits 0. This discipline is not judged for that path. Restore the
wrapper when finished:

```sh
git restore -- src/http/client.ts
```

<a id="read-request-results"></a>
### Read the three log entries

In `.polydeukes/roi.log`, check both the verdict and the ID.

1. Direct call → `advised` for `requests-go-through-the-client`. The `witnesses` field contains the
   matching line.
2. Wrapper call → `passed` for the same ID.
3. Edit inside the wrapper → only `passed covenant-check`. The discipline was out of scope.

[Read other verdicts](../troubleshooting.md#reading-verdict) ·
[Understand the human witness](../concepts/judgment.md#enforcement-and-witness)

<a id="locale-key-pairing"></a>
## Change locale files together

This entry reports a change to only one locale file, including a key added to one locale only.

The YAML below is a complete configuration file. Save it as `polydeukes.config.yaml` in an empty
example project, created by running `git init` in a new directory. The
[request wrapper example](#added-line-check) provides the project creation commands.

In an existing project, copy only the discipline entry under `disciplines:` to keep the project's
telemetry and protection settings.

If you continue in the preceding section's example project, you can add this entry below that
section's entry.

```yaml
telemetry:
  logPath: ".polydeukes/roi.log"
disciplines:
  - id: "locale-files-change-together"
    why: "a key added to one locale must reach the other"
    requireCompanion:
      files: '^locales/(ko|en)\.json$'
      pair:
        left: '^(locales)/ko\.json$'
        right: '^(locales)/en\.json$'
      message:
        left: "{value} changed without locales/en.json"
        right: "{value} changed without locales/ko.json"
```

`requireCompanion` compares changed paths, not contents. Capture group 1 on both sides must name the
same pair; here both capture `locales`. The default enforcement is `advise`. It runs only on the
diff surface. For an agent session, `pdks explain` shows
`skip ... reads changes — judged on the change-set surface`.

A value-only edit to one file is reported. Two edited files whose keys still differ pass. No keyword
compares the keys of two files: `matchJson` compares selected values, and translations differ by
value.

For key equality, write a `declare` that reads both files with
[`json` and `flattenKeys`](../reference/declaration-language/index.md#extract-steps) and relates
them with [`equal`](../reference/declaration-language/index.md#relations). For equal selected JSON
values, use the [`matchJson` recipe](../recipes/schema-enums-agree.md).

<a id="test-locale-pair"></a>
### Test one changed file, then both

From the example project's root, prepare matching tracked files. The commit below requires your
usual local git identity; it creates the baseline for the worktree comparison.

```sh
mkdir -p locales
printf '{"home":"Home"}\n' > locales/en.json
printf '{"home":"홈"}\n' > locales/ko.json
git add locales/en.json locales/ko.json
git commit -m 'docs: prepare locale example'
printf '{"home":"Home","settings":"Settings"}\n' > locales/en.json
git diff HEAD | pdks covenant check --diff
```

The command exits 0 and writes these lines to standard error:

```text
discipline 'locale-files-change-together' broken on locales/en.json: locales/en.json changed without locales/ko.json — why: a key added to one locale must reach the other
covenant advisory: 1 verdict(s) recorded as advised, not blocked
```

Add the missing key to the Korean file and check again:

```sh
printf '{"home":"홈","settings":"설정"}\n' > locales/ko.json
git diff HEAD | pdks covenant check --diff
```

The command prints nothing and exits 0. Both files changed. Restore the two example files to their
committed baseline when finished:

```sh
git restore -- locales/en.json locales/ko.json
```

`git diff HEAD` reports changes against the last commit, so an untracked file needs `git add -N`
before it appears in the diff. This example commits a baseline to exercise modifications and make
cleanup predictable. At least one observed change must match the entry’s scope.

<a id="locale-key-pairing-many"></a>
### Three or more locale files

Use one entry per pair, with `en` as the shared file. For `en`, `ko`, and `fr`, replace the
`locale-files-change-together` entry with these two entries:

```yaml
- id: "locale-en-ko-change-together"
  why: "a key added to one locale must reach the other"
  requireCompanion:
    files: '^locales/(en|ko)\.json$'
    pair: { left: '^(locales)/en\.json$', right: '^(locales)/ko\.json$' }
- id: "locale-en-fr-change-together"
  why: "a key added to one locale must reach the other"
  requireCompanion:
    files: '^locales/(en|fr)\.json$'
    pair: { left: '^(locales)/en\.json$', right: '^(locales)/fr\.json$' }
```

Changing any one or any two of the three files produces advice from at least one entry. Changing all
three passes. Without `message`, the default is `{value} changed without its companion`. Each
further file adds one entry paired with `en`.

<a id="which-list"></a>
## Where each entry runs

Write entries in one `disciplines:` list. Evidence determines where each entry runs. File text and
paths work on both surfaces. Commands, transcripts, actors and the spawn sidecar require a session.
Only a change set supplies `changes`.

<a id="posture"></a>
## Posture on an unattended real-time surface

An unattended adapter hook or SDK caller needs an explicit response to blocked and advised
judgments.

**Use `enforce: block` when an advisory alone will not lead the loop to correct a violation.** The
caller must give the model the reason and a way to retry. Keep an entry at `advise` if the loop
cannot act on its diagnostic, and arrange for someone to review the recorded violations. Choose the
level based on observations from that loop.

**Return diagnostics to the caller.** `checkCovenant` returns `{ verdict: 'blocked', reason }` with
the judge's stderr, or `{ verdict: 'upheld', advisories }` with the advisory output of an exit-0
run. The caller decides whether to send diagnostics to the model, record them in an issue or log,
and retry or stop. An advisory reaches the model only if the caller forwards it. See the
[SDK reference](../reference/packages/sdk-ts.md#verdicts) for the return types.

The SDK defaults to `enforce: 'block'` for the whole run. At that level, protected paths and entries
with `enforce: block` can stop the call; other discipline violations remain `advised`. The three
agent adapters use the same setting.

<a id="when-to-draft"></a>
## When to draft instead of declaring

Record a discipline as a draft when you cannot yet express a checkable covenant.

```yaml
disciplines:
  - id: "benchmark-supports-performance-claim"
    why: "a performance claim must be supported by a fresh benchmark run during judgment."
    draft: true
```

Use `draft: true` only for a discipline the current engine cannot judge. A draft does not produce a
verdict or telemetry. It is still part of the config, so the file remains loadable.

<a id="proof-runs"></a>
## Verify a discipline

1. Run `pdks explain` and check the ID, scope and supported inputs. Drafts cannot produce a verdict.
2. Try one violation and one valid change. Compare the [request example](#read-request-results) or
   [locale example](#test-locale-pair) with your results.
3. If the discipline ID is missing from the log, check ignored paths, the selected diff and the
   [available evidence](../concepts/judgment.md#declarations). Look for `no-observation` or
   `supply-pass` before treating the change as a pass.
