# Install Polydeukes Memory and find a decision

**English** · [한국어](./use-memory.ko.md)

Polydeukes Memory (`pdks-memory`) is a local-first project memory and Architecture Decision Record
(ADR) search tool. It searches local Markdown and OKF documents in your repository directly—with no
search server or cloud service—so teammates and AI agents in Claude Code, Codex CLI, and Antigravity
can retrieve past design decisions and agreed reasoning alongside code. You can use Memory without
configuring the judge or hooks.

<a id="install"></a>
## Install

`pdks-memory` is optional. Choose one installation method.

| Installer          | Command                                           |
| ------------------ | ------------------------------------------------- |
| Homebrew           | `brew install huskyhoochu/polydeukes/pdks-memory` |
| PyPI               | `uv tool install polydeukes-memory`               |
| Cargo              | `cargo install --locked pdks-memory`              |
| npm (project only) | `npm install --save-dev @polydeukes/memory`       |

Check with `pdks-memory --version`. Homebrew also installs `pdks`. With `pdks-memory` on PATH,
`pdks memory` delegates to it. For npm, run the examples in the installed project and replace
`pdks-memory` with `npx --no-install pdks-memory`. See
[supported systems and downloads](./install.md#platforms).

<a id="configure"></a>
## Configure a document collection

Run in a new example directory. In an existing project, skip the example directory and merge only
the `memory` key into your configuration. Run the shell example below in your own terminal. In a
session, `shell-mod` blocks shell commands that write to the config.


```sh
mkdir pdks-memory-example
cd pdks-memory-example
mkdir notes
cat > polydeukes.config.yaml <<'YAML'
memory:
  include: ["notes/**/*.md"]
YAML
```

<a id="write"></a>
## Write a decision

The title and H2 sections become searchable locations. A stable section ID lets you reopen the same
evidence later.

```sh
cat > notes/storage.md <<'MARKDOWN'
---
title: Storage decision
type: adr
---
# Storage decision

## Local files {#local-files}

We store project decisions in Markdown so they can be reviewed with code.
MARKDOWN
```

<a id="retrieve"></a>
## Find and read the source

Look for `notes/storage#local-files` in search results, then open it with show. Search retrieves
evidence; it does not generate an answer.

```sh
pdks-memory search Markdown
pdks-memory show notes/storage#local-files
pdks-memory stats
pdks-memory lint
```

<a id="maintain"></a>
## Use memory during development

Before a task, open search hits and check the assumptions behind earlier decisions. After the task,
write changed decisions and executed checks in Markdown, linking related documents with relative
links. If lint exits 1, repair the document IDs and links it reports. If search finds nothing, check
that memory.include matches the file and that your query words occur in the text.

Document type, status, sources, and verification metadata help interpret a result. `unverified`
means human verification metadata is absent, not that the content is false. Follow replaced
decisions with supersession and retrieve unfinished work with your project's obligations
configuration. Configure both in the
[configuration reference](../reference/configuration/index.md#memory).

Search, show, and obligations append to `.polydeukes/memory-log.jsonl`. Run `pdks-memory usage` to
inspect frequently returned documents and candidate search misses. Share documents through Git; the
local query history cannot be recovered from them, so preserve it separately when needed.

[Commands and exit codes](../reference/cli/memory.md) · [Search architecture](../concepts/memory.md)
· [Benchmarks](../concepts/memory-benchmarks.md)

<a id="claude-code-memory"></a>
## How this differs from Claude Code memory

Claude Code can save notes from conversations automatically. `pdks-memory` is a local-first ADR and
project memory CLI that reads only the Git-tracked Markdown and OKF files you select, so the same
documented decisions are searchable from Claude Code, Codex CLI, Antigravity, or your terminal. To
share a decision from a conversation, record the reasoning in Markdown and commit it to Git.
