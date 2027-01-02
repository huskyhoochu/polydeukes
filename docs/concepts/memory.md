# How Memory retrieves and ranks sections

**English** · [한국어](./memory.ko.md)

[Install Memory](../how-to/use-memory.md) to review decisions alongside code and retrieve their
reasoning later. `pdks-memory` is a Rust executable that reads Markdown directly. It works offline
without a search server or embedding API.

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
`memory.exclude`. It reads titles, links and metadata into memory and splits Markdown at level-two
headings (H2). Save an edit and the next command sees it, even before you commit.

In `notes/storage#local-files`, the file path without its extension identifies the document and the
anchor identifies the section. Moving the file changes its ID. Keep the explicit anchor when
renaming a heading to preserve links.

<a id="query"></a>
## How Memory processes a query

- **Korean** queries use a built-in morphological analyzer to separate particles and endings. A
  search for `결정을` can find `결정은` through their common noun `결정` (decision).
- **Queries without Hangul** can add up to three Korean equivalents per English word. Memory checks
  glosses such as `약속(covenant)` in your notes before consulting the built-in dictionary. Only the
  strongest match in each group of alternatives contributes to the passage score.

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

The questions you asked stay local. Search and show append to `.polydeukes/memory-log.jsonl`.
[Usage](../reference/cli/memory.md#usage) reads that history, so two checkouts with identical notes
can report different searches.
