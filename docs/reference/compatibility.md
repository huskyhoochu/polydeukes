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

<a id="guaranteed"></a>
## Guaranteed surfaces

<a id="guaranteed-configuration"></a>
### Configuration

The configuration file follows `schema/polydeukes.schema.json`. Its name can be
`polydeukes.config.yaml`, `polydeukes.config.yml`, or `polydeukes.config.json`.

| Item                             | Guaranteed names                                                                                                             |
| -------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| 9 top-level keys                 | `$schema`, `delegation`, `protectedPaths`, `adapters`, `memory`, `telemetry`, `disciplines`, `sessionDisciplines`, `witness` |
| 6 always-reserved discipline IDs | `self-mod`, `shell-mod`, `transcript-mod`, `covenant-check`, `shell-unjudgeable`, `baseline`                                 |

See the [configuration reference](./configuration/index.md).

When `delegation.mode: review` is active, `delegation-review` is also reserved.

<a id="guaranteed-declarations"></a>
### Declaration language

The declaration contract is defined by `schema/algebra-declaration.schema.json`.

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
- Internal runtime files: `.polydeukes/*-sessions/` and `.polydeukes/memory-log.jsonl`.
- Optional work planned after 1.0: ledger, verify, and definition-time evaluation. These are not
  part of the v1.0 contract. They are planned as backward-compatible v1.x additions.

See [configuration](./configuration/index.md),
[declaration language](./declaration-language/index.md), [CLI](./cli/covenant-check.md), and
[SDK references](./packages/core.md#consumer-contract).
