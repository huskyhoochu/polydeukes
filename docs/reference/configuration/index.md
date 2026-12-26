# Configuration reference

**English** · [한국어](index.ko.md)

Each section describes one key in `polydeukes.config.yaml`.
[Configuring Polydeukes](../../how-to/configure-project.md) explains how Polydeukes finds the file,
what happens if discovery fails, and how to connect your IDE. For example verdicts, see
[What enforcement looks like](../../how-to/configure-project.md#choose-advise-or-block).

For the complete syntax of relations and extraction steps, see the
[Declaration language reference](../declaration-language/index.md).

<a id="protectedpaths"></a>
## `protectedPaths`

Optional. Raw path patterns whose files the covenants protect from modification — by editor tools
and by shell commands alike (`sed -i`, `tee`, redirects, heredocs, parent-directory moves). Entries
are normalized (trimmed, deduplicated) at resolve time. An empty-string entry is rejected at load
time — it carries no path meaning.

```yaml
protectedPaths:
  - "packages/core/src"
  - ".claude/hooks"
```

Entries name paths inside the repository root, matching the same name at any depth, including
ancestors and descendants. On the tool axis (Edit/Write/apply_patch and other mutating tools), the
adapter's proven target is placed against that root before comparison; a target outside it matches
no repository-relative entry. With `biome.json` protected, a Write to `/tmp/x/biome.json` is judged
and upheld, while a Write to `<root>/sub/biome.json` breaks. The adapter also supplies the real path
of a target reached through a link, so a link outside the repository pointing inside is judged under
its real name. A proven path such as `a/../x`, where `..` cancels a name the path itself writes, is
compared by name without placement.

A call without file-change evidence compares mentions in its arguments by name wherever the path
lies. The shell axis also compares by name: a command mentioning a protected name breaks whatever
its working directory or the location the path spells, because command text does not settle where it
runs or what a path resolves to. Use Write/Edit to create a same-named file outside the repository.

An entry starting with `/` or `..` is compared as written, without placement. Use such an entry to
protect a file outside the repository on the tool axis, such as a user-level host settings file
under the home directory. Repository-relative entries `.claude/settings.json` and
`.codex/config.toml` do not match tool targets with those names under the home directory.

**The config file protects itself.** The discovered config file is automatically appended to
`protectedPaths` — an edit that would lower your own gates goes through the same judge as everything
else. If the file that declares the disciplines were not itself under the disciplines, the whole
chain would be decoration.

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

**Placement follows what a declaration reads.** A transcript reader is written in
`sessionDisciplines` and is never compiled for a change set; a `changes` reader is written in
`disciplines` and is skipped on the session surface. The two lists and their placement constraints
are in [the discipline lists](#discipline-lists).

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
failure or repair, the command checks the selected path against root config names, the declared
delegate and any `--config-layer` file. It follows symbolic links and checks hard links on Unix. If
it cannot establish that the paths are separate, it exits 2 and writes no row. Change the flag,
environment variable or configured path that selected the log and retry.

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

The two lists name their purposes. Placement is derived from what a declaration reads, not chosen by
the author: a session channel puts it in `sessionDisciplines`; everything else, including a
`changes` reader, belongs in `disciplines`.

| List                 | Purpose                    | What its declarations read                                                                         |
| -------------------- | -------------------------- | -------------------------------------------------------------------------------------------------- |
| `disciplines`        | Result verification        | `target.path`, `pre`, `post`, `state`, `file` sources, or `changes`. Drafts live here too.         |
| `sessionDisciplines` | Process and human evidence | At least one of `command`, the transcript, the `sidecar` channel, or `actor`, and never `changes`. |

The change-set surface judges every declared entry in `disciplines` before the work is recorded in
the repository. The session surface also judges an entry at the violating call when one call is
enough to compute it: the changed file's own `pre`/`post`/`state`, `target.path`, and `file`
sources. A `changes` reader is skipped on the session surface because one live call carries no
change set; a call whose target is in its scope records `skipped <id> <path> no-observation`. Only
the session surface judges `sessionDisciplines`.

The session surface is one call a host observed before it ran — an adapter hook, or a program
calling the SDK with an input IR. It carries the command line, the conversation history, the
spawn-record channel, and the actor, and it does not carry the finished change set. The change-set
surface is `pdks covenant check --diff` over a change set some producer finished. It carries
`changes`, and it carries no command line, no history, and no actor.

<a id="channel-to-list"></a>
### Channel to list

Each channel appears in a declaration in a fixed syntactic position, and the loader reads those
positions to derive the list.

| Channel          | How it appears in a declaration                                                      | List                 |
| ---------------- | ------------------------------------------------------------------------------------ | -------------------- |
| `transcript`     | `sources: { session: { transcript: true } }`                                         | `sessionDisciplines` |
| `channel`        | `sources: { spawns: { sidecar: true } }`                                             | `sessionDisciplines` |
| `command`        | `scope: { source: 'command' }`, or `{ op: 'source', of: 'command' }` in any pipeline | `sessionDisciplines` |
| `actor`          | `{ op: 'source', of: 'actor' }` in any pipeline                                      | `sessionDisciplines` |
| `changes`        | `{ op: 'source', of: 'changes' }` in any pipeline                                    | `disciplines`        |
| none of the five | the declaration reads the changed file and `file` sources alone                      | `disciplines`        |

A `witness` block's own `extract` is walked with the body's, so a valve reading the transcript puts
its entry in `sessionDisciplines` like any other transcript reader.

<a id="placement-rule"></a>
### Placement constraints

`disciplines` takes entries reading no session channel, including `changes` readers, plus every
draft. `sessionDisciplines` takes entries reading at least one session channel and not `changes`. A
misplaced entry is a `ConfigValidationError` at load time on both surfaces; the message names the
entry, the channels it reads, and the list it belongs in:

```text
disciplines[7] ('merge-is-the-users-call') reads transcript, command: it belongs in sessionDisciplines
```

A declaration reading both `changes` and a session channel is invalid in every list, because no
surface observes both at once:

```text
sessionDisciplines[2] ('pairs-across-a-session') reads transcript, changes: no surface observes both changes and a session channel
```

A draft binds nothing — it carries no declaration — so it belongs in `disciplines`, and a draft
written in `sessionDisciplines` is refused with `a draft belongs in disciplines`.

Each ID must be unique across both lists because `pdks explain` and other telemetry readers identify
entries by label alone. The labels `self-mod`, `shell-mod`, `transcript-mod`, `covenant-check`,
`shell-unjudgeable`, and `baseline` are always reserved. When `delegation.mode: review` is active,
`delegation-review` is also reserved.

<a id="lists-in-practice"></a>
### What each surface compiles

`pdks covenant check` reading an input IR on stdin compiles every entry in `disciplines` followed by
`sessionDisciplines`. A `changes` reader among them is recorded as `skipped` rather than judged for
an in-scope file change. A compile fault in it is a load error on both surfaces. With `--diff`, the
command compiles `disciplines` only. `pdks explain` prints the two sections:
`disciplines <n> · sessionDisciplines <m>` in the session header and `disciplines <n>` in the
change-set header. Counts describe the lists as written; the session tally counts `changes` readers
under `skip`.

```yaml
disciplines: # result verification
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

sessionDisciplines: # the session surface only — reads command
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

Moving an entry between lists is the whole edit: the entry's body is unchanged by the move, and the
loader is what says whether the new place is the right one.

<a id="delegation"></a>
### `delegation`

Keep policy and any disciplines that must stay in force in the protected root config. To let an
agent edit other disciplines, create `disciplines.yaml` in the project root with `disciplines: []`.
From your terminal, move the entries you want to delegate into the corresponding lists there and add
this declaration to the root config.

```yaml
delegation: { mode: review, path: disciplines.yaml }
```

Both fields are required. New projects created by `pdks init` start in `review`. An existing root
without this declaration stays strict, including after another init. In your terminal, switch
between `review` and `open` by changing only `mode`. To return to strict or downgrade, move the
entries back and remove the declaration. Check each transition with `pdks explain`.

In `review`, removing an ID, changing a declaration to a draft or lowering `block` to explicit or
implicit `advise` records one `advised delegation-review` row per edit or diff. Look for the
relative path and a JSON array such as `[{"id":"db","kind":"lowered"}]` in the log, even if your
host hides stderr. A rename removes the old ID. Changes to scope or wording alone produce no
warning. The advisory itself exits 0 even with `--enforce block`. In `open` the same validation
applies without this advisory.
**In either mode an agent can weaken a delegated block and retry
the same action.**
Keep durable blocks in the root.

Use a project-relative regular file with no links in its path. Avoid absolute paths, empty, `.` or
`..` components, surrounding whitespace, control characters, colons, backslashes, Git metadata, root
config names, protected paths, the baseline, the log and the external layer. Review mode reserves
the ID `delegation-review` for diagnostics. The file accepts only `disciplines`,
`sessionDisciplines` and an optional string `$schema`. Each list runs in root, delegated, then
external layer order. IDs must be unique across both lists and all files. Both judgment surfaces,
`explain` and `gain` read the delegated file automatically. The protected list, baseline coverage
and log location still come from the root.

Session edits use the configuration on disk. A single edit of the delegated file must supply its
current text and a complete replacement that loads with the other files. The new entries take effect
on the next call. A witness cannot authorize an invalid replacement, deletion of the file or a
combined edit with protected files. Shell reads, `git add` and commit messages may name the
delegated file.

In both modes the session blocks detected writes through redirects, `tee` and `sed -i`. It also
checks literal operands of direct commands against the file and its parent directories. These
include `rm` (including `rm -rf`), either end of `mv`, `git rm`, `git mv`, paths after `--` in
`git checkout`, the destination of `cp`, files sized by `truncate` and `dd of=…`. A copy into a
parent directory can be blocked even if it would create a different file. Reading the file with `cp`
or `dd if=…` alone is allowed.

The check compares paths as written and relative to the reported working directory. It can miss
writes through scripts, expansions, other command forms or a directory change within the line. The
next load detects an invalid or missing file. Restore a missing file from your terminal. See
[config recovery](../../troubleshooting.md#invalid-config).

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

Optional. Each entry is one discipline: a practice the team imposes on itself, declared as data.
Everything in this section applies to an entry in either list; which list an entry is written in is
decided by [the placement constraints](#placement-rule), and `sessionDisciplines` takes the same
entry shape as `disciplines` minus the draft form. A judged entry carries a `declare` block — the
one judged form, a declaration whose `scope` lives inside the block — an `id` (the telemetry label),
and optionally a `why` (the reason, which travels with the block message the agent reads) and an
`enforce` level. The closed key set is `id` · `why` · `enforce` · `declare`; any other key is
refused.

**`draft` — an unpromoted entry.** The one shape that carries no predicate:
`{ id, why, draft: true }` and nothing else. A draft registers a practice as prose ahead of its
promotion — it makes no judgment and no telemetry record on either surface, and `pdks explain` shows
it as `unpromoted`. `why` is required here (the prose is the entry's whole body), and the marker
must be the literal `true` — a draft is declared, never inferred, so an entry with neither a
predicate nor `draft: true` is still a validation error, and `draft: false` is rejected as dead
data.

```yaml
disciplines:
  - id: "benchmark-supports-performance-claim"
    why: "a performance claim must be supported by a fresh benchmark run during judgment."
    draft: true
```

A bilingual mirror pair is not a draft. The engine already judges that shape as `companion` (this
repository's `docs-stay-bilingual` entry). Use `draft: true` only for a promise the current grammar
cannot express.

A `why` is never judged — it changes no verdict. It is appended to the break message once a verdict
has blocked, so whoever reads the block gets the rationale in the same line instead of having to
open this file. A `why` spanning several lines is folded to spaces: the message is one line.

**`enforce` — the entry's own level.** Optional on any judged entry: `block` or `advise`.
**Absent means `advise`.** Under `advise` a break is recorded as an `advised` telemetry event and
the call proceeds (exit 0), with the break message still written to stderr; `block` is the promotion
— it pins the entry at block. The config carries no surface-level enforcement key: absent or
`advise` means `advised` on both surfaces, `block` means exit 2 on the session surface and on a
change-set check run with `--enforce block` (the change-set surface's default posture is advise for
every verdict). An unjudgeable body (never built, or one that cannot be loaded) still blocks
whatever the level. A draft carries no `enforce`; any other value is rejected at load time.
`pdks explain` prints the level an entry declares (`enforce: block` or `enforce: advise`) on both
surfaces and leaves an absent one unmarked; the session header states the default.

```yaml
- id: "hooks-stay-armed"
  why: "a command that disarms or reroutes the git gate is a gate bypass in itself."
  enforce: advise
  declare:
    mechanism: "forbidden-command"
    scope: { source: "command" }
    extract:
      hits:
        - { op: "source", of: "command" }
        - { op: "lines" }
        - {
            op: "matches",
            re: 'git\b[^|;&]*\bcommit\b[^|;&]*\s(--no-verify\b|-[a-zA-Z]*n)|(?i:core\.hooksPath)',
          }
    relate:
      - { id: "gates-armed", relation: { op: "empty", of: "hits" }, message: "{value}" }
```

**Added-direction content is a declaration.** A promise about what an edit _adds_ — a banned word, a
stray `.only`, a citation that resolves nowhere — is written as an `added-only` declaration: `pre`
and `post` are each cut into lines and keyed by the match, `onlyIn` keeps what `post` has and `pre`
lacks, and `empty` over that difference is the verdict. Existing occurrences are forgiven, so
adopting the discipline never blocks a legacy codebase. `supply: empty` is what lets a file creation
(no `pre`) count as all-added and a deletion (no `post`) as adding nothing; the `scope` block
replaces `in`/`except` with regular expressions over the path. It takes two lists, `include` and
`exclude`: a path is in scope when it matches at least one `include` pattern (an absent `include`
admits every path) and matches no `exclude` pattern. `excludeIgnoreCase: true` makes the `exclude`
patterns case-insensitive; `include` is always case-sensitive.

```yaml
disciplines:
  - id: "no-focused-tests-in-src"
    why: "a focused test must not land in shared source."
    declare:
      mechanism: "added-only"
      scope: { source: "target.path", include: ["^src/", "^test/"] }
      supply: { pre: "empty", post: "empty" }
      extract:
        before:
          - { op: "source", of: "pre" }
          - { op: "lines" }
          - { op: "keyByPattern", re: '(\.only\()' }
        after:
          - { op: "source", of: "post" }
          - { op: "lines" }
          - { op: "keyByPattern", re: '(\.only\()' }
        added:
          - { op: "onlyIn", of: "after", notIn: "before", count: true }
      relate:
        - id: "nothing-added"
          relation: { op: "empty", of: "added" }
          message: "adds {key}: {value}"
```

The key is the match text. With `count: true`, `onlyIn` compares how many times each key occurs, so
a second `.only(` in a file that already has one is reported; without it, a line carrying a match
the file already has anywhere is forgiven. A line carrying two new words surfaces only the first
match; the second appears on a later judgment
**after that first
match is removed**.
Re-judging the same input yields the same first match.

**A frozen path is a declaration too.** A file that may be created once and never modified or
deleted: `pre` present means a modification, `post` absent means a deletion, and either breaks.
Creating the file, including with empty contents (`post: ''`), passes.

```yaml
- id: "archived-records-stay-frozen"
  why: "an archive that can be edited is not an archive."
  declare:
    mechanism: "self-absolution-ban"
    scope: { source: "target.path", include: ["^records/archive/"] }
    supply: { pre: "empty", post: "empty" }
    extract:
      prior: [{ op: "source", of: "pre" }]
      here: [{ op: "source", of: "target.path" }]
      after: [{ op: "source", of: "post" }]
      deleted: [{ op: "onlyIn", of: "here", notIn: "after" }]
      touched: [{ op: "union", of: ["prior", "deleted"] }]
    relate:
      - { id: "frozen", relation: { op: "empty", of: "touched" }, message: "{value} is frozen" }
```

**A command line is a source.** On the session surface a shell call carries its command line as the
fixed source `command`, and a call that changes no file is still one observation — it is judged as a
world of its own, with subject `-`. A `forbidden-command` declaration reads that source, cuts it
into lines, keeps the lines a pattern matches, and requires the result to be `empty`. It scopes on
`command` so that only shell calls are admitted: an Edit carries no command line, and a declaration
reading a source its world lacks is unjudgeable. A multi-line command is judged line by line, so `^`
means the start of a line; a pattern that would span a line boundary does not match. The `command`
source is the command text as written. A heredoc body is part of it whether or not its delimiter is
quoted. After `lines`, a `matches` step matches a body line containing the matching token. What the
receiving command does with its stdin is not judged. Whether that data becomes a file write is
judged by the shell-evidence path. A script fed to an interpreter is data to bash and a program to
the interpreter.

```yaml
- id: "hooks-stay-armed"
  why: "a command that disarms or reroutes the git gate is a gate bypass in itself."
  declare:
    mechanism: "forbidden-command"
    scope: { source: "command" }
    extract:
      hits:
        - { op: "source", of: "command" }
        - { op: "lines" }
        - {
            op: "matches",
            re: 'git\b[^|;&]*\bcommit\b[^|;&]*\s(--no-verify\b|-[a-zA-Z]*n)|(?i:core\.hooksPath)',
          }
    relate:
      - { id: "gates-armed", relation: { op: "empty", of: "hits" }, message: "{value}" }
```

**A precedent is a declaration over the session.** Most declarations ask "is this change itself
bad"; a `precedent` asks whether a required step happened earlier in the session. The change is
legitimate — what is missing is the procedure in front of it, so what gets judged is the session
history: `sources: { session: { transcript: true } }` hands the declaration the user turns and tool
calls as one snapshot, `toolUses` picks the calls, `filter` keeps the ones that ran and
**succeeded**, `select` reaches the command line, and `matches` finds the required one; `nonEmpty`
is the verdict. A call the covenant blocked, one a human refused, and one that simply failed are not
precedent. The pattern is matched anywhere in a command line — a line that merely mentions the
command counts, a declared limit. `supply: { session: 'pass' }` is what disposes of an absent
session on a host that proves none; an entry reading the transcript is written in
`sessionDisciplines`, so a change set never compiles it at all.

```yaml
- id: "dependency-needs-npm-view"
  why: "a dependency version must be measured before it is written."
  declare:
    mechanism: "precedent"
    scope: { source: "target.path", include: ['^(packages/[^/]+/)?package\.json$'] }
    sources: { session: { transcript: true } }
    supply: { session: "pass" }
    extract:
      npmView:
        - { op: "source", of: "session" }
        - { op: "toolUses", actions: ["shell"] }
        - { op: "filter", when: [{ field: "succeeded", eq: true }] }
        - { op: "select", path: "command" }
        - { op: "matches", re: '\bnpm view ' }
    relate:
      - {
          id: "npm-view",
          relation: { op: "nonEmpty", of: "npmView" },
          message: "no successful npm view precedes this manifest edit",
        }
```

`toolUses` filters calls by normalized `actions` (`shell`, `read`, `edit`, `spawn`) so one
declaration carries across hosts, reading `command`, `paths`, or `role` directly rather than
host-specific `args`. A `toolUses` step yields these normalized fields only when it has `actions`.
Without `actions`, each call has only `index`, `name`, `args`, and `succeeded`, so declarations
written before the normalized fields existed read the same values as before. A later `filter`,
`select`, or `afterLast` that reads `action`, `command`, `paths`, or `role` therefore needs
`actions` on the `toolUses` step.

For a spawn of one agent kind, use `toolUses` with `actions: ["spawn"]` followed by `filter` on
`role` (legacy `subagentType` still reads `args.subagent_type`). For MCP or host-specific tool names
that carry no `action`, use `toolUses` without `actions` or `names`, then `field name` and `matches`
over the tool's name. The other history mechanisms read the same snapshot — `phase-order` relates
two spawn ordinals with `ordered`, `turn-locality` keeps the user turns inside a time window
(`userTexts → ageMs → filter lte`), and `stated-ground` requires a user turn matching a pattern; the
last two are usually scoped on `command`, so that only the shell call they apply to is judged.

**A caution on line anchors.** A declaration's `lines` step splits the text first, so `^` inside
`keyByPattern` or `matches` after it is the start of a line. A pattern that stops mid-value — say at
the first digit of a version — keys `4.0.5` and `4.0.6` alike, so a bump adds nothing to an
added-only difference and the discipline silently passes: make the pattern span the whole value that
can change. Both failure shapes compile, run, and answer `passed`, so measure a new entry against a
real file and a realistic edit.

**Witnesses and precedent evidence are different.** A pattern seeking precedent evidence must
distinguish the required action from a mere mention. Session evidence lives on the AI's own surface,
so it is not forgery-proof; the design relies on the least effortful way to satisfy the check being
to actually run the command, which is the behaviour the discipline exists to induce. A pattern alone
does not eliminate the possibility of forged evidence. Test both valid and violating cases.

**`declare` — declaration family.** One judgment written as data, in the algebra grammar the core
publishes as `algebra-declaration.schema.json`: `judge = relate ∘ extract`. The block carries the
declaration's `scope`, `sources`, `supply`, `extract`, `relate`, and optional `witness`; the entry's
`id` is the declaration's name, so the block never carries a `discipline` key, and
`in`/`except`/`when` are refused — the `scope` block is the scope.

```yaml
- id: "db-files-only-under-data"
  why: "a *.db file may exist only under data/"
  declare:
    mechanism: "naming"
    scope: { source: "target.path", include: ['\.db$'] }
    extract:
      outside:
        - { op: "source", of: "target.path" }
        - { op: "matches", re: "^(?!data/)" }
    relate:
      - id: "placed"
        relation: { op: "empty", of: "outside" }
        message: "{value} is outside data/"
```

This repository's live config uses the same mechanism with `.polydeukes/` as
`sqlite-only-under-polydeukes`.

Each observation is judged as one **world** with seven source names: `target.path` (the
repo-relative path), `pre` and `post` (the file's text on the side the change carries — a creation
has no `pre`, a deletion no `post`), `state` (`{ pre, post }`, present only on a modification), and
`changes` (every path the change set changes), and `command` (the shell call's command line —
present on a shell call only, and a shell call that changes no file is one world of its own, so a
declaration scoped on `command` sees it while one scoped on `target.path` does not), and `actor`
(the observation's actor — described below). A declaration that reads `changes` is written in
`disciplines` and judged on the change-set surface. The session surface records it as `skipped`
because one call is not a finished change set. This repository's live config carries one —
`docs-stay-bilingual`, an `implies` over the `.md`/`.ko.md` pair, advised on the change-set surface
when one side is staged without the other. A declaration that needs a file outside the target names
it in a `sources` block, `sources: { en: { file: 'locales/en.json' } }`, and reads it as
`{ op: 'source', of: 'en' }`; the path is repo-relative (no leading `/`, no `..` segment) and the
name may not be one of the seven. Named files are read from the current working tree. A session
change to a named file supplies its proposed post-state; a diff modification supplies only added
lines, so the named file is read in full from disk on that surface. Partially staged changes and ref
comparisons still use current working-tree contents for named files. A second kind,
`sources: { spawns: { sidecar: true } }`, names the session's spawn-record channel instead of a path
— the subagent records the host keeps beside the transcript, supplied as one JSON array; where the
channel lives is the surface's fact, so the value is the marker `true`, and on the change-set
surface (which has no session) the channel is always absent. A third kind,
`sources: { session: { transcript: true } }`, names the session's own conversation history — the
user turns and tool calls the surface reads, handed to the declaration as one snapshot whose entries
carry their observation ordinal; the history steps (`toolUses`, `userTexts`, `first`, `ageMs`) read
it, and `agentType` reads the parsed sidecar and requires `is`, the agent type to keep
(`{ op: 'agentType', is: 'tdd-test-writer' }`); without it the step does not compile and the config
does not load. This repository's live config carries one — `tests-before-implementation`, an
`ordered` over the ordinals of two subagent spawns, written in `sessionDisciplines`. The seventh
fixed name, `actor`, is the observation's actor — `{ agentType }` inside a subagent, `{}` in the
main session, absent where the surface proves none (the change-set surface) — read as
`{ op: 'source', of: 'actor' }` followed by `select` on `agentType`; it derives the `actor` axis the
`producer-owned` and `actor-scope` mechanisms require, and this repository's live config carries one
of each (`tests-are-the-writers`, `commits-come-from-the-main-session`). A `supply` key must name
one of the seven fixed sources or one of the declaration's own `sources`; any other key is refused.
A source the change does not carry is absent, and the declaration's `supply` block says what that
means: `error` (the default) makes the call unjudgeable — recorded `blocked` at either enforce level
— `pass` leaves it unjudged, and `empty` reads the absent side as an empty item list and judges on.
`empty` is what lets an added-only declaration see a creation as all-added and a deletion as adding
nothing; it does not apply to `state`, the paired source. A declaration comparing before with after
therefore needs `supply: { state: pass }` to let a file creation through.

A break is recorded like any other family's, with one addition: the telemetry row carries a fifth
field naming the elements the relation failed on (at most eight per relate entry, with the true
count beside them). A `skipped` row uses the same field for a reason token instead —
`no-observation` (the surface has no channel for what the entry reads) or `supply-pass` (the
declaration's own `supply: pass` let an absent source through). A block that cannot compile makes
the config invalid instead of recording a row. Every declaration also names its `mechanism` — one of
seventeen catalogue names such as `naming`, `companion`, or `pairing` — and the validator refuses a
name whose shape the declaration does not match: the axes its sources derive (`change` for the fixed
names other than `actor`, `actor` for `actor`, `world` for a `file` or `sidecar` source, `history`
for a `transcript` source) and the relations it relates must fall inside what that name admits. A
block the compiler cannot resolve — a step name outside the registry, an argument outside a step's
keys — makes the config invalid, and the error names its location. A shell write within a content
discipline’s scope has no file-content observation, so it records `skipped` with `no-observation`.
Inspect the finished change using a diff. The declaration's own `witness` block joins the human's
witness as a second way to open a blocked verdict.

Adding a discipline is a data edit — no code, no plumbing. Record a draft for a requirement the
current grammar cannot judge.
