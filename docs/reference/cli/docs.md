# `pdks docs`

**English** · [한국어](./docs.ko.md)

Read the documentation bundled with the installed package. The Markdown is embedded in the
executable at build time. It does not load the project's configuration, invoke the judge, or query a
network service.

<a id="syntax"></a>
## Syntax

```sh
pdks docs
pdks docs <topic> [--lang en|ko]
pdks docs search <query> [--lang en|ko] [--limit N] [--json]
pdks docs show <document-id> [--lang en|ko] [--section <section-id>] [--json]
```

Use `pdks docs --help`, `pdks docs search --help`, or `pdks docs show --help` for syntax. The
default language is English. The six topics are `install`, `recipes`, `config`, `discipline`,
`witness`, and `covenant`, in documentation category order. `recipes` prints the recipe list. Each
topic is mapped by the same catalog that drives search and retrieval.

<a id="search"></a>
## Search

```sh
pdks docs search 'request wrapper'
pdks docs search '번역 키 짝 맞춤' --lang ko --limit 3
pdks docs search --diff --json
```

The query is one argument. Quote multiword queries. A literal identifier such as `--diff` is
accepted as the first search argument; subsequent unknown flags are errors. Limits are integers from
1 to 50, defaulting to 5. Search selects sections in the requested language and uses their titles,
document metadata, and Markdown text. Every whitespace-separated query term must match; this is a
deterministic text search, not semantic interpretation or translation.

Each result includes the document and section IDs, a title, a raw-text excerpt, its relative source
path, a score, and a complete `pdks docs show` command. Higher scores come first; ties use ASCII
document ID and section ID order. Scores are ranking values, not confidence measures.

`pdks docs search` matches literal substrings without stripping Korean particles. A query such as
`증인을` matches sections containing that form, but not sections containing only `증인`. If results
are sparse, remove the particle and search for `증인`.

<a id="show"></a>
## Show a document or section

```sh
pdks docs show first-judgment
pdks docs show write-disciplines --lang ko --section added-line-check
```

`show` returns the original Markdown, not a generated answer. A section starts at its explicit
anchor and ends before the next same-level or higher-level heading and its anchor. Child sections
are included. Headings inside fenced code are content, not boundaries. IDs are stable across English
and Korean even when their titles differ.

To turn a source path into a document ID, start with its path relative to `docs/` and remove `.md`
or `.ko.md`. For `tutorials/` and `how-to/`, use the filename alone. For `reference/cli/`, prefix
the filename with `cli-`; for recipe files under `recipes/`, use `recipe-`; for
`reference/packages/`, use `package-`. Other paths, including index pages, have explicit catalog
IDs: `reference/configuration/index.md`, for example, is `configuration`.

Examples:

| Source path                             | Command                            |
| --------------------------------------- | ---------------------------------- |
| `docs/tutorials/first-judgment.md`      | `pdks docs show first-judgment`    |
| `docs/how-to/write-disciplines.md`      | `pdks docs show write-disciplines` |
| `docs/reference/cli/docs.md`            | `pdks docs show cli-docs`          |
| `docs/recipes/pnpm-only.md`             | `pdks docs show recipe-pnpm-only`  |
| `docs/reference/packages/core.md`       | `pdks docs show package-core`      |
| `docs/reference/configuration/index.md` | `pdks docs show configuration`     |

To find IDs available in your installation, run `pdks docs search <query>`: each result shows
`document-id#section-id` and a ready-to-run `pdks docs show` command; JSON output uses `documentId`.
`pdks docs show` accepts only IDs registered in [the catalog](../../catalog.json) for documents
bundled in the installed executable. For the Korean mirror, keep the same ID and add `--lang ko`.

<a id="json"></a>
## JSON output

Search returns this object shape:

```text
{ schemaVersion, packageVersion, language, query, count, results }
```

`schemaVersion` is `1`; `packageVersion` is the installed package's version. `count` is the number
of returned results after applying the limit. Each result has `documentId`, `sectionId`, `title`,
`excerpt`, `source`, `command`, and numeric `score`. `source` is relative to the docs directory and
includes the section anchor; it is not an absolute path on the build machine.

Show returns:

```text
{ schemaVersion, packageVersion, language, documentId, sectionId, source, markdown }
```

`sectionId` is `null` for a full document. `markdown` contains its unchanged body. JSON output is
one complete object followed by a newline; errors never produce a partial JSON answer.

<a id="failures"></a>
## Exit codes and bundle boundaries

| Condition                          | Exit | Output                                                  |
| ---------------------------------- | ---- | ------------------------------------------------------- |
| A successful query                 | `0`  | Answer on stdout                                        |
| No search match                    | `0`  | Explicit empty list; JSON has `count: 0`, `results: []` |
| Invalid arguments or an unknown ID | `2`  | Diagnostic on stderr, empty stdout                      |


Duplicate flags, missing values, positional extras, unsupported languages, empty queries, and
path-shaped IDs are errors. `show` reads registered IDs, not arbitrary filesystem paths. The catalog
and Markdown are embedded together when the executable is built. Reinstall the executable if its
installed documentation is damaged; contributors rebuild from the complete checkout.

Historical posts, the whitepaper, contribution instructions, and compatibility notices are not
bundled or searched. The installed docs describe that package version, not an online latest version.
See [the documentation home](../../README.md) for the full source collection.
