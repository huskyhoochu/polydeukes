# How project memory works

**English** · [한국어](./memory.ko.md)

[Install Memory](../how-to/use-memory.md) to review decisions alongside code and retrieve their
reasoning later. `pdks-memory` is a Rust executable that reads Markdown directly. It works offline
without a search server or embedding API.

<a id="architecture"></a>
## From a query to a source

1. **Select documents.** Each invocation reads the selected files and builds an in-memory collection
   of titles, H2 sections, links and metadata.
2. **Rank sections.** A built-in analyzer normalizes Korean words. An English–Korean dictionary can
   expand English queries. Memory splits long sections into passages and scores them with BM25.
   Ranking uses each section’s best passage and document type weights, placing deprecated and
   superseded documents later.
3. **Read the source.** Pass a section ID from `search` to `show` to read the original wording.
   Check sources and verification metadata before relying on a highly ranked decision.

<a id="limits"></a>
## When does it fit?

Memory works well for versioned decisions, incident reports and work logs when you know the team’s
vocabulary. There is no persistent index to refresh. Even `show` with a known ID rereads the
collection. For larger projects, narrow `memory.include` and
[measure search time and quality](./memory-benchmarks.md) with typical queries. Different wording or
a change of language can hide relevant results.

<a id="source"></a>
## What a query reads

Each query reads the Markdown selected by `memory.include` and `memory.exclude` in the current
working directory. Save an edit and the next query sees it, even before you commit. A teammate on
another branch may therefore see different text for the same ID.

In the [storage example](../how-to/use-memory.md#configure), `notes/storage` identifies the file and
`#local-files` identifies a heading with an explicit anchor. Keep that anchor when renaming the
heading. Moving the file changes the document ID.

<a id="share"></a>
## What travels with Git

After [writing the decision](../how-to/use-memory.md#write), run these commands in the example
directory. Then add the word `offline` to the paragraph under **Local files** and run the last
command again.

```sh
pdks-memory search Markdown
pdks-memory show notes/storage#local-files
```

The second read shows your edit. To share it, commit the notes and the configuration that selects
them from your terminal. Once a teammate pulls that commit, they can run the same commands at the
project root with the memory extension installed. There is no search index to copy.

The questions you asked stay local. Search and show append to `.polydeukes/memory-log.jsonl`.
[Usage](../reference/cli/memory.md#usage) reads that history, so two checkouts with identical notes
can report different searches.
