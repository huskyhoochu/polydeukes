# Copy a discipline for the task you are doing

**English** · [한국어](./index.ko.md)

Choose a recipe, check what it needs, and copy the configuration under `disciplines:`. Each recipe
has a small passing and breaking example to run.

Twenty recipes use authoring keywords (`forbid.command`, `forbid.added`, `forbid.path`,
`forbid.actor`, `forbid.edit`, `requireBefore`, `keepLines`, `requireCompanion`, `matchJson`). Two
recipes that need sliding-window history or dynamic set joins (`few-test-runs-per-edit` and
`new-imports-follow-a-docs-lookup`) use a direct `declare` block.

Which host supplies the evidence a recipe reads is on the
[Host support](../reference/host-support.md) page.

<a id="keep-work-recoverable"></a>
## Keep work recoverable

| Recipe                                                                                  | Keyword          | Needs               | Surface                | Default | Values to change |
| --------------------------------------------------------------------------------------- | ---------------- | ------------------- | ---------------------- | ------- | ---------------- |
| [Stop an agent from destroying work you cannot recover](./work-stays-recoverable.md)    | `forbid.command` | a connected session | Session (command text) | blocks  | none             |
| [Stop an agent from deleting a whole directory with rm](./deletes-name-their-target.md) | `forbid.command` | a connected session | Session (command text) | blocks  | none             |

<a id="run-checks-and-read-output"></a>
## Run checks and read their output

| Recipe                                                                                  | Keyword          | Needs                                                       | Surface                | Default | Values to change                             |
| --------------------------------------------------------------------------------------- | ---------------- | ----------------------------------------------------------- | ---------------------- | ------- | -------------------------------------------- |
| [Stop an agent from skipping your Git commit hook](./hooks-stay-armed.md)               | `forbid.command` | a commit hook in the repository                             | Session (command text) | blocks  | none                                         |
| [Detect test and search output cut off by head or tail](./output-is-read-whole.md)      | `forbid.command` | a connected session                                         | Session (command text) | advises | check and search command list for your tools |
| [Detect added test skips, snapshots, and timeout settings](./tests-are-not-weakened.md) | `forbid.added`   | JavaScript or TypeScript test files                         | Session and change-set | advises | test paths and spelling pattern              |
| [Detect repeated test runs without an edit between them](./few-test-runs-per-edit.md)   | `declare`        | session history including the current call and edit success | Session (history)      | advises | both command patterns and the count          |

<a id="change-dependencies"></a>
## Change dependencies

| Recipe                                                                                                           | Keyword          | Needs                                                                                               | Surface                           | Default | Values to change                              |
| ---------------------------------------------------------------------------------------------------------------- | ---------------- | --------------------------------------------------------------------------------------------------- | --------------------------------- | ------- | --------------------------------------------- |
| [Detect dependency changes made outside pnpm](./pnpm-only.md)                                                    | `forbid.command` | a project that uses pnpm                                                                            | Session (command text)            | advises | none                                          |
| [Check for a registry lookup before package.json is edited](./manifest-needs-evidence.md)                        | `requireBefore`  | dependencies from the npm registry and a root `package.json`                                        | Session (earlier tool calls)      | advises | manifest path if it is not at the root        |
| [Check for registry and documentation lookups before editing dependencies](./dependency-edits-follow-lookups.md) | `requireBefore`  | npm dependencies and earlier calls with success status                                              | Session (earlier calls)           | advises | manifest paths and documentation-tool pattern |
| [Look up GSAP before editing the parallax file](./gsap-docs-before-parallax.md)                                  | `requireBefore`  | commands and success status                                                                         | Session                           | blocks  | file path and query command                   |
| [Check for a documentation lookup before adding a new package import](./new-imports-follow-a-docs-lookup.md)     | `declare`        | JavaScript or TypeScript files, before/after content and earlier context7 calls with success status | Session (edits and earlier calls) | advises | source paths and lookup patterns              |

<a id="keep-files-consistent"></a>
## Keep files consistent

| Recipe                                                                                   | Keyword            | Needs                                                                            | Surface                | Default | Values to change                                          |
| ---------------------------------------------------------------------------------------- | ------------------ | -------------------------------------------------------------------------------- | ---------------------- | ------- | --------------------------------------------------------- |
| [Detect new uses of banned words without fixing every old one](./no-new-banned-words.md) | `forbid.added`     | selected words to avoid in source and tests                                      | Session and change-set | advises | source paths and word list                                |
| [Keep every release heading in your changelog](./changelog-keeps-every-release.md)       | `keepLines`        | CHANGELOG.md with `## 1.2.3` or `## [1.2.3]` release headings                    | Session and change-set | advises | changelog path and heading pattern if your layout differs |
| [Keep the same enum values in two JSON schemas](./schema-enums-agree.md)                 | `matchJson`        | two valid JSON schemas whose selected enum arrays should contain the same values | Session and change-set | advises | both file paths and both selectors                        |
| [Check that English and Korean documents change together](./docs-stay-bilingual.md)      | `requireCompanion` | paired English and Korean Markdown documents                                     | Change-set only        | advises | folder and language suffix                                |

<a id="keep-code-structure-and-names"></a>
## Keep code structure and names

| Recipe                                                                                                  | Keyword        | Needs                                                 | Surface                | Default | Values to change                    |
| ------------------------------------------------------------------------------------------------------- | -------------- | ----------------------------------------------------- | ---------------------- | ------- | ----------------------------------- |
| [Detect added references to a module's internal paths](./internal-modules-stay-internal.md)             | `forbid.added` | a module with a public entry point and internal paths | Session and change-set | advises | module paths and import pattern     |
| [Detect source file names with uppercase letters or underscores](./file-names-follow-the-convention.md) | `forbid.path`  | a file-name convention under your source folders      | Session and change-set | advises | paths and the file-name pattern     |
| [Detect added runs of four or more comment lines](./comments-stay-short.md)                             | `forbid.added` | source files under src/                               | Session and change-set | advises | source paths and run-length pattern |
| [Stop direct edits to generated migrations](./migrations-are-generated.md)                              | `forbid.edit`  | generated migration files                             | Session (edited path)  | blocks  | three output path patterns          |
| [Stop imports that go past a package entry point](./packages-meet-at-the-entry-point.md)                | `forbid.added` | packages with public entry points                     | Session and change-set | blocks  | source scope and import pattern     |

<a id="prepare-and-assign-edits"></a>
## Prepare and assign edits

| Recipe                                                                                                   | Keyword         | Needs                                                                                                    | Surface                      | Default | Values to change                    |
| -------------------------------------------------------------------------------------------------------- | --------------- | -------------------------------------------------------------------------------------------------------- | ---------------------------- | ------- | ----------------------------------- |
| [Check that the design document was read before source files are edited](./document-read-before-edit.md) | `requireBefore` | a design document for the selected source paths and a host that supplies earlier tool calls              | Session (earlier tool calls) | advises | edited paths and document path      |
| [Detect when an implementer subagent edits tests](./tests-are-the-writers.md)                            | `forbid.actor`  | separate subagents for test writing and implementation, with a fixed agent type name for the implementer | Session (actor)              | advises | test path pattern and subagent name |
