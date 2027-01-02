# How Memory retrieves and ranks sections

**English** · [한국어](./memory.ko.md)

`pdks-memory` is a local-first project memory and Architecture Decision Record (ADR) search tool
built as a standalone Rust executable. It reads local Markdown and OKF documents directly—offline,
without a search server, cloud service, or embedding API—so developers and agents in Claude Code,
Codex CLI, and Antigravity can retrieve past design decisions and agreements with exact section
citations. [Install Memory](../how-to/use-memory.md) to review decisions alongside code.

<a id="architecture"></a>
## From file to search result

Run these commands with the [first search example](../how-to/use-memory.md#write).

```sh
pdks-memory search "project decisions" --json --limit 5
pdks-memory show notes/storage#local-files
```

`search` returns section IDs and how each section matched. The **Local files** section contains both
words, so its `matchPath` is `and`. Pass the ID to `show` to read the original decision.

<a id="source"></a>
## How Memory builds the collection

Each command selects files in the working directory using `memory.include` and removes matches for
`memory.exclude`. It reads titles and metadata into memory and splits Markdown at level-two headings
(H2). Every command except `search` also reads links. Save an edit and the next command sees it,
even before you commit.

In `notes/storage#local-files`, the file path without its extension identifies the document and the
anchor identifies the section. Moving the file changes its ID. Keep the explicit anchor when
renaming a heading to preserve links.

<a id="query"></a>
## How Memory processes a query

- **Queries with Hangul** use a built-in morphological analyzer to separate particles and endings.
  Searching for `결정을` finds `결정은` through their common noun `결정` (decision).
- **Queries without Hangul** also match plain English words by stem, so `policies` finds `policy`.
  Paths and identifiers such as `parse_entries` and `camelCase` keep their spelling. Memory adds up
  to three Korean equivalents per English word, checking glosses such as `약속(covenant)` in your
  notes before the built-in dictionary. Only the best match per group contributes to each passage.

<a id="ranking"></a>
## How Memory ranks sections

1. **Split long sections.** Memory packs text into passages of up to 2,000 characters. It tries
   blank lines, line breaks and then whitespace. An unbroken string stays intact. Each result still
   identifies the original section.
2. **Score passages with BM25.** Repeated occurrences have diminishing returns. Words that occur in
   many passages carry less weight. A match in the document or section title counts twice. Different
   query terms close together earn a proximity bonus.
3. **Order sections.** Memory uses the best passage in each section and applies the document type
   weight. If normalization leaves the words unchanged or removes every word, the number of matching
   terms takes priority over the score. Deprecated and superseded records always come last.

**Only queries without Hangul** use these additional calculations.

- For each plain English word, Memory takes the better BM25 score for its spelling or its stem. File
  name words count once for stem matches only. A term found only inside longer words, such as `cat`
  in `category`, does not count toward the number of matched words. The exception is a word spelled
  like the whole query joined in order: `car pet` matches `carpet` on both terms.
- When two consecutive query stems appear in the same order in adjacent words in the passage body or
  file name, the passage's word score rises by 10%. Each section also gets 20% of the whole
  document's BM25 score so other sections in the document contribute to its ranking.

BM25 uses `k1 = 1.2` for term frequency saturation and `b = 0.75` for length normalization. Passage
length sums the counts of overlapping three-character sequences in the document title, section
heading and passage body. Changing the collection can change the ranking of an unchanged section
because both average length and the share of passages containing a term can change.

<a id="limits"></a>
## Search scope and cost

Even `show` reads the collection again. For larger projects, narrow
[`memory.include`](../reference/configuration/index.md#memory) and check
[search time and quality](./memory-benchmarks.md). Different wording can hide a relevant decision.
Record team terms and their abbreviations together when you introduce them.

<a id="share"></a>
## What travels with Git

Add `offline` to the **Local files** section and repeat the `show` command above to see the edit.
Commit the notes and the configuration that selects them together. Teammates with Memory installed
can pull the commit and run the same commands at the project root. There is no index to copy.

Query history stays local. When `search`, `show`, or `obligations` returns an answer, Memory appends
a record to `.polydeukes/memory-log.jsonl`. [Usage](../reference/cli/memory.md#usage) reads that
history, so two checkouts with identical notes can report different searches.
