# How project memory works

**English** · [한국어](./memory.ko.md)

When a teammate asks why you chose local files, share the section that records the decision. A
search finds that section by its words. Its ID lets your teammate open it even after the wording
changes.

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
pdks memory search Markdown
pdks memory show notes/storage#local-files
```

The second read shows your edit. To share it, commit the notes and the configuration that selects
them from your terminal. Once a teammate pulls that commit, they can run the same commands at the
project root with the memory extension installed. There is no search index to copy.

The questions you asked stay local. Search and show append to `.polydeukes/memory-log.jsonl`.
[Usage](../reference/cli/memory.md#usage) reads that history, so two checkouts with identical notes
can report different searches.
