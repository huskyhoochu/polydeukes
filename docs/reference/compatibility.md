# Compatibility policy

**English** · [한국어](./compatibility.ko.md)

This policy applies from v1.0.0.

<a id="versioning"></a>
## Versioning

| Release | Changes                                                                                                                                 |
| ------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| Major   | Breaking changes to a guaranteed surface: removing or renaming an item, changing its meaning, or making previously valid input invalid. |
| Minor   | Backward-compatible additions: new config keys, extract operations, flags, optional JSON fields, and SDK exports.                       |
| Patch   | Bug fixes, documentation and prose fixes, and internal refactors.                                                                       |

<a id="deprecation"></a>
## Deprecation

A guaranteed item is marked deprecated in at least one minor release before the major release that
removes it. It keeps working until that major release.

<a id="before-1-0"></a>
### Before 1.0, migrate two configuration keys

We plan to remove two 0.x spellings before 1.0. Migrate while the current release still reads them.

- Append the entries from `sessionDisciplines` to `disciplines`, keeping IDs and bodies intact, then
  remove the old key. The judge routes session-only entries by the evidence they read.
- The `subagentType` argument of `toolUses` reads the original call arguments. Check
  [host support](./host-support.md#normalized-actions) and test whether `actions: ['spawn']`
  followed by a `role` filter selects the same calls. Simply dropping the filter can match other
  roles.

Run `pdks explain` and test one violation and one valid case for each migrated entry. The
session-only count does not indicate whether the old key is present.

<a id="guaranteed"></a>
## Guaranteed surfaces

<a id="guaranteed-configuration"></a>
### Configuration

Each project uses one root configuration file. The runtime accepts `polydeukes.config.yaml`,
`polydeukes.config.yml`, or `polydeukes.config.json`. `schema/polydeukes.schema.json` defines the
top-level keys and reserved discipline IDs listed below.

| Item                             | Guaranteed names                                                                                                      |
| -------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| 7 top-level keys                 | `$schema`, `protectedPaths`, `adapters`, `memory`, `telemetry`, `disciplines`, `witness`                              |
| 5 authoring keywords             | `forbid` (`command`, `added`, `path`, `actor`, `edit`), `requireBefore`, `keepLines`, `requireCompanion`, `matchJson` |
| 5 lockable policy blocks         | `witness`, `protectedPaths`, `telemetry`, `adapters`, `memory`                                                        |
| 7 always-reserved discipline IDs | `self-mod`, `shell-mod`, `transcript-mod`, `covenant-check`, `shell-unjudgeable`, `baseline`, `policy-lock`           |

**Unified discipline list and routing.** You can place every discipline in the single root
`disciplines` list. At load time, `pdks` compiles each entry and routes it deterministically by the
evidence channels its compiled declaration binds: entries binding a session channel (`transcript`,
`channel`, `command`, or `actor`) route to the session surface, while entries binding no session
channel route to `disciplines` (judged on both surfaces; entries reading `changes` are judged on the
change-set surface and recorded as `skipped` on the session surface). A single entry cannot bind
both `changes` and a session channel.

**Authoring keywords and derived IR.** Each judged discipline uses either one of the five authoring
keywords (`forbid` with exactly one target key — `command`, `added`, `path`, `actor`, or `edit` —
`requireBefore`, `keepLines`, `requireCompanion`, or `matchJson`) or a direct `declare` block.
`pdks` compiles the root configuration into declaration IR in memory on every run.
`.polydeukes/generated.yaml` is maintained as a derived IR snapshot for inspection and tooling;
treat this snapshot as read-only, because the judge never reads or trusts it as runtime truth.

**Per-discipline and per-policy-block locking (`policy-lock`).** Both disciplines and the five
policy blocks (`witness`, `protectedPaths`, `telemetry`, `adapters`, `memory`) default to
`locked: false` so teams can author and tune configuration before locking it (`protectedPaths`
accepts either an array of paths or `{ locked, paths }`). Locking can only tighten in one direction:
setting `locked: false` to `true` (or raising `enforce` from `advise` to `block`) is allowed without
a witness, whereas unlocking (`true` to `false` or omitting `locked`), weakening (`block` to
`advise` or converting to `draft: true`), deleting, renaming, or changing the compiled canonical IR
of a locked discipline — or changing or deleting a locked policy block — breaks `policy-lock`.
Whenever at least one discipline or policy block is `locked: true`, the `witness` block is
implicitly protected as the trust root: modifying, deleting, or adding `witness` also breaks
`policy-lock`. In a session, `policy-lock` blocks these changes regardless of `--enforce`, unless a
human opens the witness valve. With `--diff`, it follows `--enforce` (`advise` by default). The
change-set surface has no witness valve.

File-tool edits to the root configuration file are judged by `policy-lock` rather than whole-file
`self-mod` lockout. `shell-mod` blocks shell commands naming the root configuration unless it can
prove they are read-only. Listing the filename in `protectedPaths` locks the whole file under
`self-mod`.

See the [configuration reference](./configuration/index.md).

<a id="guaranteed-declarations"></a>
### Declaration language

The declaration contract is defined by `schema/algebra-declaration.schema.json`. The five authoring
keywords compile into this declaration IR, and a direct `declare` block writes a declaration without
lowering.

| Item          | Guaranteed names                                                               |
| ------------- | ------------------------------------------------------------------------------ |
| Blocks        | `sources`, `scope`, `supply`, `extract`, `relate`, `witness`                   |
| 17 mechanisms | The names in the [mechanism table](./declaration-language/index.md#mechanisms) |
| 7 relations   | `empty`, `nonEmpty`, `equal`, `subset`, `implies`, `ordered`, `unchanged`      |
| 3 combinators | `union`, `onlyIn`, `intersect`                                                 |
| 4 axes        | `change`, `world`, `history`, `actor`                                          |

Standalone declarations require `discipline` under `algebra-declaration.schema.json`. In a config
entry’s `declare` block, omit `discipline`. The entry’s `id` supplies the declaration name.

<a id="guaranteed-cli"></a>
### CLI and processes

Documented subcommands and flags of `pdks`, `pdks-memory`, `pdks-claude-code`, `pdks-codex`, and
`pdks-antigravity` are guaranteed.

Each executable accepts `--version` or `-V` as its only argument. It prints
`<binary-name> <version>` followed by a newline on stdout and exits `0`.

`pdks covenant check` writes nothing to stdout. Its exit codes are:

| Exit code | Meaning                                             |
| --------- | --------------------------------------------------- |
| `0`       | The judgment did not block.                         |
| `2`       | A blocked break, or a usage, config, or load error. |
| `3`       | The input could not be read, so nothing was judged. |

The data shapes in `schema/covenant-input.schema.json` (input) and
`schema/memory-search-output.schema.json` (`memory search --json` output) are guaranteed. See
[input IR and schemas](./packages/core.md) and [`pdks covenant check`](./cli/covenant-check.md).

<a id="guaranteed-sdks"></a>
### SDKs

| SDK                                                         | Guaranteed functions                                  |
| ----------------------------------------------------------- | ----------------------------------------------------- |
| [TypeScript `@polydeukes/sdk-ts`](./packages/sdk-ts.md)     | `checkCovenant`, `checkChangeSet`, `memorySearch`     |
| [Rust crate `polydeukes-sdk`](./packages/sdk-rust.md)       | `check_covenant`, `check_change_set`, `memory_search` |
| [Python package `polydeukes-sdk`](./packages/sdk-python.md) | `check_covenant`, `check_change_set`, `memory_search` |

Their exported spec, verdict, and outcome types are also guaranteed.

Adding optional JSON fields is a Minor change across all three SDKs. In Rust, schema-generated types
in `ir` and `memory` are `#[non_exhaustive]`. Construct structs with `::builder()` and finish with
`try_into()?`. Adding a field to an existing enum variant such as `FileChange::Create` or to a
hand-written `*Spec` struct requires a Major release.

<a id="guaranteed-telemetry"></a>
### Telemetry

The default log path is `.polydeukes/roi.log`, configured by `telemetry.logPath`.

Each line has four or five tab-separated fields: timestamp, event, label, subject, and an optional
fifth field. On `skipped`, the fifth field is the skip reason. On other events, it is a JSON array
of witnesses.

| Item           | Guaranteed values                                                      |
| -------------- | ---------------------------------------------------------------------- |
| 6 events       | `passed`, `blocked`, `witnessed`, `advised`, `skipped`, `unattributed` |
| 3 skip reasons | `no-observation`, `config-fault`, `supply-pass`                        |

Adding an event name or skip reason is a Minor change. Both `pdks` and external log consumers must
ignore well-formed rows with unknown event names and accept unknown, non-empty skip reasons on
`skipped` rows. Neither case counts as a malformed row.

See [reading telemetry rows](./cli/covenant-check.md#reading-rows). The keys of
[`pdks gain --json` (`schemaVersion: 1`)](./cli/gain.md#gain-json) are guaranteed.

<a id="not-guaranteed"></a>
## Not guaranteed

The following may change in any release:

- Wording and formatting of human-readable stderr and stdout, except substrings documented as
  contract and `--json` output.
- Text layout of `pdks explain` and `pdks gain`. For machines, use `pdks gain --json`.
  `pdks explain` has no JSON output.
- Internal runtime files and derived snapshot formatting: `.polydeukes/*-sessions/`,
  `.polydeukes/memory-log.jsonl`, and `.polydeukes/generated.yaml` (treat this snapshot as
  read-only; the judge never reads it as runtime truth).

<a id="upgrade-skill"></a>
## Upgrade the authoring skill

Adapter `init` never overwrites an existing `discipline-draft` skill. To refresh it, delete the old
`discipline-draft/SKILL.md` and [run the adapter’s init again](./cli/init.md).

<a id="upgrade-v0-30"></a>
## Upgrading from v0.28.x or v0.29.x to v0.30.0

Pre-1.0 minor releases can change the configuration contract before v1.0.0 freezes it. v0.30.0
consolidates configuration into a single root file and shifts protection from whole-file lockout to
per-item locking:

- **Whole-file `self-mod` lockout replaced by `policy-lock`.** In v0.28.x and v0.29.x, the
  discovered root configuration file was added automatically to `protectedPaths`, locking the whole
  file under `self-mod`. In v0.30.0, file-tool edits to the root configuration file are judged per
  discipline and per policy block by `policy-lock`. `shell-mod` still blocks shell commands that
  mention the root configuration file. If you still want whole-file `self-mod` lockout, list your
  root configuration filename explicitly in `protectedPaths`.
- **Global default `locked: false` and one-way locking.** Omitting `locked` defaults to `false` on
  both disciplines and policy blocks, so existing entries upgraded from v0.28.x or v0.29.x start
  unlocked while you author and tune them. Locking can only tighten in one direction: setting
  `false` to `true` is allowed without a witness, whereas setting `true` to `false`, weakening,
  deleting, renaming, or changing compiled canonical IR breaks `policy-lock`. In a session,
  `policy-lock` blocks these changes regardless of `--enforce`, unless a human opens the witness
  valve. With `--diff`, it follows `--enforce` (`advise` by default), and the change-set surface has
  no witness valve. After upgrading, run `pdks explain` to review active disciplines and set
  `locked: true` on safety-critical disciplines and policy blocks.
- **Implicit `witness` trust-root protection.** Once at least one discipline or policy block sets
  `locked: true`, modifying, deleting, or adding the `witness` block breaks `policy-lock` under the
  same session and `--diff` enforcement behavior.
- **`delegation` removed.** The `delegation` top-level key and the `delegation-review` reserved ID
  are removed in v0.30.0, and a configuration that still carries `delegation` fails to load. Move
  delegated disciplines directly into the root `disciplines` list, remove the `delegation` key, and
  mark safety-critical entries with `locked: true`.

See [configuration](./configuration/index.md),
[declaration language](./declaration-language/index.md), [CLI](./cli/covenant-check.md), and
[SDK references](./packages/core.md#consumer-contract).
