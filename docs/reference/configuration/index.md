# Configuration reference

**English** · [한국어](index.ko.md)

The root accepts eight keys.

`$schema`, `disciplines`, `sessionDisciplines`, `witness`, `protectedPaths`, `telemetry`,
`adapters`, `memory`

Run `pdks explain --ir` to print the compiled YAML. `pdks compile` writes the same read-only
snapshot to `.polydeukes/generated.yaml`. Edit the root configuration to change verdicts. The judge
never reads the snapshot.

[Configuring Polydeukes](../../how-to/configure-project.md) explains how Polydeukes finds the file,
what happens if discovery fails, and how to connect your IDE. For example verdicts, see
[What enforcement looks like](../../how-to/configure-project.md#choose-advise-or-block).

For the complete syntax of relations and extraction steps, see the
[Declaration language reference](../declaration-language/index.md).

<a id="protectedpaths"></a>
## `protectedPaths`

Optional. Lists paths protected from changes by file tools and shell commands. Polydeukes trims
entries and removes duplicates when resolving the list. Empty strings are rejected at load time.

```yaml
protectedPaths:
  - "packages/core/src"
  - ".claude/hooks"
```

Repository-relative entries match names at any depth, including ancestors and descendants. With
`biome.json` protected, a Write to `<root>/sub/biome.json` breaks. For file tools, the same name
alone outside the repository (for example, `/tmp/x/biome.json`) does not match. Shell commands
compare names even outside the repository, so `rm /tmp/x/biome.json` breaks. When the path that
matches is outside the project, the reason says so and suggests using a file tool to change it. Use
an entry starting with `/` or `..` to protect an external file, such as a host settings file in your
home directory.

For file tools (Edit, Write, apply_patch), the judge follows symbolic links in both the tool path
and the protected entry. It checks both the destination a write changes and the link itself, which a
removal or move changes. Removing a link inside a protected directory breaks even through another
link. The judge uses the same resolution for the session transcript (evidence file), matching only
the full path. It does not detect hard links.

A protected link to the project root or one of its ancestors does not protect files inside the
project when their paths omit the link name. With `real → .`, writing to `ordinary` passes and
writing to `real/ordinary` breaks. For a destination outside the repository, the judge compares the
full path. The same sequence of names in the middle of another path does not match.

If protected `real` points to `stored`, changing `stored/a` breaks even in a change set, where Git
records only `stored/a`. The judge reads links from the working tree at check time. Change-set
violations default to `advised`. Use `--enforce block` to block them.

With file-change evidence, the judge reads relative target paths from the repository root. Without
it, the judge checks names in the arguments and also follows links from the call's working
directory.

For shell commands, the judge first splits unquoted brace lists such as `{a,b}` into separate words
as the shell does. If `lefthook.yml` is protected, `rm {README.md,lefthook.yml}` breaks. So does
`cp lefthook.yml{,.bak}`, even though it only reads the protected file.

The judge checks names and follows links if no name matches. With `protectedPaths: [gate/inner]` and
`alias → gate/inner`, `rm alias/item` breaks with the reason
`rm reaches protected path gate/inner through alias/item`. Reads such as `cat alias/item` also
break. The same checks apply to the root configuration and the session transcript (full path only).

The judge also checks paths of two or more characters attached to short options. With `gate/inner`
protected, both `tar -xf x -Cgate/inner` and `tar -xf x -C gate/inner` break. An option value that
merely shares a protected name also breaks, as in `gcc -Ireal x.c` with `real` protected.

For link checks, the judge resolves relative paths from the call's working directory and up to seven
possible destinations of earlier `cd` or `pushd` commands in the same shell command, most recent
first. `~`, `$HOME`, and `cd` without a target refer to the home directory.

If neither names nor links match, the judge checks unquoted globs in file arguments and redirect
targets. Within each path segment, `*` matches any text and `?` one character. A leading `.` must be
explicit. Matching a protected path, a path below it, or a parent directory inside the project
breaks even on reads (full path only for the session transcript). At the project root, `grep x *`
matches the configuration. `grep x *.md` and `ls */src` pass unless a protected entry matches.
`sed -i s/a/b/ polydeukes.config.*` breaks with
`sed may expand polydeukes.config.* to protected path polydeukes.config.yaml`.

The judge compares names without listing directories, so missing entries still match and it does not
follow a link whose name matches `al*` in `al*/item`. Relative globs use only the current directory,
assuming each `cd` or `pushd` succeeds. After `cd "$DIR"` or `popd`, the judge skips relative globs
until a change to an absolute path. It does not expand `[...]` or fully single-quoted patterns such
as `find . -name '*.yml'` (which passes) and `git rm '*.yml'` (which Git expands). It does not check
globs separately inside `$(...)` or when the closing `)` of a subshell is attached to the glob.

The judge does not expand sequences such as `{1..3}` or brace lists inside `$(...)` or a quoted
`bash -c '...'` string. If expanding a list would exceed 1,024 words or 64 KiB, the judge leaves it
unsplit and treats the word as a value only the shell knows.

The judge records `skipped shell-unjudgeable` when a possible file name contains a value only the
shell knows. A known write target for a redirect, `tee`, or `sed -i` does not prevent this row. For
example, `rm "$DIR/a" 2> log` leaves the row. With a known write target, the judge treats arguments
to `echo` and `printf` as output text. They leave no such row unless they run a command with `$(…)`,
`` `…` ``, `<(…)`, or `>(…)`.

The judge cannot follow a path whose beginning only the shell knows, as in `"$DIR"/item` or
`$(cat list)/item`. It still checks paths written out inside `$(...)`, so it blocks both
`rm $(echo alias/item)` and `echo $(rm "alias/item")`. A `cd` inside `$(...)` does not change the
directory the judge uses to resolve those paths.

The judge cannot see links created during the command, writes inside scripts it runs, or directory
changes made by options such as `git -C dir` or `make -C dir`.

The array defaults to unlocked. To lock the list, use
`protectedPaths: { locked: true, paths: ["packages/core/src"] }`. File tools editing the root
configuration face per-item `policy-lock` checks. List the configuration filename explicitly for
whole-file `self-mod` protection. At every enforcement level, including `advise`, `shell-mod` blocks
shell commands that name the root configuration, reach it through a link, or use a glob that may
expand to it, even for reads such as `cat polydeukes.config.yaml`.

<a id="adapters"></a>
## `adapters`

Optional. Adapter namespaces. One config file, one namespace per adapter: each key names an adapter,
and its value is that adapter's own settings object. The core validates the container shape only —
the keys and the contents belong to each adapter, which ships its own validator for its own
vocabulary. An unknown key _inside_ a namespace is rejected by that adapter's validator, with the
full field path in the error.

```yaml
adapters:
  example:
    someKey: "a value the example adapter defines"
```

**`protectedPaths` is one list for both surfaces.** There is no additive change-set-only scope and
no surface-level enforcement key in the config. The change-set surface judges the same normalized
list the session surface does. A violation exits 2 on the session surface; on the change-set surface
it lands `advised` at exit 0 unless the check runs with `--enforce block`. The judge emits only that
exit code: whether a commit stops is the user's hook wiring, so a telemetry row records the verdict,
not the commit's fate — a `blocked` row can sit beside a commit that proceeded because the wiring
ignored the exit code.

The session surface (the editor-time hook) has no level setting either. What it blocks is the
judging chain's own protection — `protectedPaths` mutations and mentions on the tool and shell axes,
the session transcript, an assembly that cannot judge (missing or invalid config, unbuilt judge,
unparseable payload, a routing that could not answer) — plus any entry promoted with
`enforce: block`. Every other discipline entry lands `advised` there.

See [evidence routing](#discipline-lists).

A declaration's `supply` policy still governs a channel the surface registers but the host does not
prove. A host that carries no session leaves a `sources: { session: { transcript: true } }` entry's
source absent, and `supply: { session: 'pass' }` records a `skipped` telemetry event carrying the
reason token `supply-pass` and lets the call proceed. Without that policy a missing source is
unjudgeable (exit 2), not an automatic skip.

Under `--unattended` (the SDK's IR verb), a declaration body reading `userTexts` records `skipped`
with reason `no-observation` for each call inside its scope; calls outside it leave no row. A
`witness` block reading `userTexts` does not open there, while its body is still judged if it does
not read `userTexts`. Other transcript steps such as `toolUses` are judged as usual. The transcript
read through a `{ transcript: true }` source carries an empty user-message list, so no declaration
step, including `userTexts` or `select`/`field` over the transcript, sees the caller's
`session.userMessages`, and a `witness` block cannot open on user messages.

<a id="telemetry"></a>
## `telemetry`

Optional.

```yaml
telemetry:
  logPath: ".polydeukes/roi.log" # default when omitted; keep it gitignored
```

Every judgment — passed, blocked, witnessed, advised, or skipped — appends one record. Telemetry is
fail-open by design: a logging failure never changes a verdict. The path itself is still validated
at load time — an empty or whitespace-only `logPath` is rejected.

Choose a separate log file for `pdks covenant check`. Before writing a row, including on a load
failure or repair, the command checks the selected path against root config names and any
`--config-layer` file. It follows symbolic links and checks hard links on Unix. If it cannot
establish that the paths are separate, it exits 2 and writes no row. Change the flag, environment
variable or configured path that selected the log and retry.

<a id="witness"></a>
## `witness`

Optional.

```yaml
witness:
  token: "pdks witness" # the phrase a human types in the conversation
  ttlMinutes: 10 # validity window, in minutes, from that message
```

A human can open the witness valve by typing the configured token in the conversation. Blocked
judgments may then proceed for `ttlMinutes` from that message's timestamp. After the window expires,
blocking resumes. Both keys are required when this section is present: `token` must be non-empty
after trimming, and `ttlMinutes` must be finite and greater than zero.

The judge runs before checking the valve. Only a blocked judgment can become `witnessed`; passed and
advised judgments keep their original result.

**The token must stand alone on the message's first line.** Invoking the witness is distinct from
talking about it: a message that quotes, questions, or explains the token mid-sentence — or wraps it
in backticks — does not open the valve, while a first line carrying the token alone does, with any
following lines free for the work itself.

A message that invokes — the token alone on the first line, the rest free:

```text
pdks witness

now fix the hook file
```

A message that merely mentions — the valve stays shut:

```text
so when does `pdks witness` expire?
```

The token's value is free — any phrase works, and it is never checked for a prefix or a command
shape. Only its placement is constrained.

The adapter must identify the token's message as human input before it can open the valve. Knowing
the token alone is insufficient. Every judgment allowed through the valve is recorded as
`witnessed`. Prompt text is accepted for this purpose only when its origin explicitly identifies a
human; see the [human evidence row](../host-support.md#human-evidence). An ordinary prompt event
without that provenance does not open the valve. Recover a protected change from your own terminal
when the host cannot prove that origin.

<a id="memory"></a>
## `memory`

Optional. Only `pdks memory` reads it; the judge does not. It needs the optional package
`@polydeukes/memory` ([`pdks memory`](../cli/memory.md)).

```yaml
memory:
  include:
    - "docs/**/*.md"
  exclude:
    - "docs/releases/**"
  typeMap:
    adr: decision
  ticket:
    - from: frontmatter
      key: issue
    - type: plan
      from: title
      pattern: "[A-Z]+-[0-9]+"
  weights:
    decision: 2
  obligations:
    - line: '^\s*[-*] \[ \]'
      key: "[A-Z]+-[0-9]+"
    - section: "^Unresolved questions$"
  supersedes:
    - line: "superseded by"
      key: "(?<=RFC )[0-9]+"
      direction: superseded-by
```

| Key           | Required | What it does                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| ------------- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `include`     | yes      | A non-empty list of globs, relative to the directory `pdks memory` runs in. The `.md` files they reach are read on every invocation                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `exclude`     | no       | A list of globs, relative to the same directory as `include`. A file one of them matches is excluded, even when `include` reaches it. A glob that matches a directory leaves out every file under it: `docs/releases/*` also leaves out `docs/releases/old/v1.md`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `typeMap`     | no       | Maps a document's frontmatter `type` to the type stored for it. A type the map does not name is stored as written                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `ticket`      | no       | An ordered list of ways to derive the ticket stored with a document. `from: title` reads the title; `from: frontmatter` reads the frontmatter field named by `key`; `from: path` reads the document id, the file's path relative to the directory `pdks memory` runs in without `.md` (`text/2094-nll`). `type` limits an entry to documents whose frontmatter `type` equals it, and `pattern` keeps the first match of a regular expression. The first entry that yields a non-empty value wins                                                                                                                                                                                                                                                                                                                                     |
| `weights`     | no       | Maps a stored type to a non-negative number. A larger weight places that type's sections earlier in search results                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `obligations` | no       | Entries that extract the obligations [`pdks memory obligations`](../cli/memory.md#obligations) lists. A line entry has `line` and `key`: in every section, each line that `line` matches yields one obligation per match of `key` in that line, keyed by the matched text. A section entry has `section` alone: each H2 section whose title `section` matches is one obligation, keyed by the document's ticket from the `ticket` configuration; a document without a ticket yields none. An entry has one form or the other                                                                                                                                                                                                                                                                                                         |
| `supersedes`  | no       | Entries that record which document replaces which. Each entry has `line`, `key`, and `direction`: in every section, each line that `line` matches names one target per match of `key` in that line. `direction: supersedes` means the document replaces the target; `direction: superseded-by` means the target replaces the document. A target resolves first by document name, as a wikilink name does (the document id equals it or ends in `/<target>`, ignoring case, the declaring document's directory first among several), then to the one other document whose ticket equals it; otherwise it stays unresolved and [`pdks memory lint`](../cli/memory.md#lint) reports it. A replaced document's sections rank after the others in search, and [`pdks memory supersession`](../cli/memory.md#supersession) lists the chain |

Configuration changes take effect on the next memory query, which reads the current Markdown.

<a id="discipline-lists"></a>
## The discipline lists

Write entries in one `disciplines:` list. Evidence determines where each entry runs. File text and
paths work on both surfaces. Commands, transcripts, actors and the spawn sidecar require a session.
Only a change set supplies `changes`. The legacy `sessionDisciplines:` list still accepts
session-only entries.

<a id="channel-to-list"></a>
### Evidence channels

A session source anywhere in the declaration, including an extraction step, routes the entire entry
to the session surface.

<a id="placement-rule"></a>
### Placement constraints

Keep drafts in `disciplines`. No surface supplies both `changes` and session evidence. Split such
checks. IDs must be unique across lists. These seven IDs are reserved.

`self-mod`, `shell-mod`, `transcript-mod`, `covenant-check`, `shell-unjudgeable`, `baseline`,
`policy-lock`

<a id="lists-in-practice"></a>
### What each surface compiles

`pdks covenant check` reading an input IR on stdin compiles every entry in `disciplines` followed by
`sessionDisciplines`. A `changes` reader among them is recorded as `skipped` rather than judged for
an in-scope file change. A compile fault in it is a load error on both surfaces. With `--diff`, the
command compiles `disciplines` only. `pdks explain` prints the two sections:
`disciplines <n> · sessionDisciplines <m>` in the session header and `disciplines <n>` in the
change-set header. Counts reflect routing by evidence channel; the session tally counts `changes`
readers under `skip`.

```yaml
disciplines:
  - id: "covenant-vocabulary"
    declare:
      mechanism: "added-only"
      scope: { source: "target.path", include: ["^packages/"] }
      supply: { pre: "empty", post: "empty" }
      extract:
        before: [{ op: "source", of: "pre" }, { op: "lines" }]
        after: [{ op: "source", of: "post" }, { op: "lines" }]
        added: [{ op: "onlyIn", of: "after", notIn: "before" }]
      relate:
        - { id: "nothing-added", relation: { op: "empty", of: "added" }, message: "adds {value}" }

  - id: "docs-stay-bilingual"
    declare:
      mechanism: "companion"
      scope: { source: "target.path", include: ['\.md$'] }
      extract:
        en:
          - { op: "source", of: "target.path" }
          - { op: "keyByPattern", re: '^(.+?)(?<!\.ko)\.md$' }
        koChanged:
          - { op: "source", of: "changes" }
          - { op: "items" }
          - { op: "keyByPattern", re: '^(.+)\.ko\.md$' }
      relate:
        - id: "ko-follows"
          relation: { op: "implies", of: "en", requires: "koChanged" }
          message: "{value} changed without {key}.ko.md"

  - id: "pnpm-only"
    declare:
      mechanism: "forbidden-command"
      scope: { source: "command" }
      extract:
        hits:
          - { op: "source", of: "command" }
          - { op: "lines" }
          - { op: "matches", re: '\bnpm install\b' }
      relate:
        - { id: "no-npm", relation: { op: "empty", of: "hits" }, message: "{value}" }
```

You can move entries from `sessionDisciplines:` to `disciplines:` without changing their bodies.

<a id="delegation"></a>
### Policy locks

Disciplines and five policy blocks (`witness`, `protectedPaths`, `telemetry`, `adapters`, `memory`)
default to `locked: false`. An agent can set `locked: true` without a witness. Unlocking, weakening,
deleting or renaming a locked item, changing its compiled canonical IR or editing a locked block
breaks `policy-lock`. Once any item is locked, adding, changing or removing `witness` also breaks
the lock.

In a session, `policy-lock` blocks changes that break a lock regardless of `--enforce`, unless a
person opens the witness valve. With `--diff`, it follows `--enforce` (default `advise`). The
change-set surface has no witness valve.

<a id="config-layer"></a>
### A config layer

A program that judges many repositories can keep disciplines of its own in a file outside every
judged tree and pass it with `pdks covenant check --config-layer <path>` (the SDK's `configLayer`
field). The layer is a yaml or json file with at most `disciplines`, `sessionDisciplines`, and
`$schema`; any other key refuses the layer with the key named.

```yaml
sessionDisciplines:
  - id: "no-flushall"
    why: "tests share one Redis server"
    declare:
      mechanism: "forbidden-command"
      scope: { source: "command" }
      extract:
        hits:
          - { op: "source", of: "command" }
          - { op: "lines" }
          - { op: "matches", re: '\bFLUSHALL\b' }
      relate:
        - { id: "no-flush", relation: { op: "empty", of: "hits" }, message: "{value}" }
```

Each layer list is appended after the config's list of the same name, and the merged config is
validated as one: the placement constraints apply to layer entries, and an id may not appear in both
files. Everything else — `protectedPaths`, `witness`, `telemetry`, where the world is read — still
comes from the judged project's config and tree. The layer is not added to `protectedPaths`: keeping
it where the judged agents cannot write is the caller's arrangement. A layer that cannot be read or
loaded fails the run closed.

<a id="disciplines"></a>
## `disciplines`

Give each entry a unique `id` and one keyword. Optional `why` explains a block. Use
[`declare`](../declaration-language/index.md) for checks beyond these keywords. Use ECMAScript
regexes on repository-relative paths. In messages, `{value}` and `{key}` show the first violation’s
value and key.

<a id="forbid"></a>
### `forbid`

Refuse exactly one target per entry.

| Key       | Required   | Meaning and default          |
| --------- | ---------- | ---------------------------- |
| `command` | Choose one | Shell line (session)         |
| `added`   | Choose one | New text (session and diff)  |
| `path`    | Choose one | File path (session and diff) |
| `actor`   | Choose one | Subagent action (session)    |
| `edit`    | Choose one | File edit (session)          |

```yaml
disciplines:
  - id: no-publish
    forbid:
      command: { pattern: "^npm publish", message: "Use the release job" }
```

<a id="forbid-command"></a>
### `forbid.command`

Refuse a matching line anywhere in a shell call, including heredoc text (session only).

| Key       | Required | Meaning and default                 |
| --------- | -------- | ----------------------------------- |
| `pattern` | Yes      | ECMAScript regex or list, any match |
| `message` | Yes      | Violation message                   |

```yaml
disciplines:
  - id: no-force
    forbid:
      command: { pattern: '--force\b', message: "Check this command: {value}" }
```

<a id="forbid-added"></a>
### `forbid.added`

Refuse an increase in matching occurrences (session and diff). By default only the first match per
line counts.

| Key              | Required   | Meaning and default                                                                |
| ---------------- | ---------- | ---------------------------------------------------------------------------------- |
| `files`          | Yes        | Path regex or list                                                                 |
| `exclude`        | No         | Path regex or list to skip (default none)                                          |
| `pattern`        | Choose one | ECMAScript regex or list                                                           |
| `patterns`       | Choose one | Same as `pattern`, use only one spelling                                           |
| `multiline`      | No         | Search across lines (false), incompatible with `ignoreComments: true` when enabled |
| `ignoreComments` | No         | Skip lines starting with `//`, `/*` or `*` after whitespace (false)                |
| `message`        | Yes        | Violation message                                                                  |

```yaml
disciplines:
  - id: no-new-todo
    forbid:
      added:
        files: "^src/"
        exclude: '\.test\.ts$'
        pattern: "TODO"
        message: "Resolve {key} in {value}"
```

<a id="forbid-path"></a>
### `forbid.path`

Refuse changes to matching paths (session and diff).

| Key       | Required | Meaning and default                       |
| --------- | -------- | ----------------------------------------- |
| `files`   | Yes      | Path regex or list                        |
| `exclude` | No       | Path regex or list to skip (default none) |
| `pattern` | Yes      | One forbidden path regex                  |
| `message` | Yes      | Violation message                         |

```yaml
disciplines:
  - id: no-temp
    forbid:
      path: { files: "^src/", pattern: '\.tmp$', message: "Remove {value}" }
```

<a id="forbid-actor"></a>
### `forbid.actor`

Refuse an edit or command by a matching subagent (session only).

| Key         | Required   | Meaning and default                        |
| ----------- | ---------- | ------------------------------------------ |
| `files`     | Choose one | Edit paths (regex or list)                 |
| `onCommand` | Choose one | Shell commands (regex or list)             |
| `actor`     | Yes        | Agent type regex or `*` for every subagent |
| `message`   | Yes        | Violation message                          |

```yaml
disciplines:
  - id: reviewers-read-only
    forbid:
      actor: { files: "^src/", actor: "^reviewer$", message: "Leave edits to the author" }
```

<a id="forbid-edit"></a>
### `forbid.edit`

Refuse edits in scope (session only). For an allowed actor, the judge records `passed` and exits 0
with no output under both `block` and `advise`.

| Key          | Required | Meaning and default                       |
| ------------ | -------- | ----------------------------------------- |
| `files`      | Yes      | Path regex or list                        |
| `exclude`    | No       | Path regex or list to skip (default none) |
| `allowActor` | No       | Exempt agent type regex (default none)    |
| `message`    | Yes      | Violation message                         |

```yaml
disciplines:
  - id: generated-only
    forbid:
      edit: { files: "^generated/", allowActor: "^generator$", message: "Run the generator" }
```

<a id="require-before"></a>
### `requireBefore`

Require all listed calls to succeed first (session only). Missing history records `skipped`.

| Key         | Required    | Meaning and default                                                               |
| ----------- | ----------- | --------------------------------------------------------------------------------- |
| `files`     | Choose one  | Edit paths (regex or list)                                                        |
| `onCommand` | Choose one  | Shell commands (regex or list)                                                    |
| `require`   | Yes         | List of one or more items. Each needs one of the four kinds below                 |
| `command`   | Choose one  | Shell command regex                                                               |
| `read`      | Choose one  | Read or `cat` path suffix regex without `^` or `$` anchors                        |
| `tool`      | Choose one  | Tool name regex                                                                   |
| `anyOf`     | Choose one  | List of single-key items (`command`, `read` or `tool`). At least one must succeed |
| `message`   | Conditional | Required on each item unless shared. Item text overrides shared text              |

```yaml
disciplines:
  - id: read-design
    requireBefore:
      files: "^src/"
      require:
        - read: 'design/architecture\.md'
      message: "Read the design first"
```

<a id="keep-lines"></a>
### `keepLines`

Refuse removal of a matching key (session and diff).

| Key       | Required | Meaning and default                                         |
| --------- | -------- | ----------------------------------------------------------- |
| `files`   | Yes      | Path regex or list                                          |
| `exclude` | No       | Path regex or list to skip (default none)                   |
| `pattern` | Yes      | Line regex. The first capture or the whole match is the key |
| `message` | Yes      | Violation message                                           |

```yaml
disciplines:
  - id: keep-license
    keepLines:
      files: "^src/"
      pattern: "^License: (.+)$"
      message: "Keep license {key}"
```

<a id="require-companion"></a>
### `requireCompanion`

Refuse changes to only one file of a pair (diff only). The first capture group on each side must
name the same pair.

| Key          | Required | Meaning and default                                                                         |
| ------------ | -------- | ------------------------------------------------------------------------------------------- |
| `files`      | Yes      | Path regex or list                                                                          |
| `exclude`    | No       | Path regex or list to skip (default none)                                                   |
| `pair`       | Yes      | Two path regexes                                                                            |
| `pair.left`  | Yes      | `left` matches the first path                                                               |
| `pair.right` | Yes      | `right` matches its companion                                                               |
| `message`    | No       | Text or `left` and `right` by changed side. Default `{value} changed without its companion` |

```yaml
disciplines:
  - id: paired-guides
    requireCompanion:
      files: "^guides/"
      pair:
        left: '^guides/(.+)\.en\.md$'
        right: '^guides/(.+)\.ko\.md$'
```

<a id="match-json"></a>
### `matchJson`

Refuse unequal JSON selections (session and diff). Diffs read both whole files from the working
tree.

| Key       | Required | Meaning and default                                                |
| --------- | -------- | ------------------------------------------------------------------ |
| `files`   | No       | Trigger path regex or list. Defaults to changes to either file     |
| `left`    | Yes      | First selection                                                    |
| `right`   | Yes      | Second selection                                                   |
| `file`    | Yes      | `left.file` and `right.file` are literal repository-relative paths |
| `path`    | Yes      | `left.path` and `right.path` select fields by dot path             |
| `message` | Yes      | Violation message                                                  |

```yaml
disciplines:
  - id: same-version
    matchJson:
      left: { file: package.json, path: version }
      right: { file: release.json, path: app.version }
      message: "Align the release versions"
```

<a id="enforce"></a>
### `enforce`

Default `advise` records `advised` and continues. `block` stops a session call or a diff check with
`--enforce block` (exit 2). An unjudgeable body blocks at either level.

<a id="locked"></a>
### `locked`

Default `false`. With `true`, `policy-lock` protects the compiled entry against changes, removal and
unlocking. See [policy locks](#delegation).

<a id="draft"></a>
### `draft`

Use `{ id: benchmark, why: "Measure performance claims", draft: true }` for a promise you cannot
judge yet. Only `locked` is optional. `pdks explain` shows `unpromoted`. Neither surface records a
verdict.
