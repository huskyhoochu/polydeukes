# Polydeukes documentation

**English** · [한국어](./README.ko.md)

[Install](./how-to/install.md) · [Troubleshoot a failure](#help) ·
[Look up a command](#reference-cli)

<a id="choose-a-tool"></a>

<a id="start-here"></a>
## Get started

1. [Install Polydeukes](./how-to/install.md) and check `pdks --version`.
2. Connect [Claude Code](./how-to/connect-surfaces.md#claude-code),
   [Codex CLI](./how-to/connect-surfaces.md#codex),
   [Antigravity](./how-to/connect-surfaces.md#antigravity) or [Git](./how-to/git-hooks.md).
3. [Verify a real call](./how-to/connect-surfaces.md#what-to-check), then
   [configure the project](./how-to/configure-project.md).

To try it outside your project, [compare two simulated writes](./tutorials/first-judgment.md).

<a id="guides"></a>
## Guides

- [When AI ignores AGENTS.md](./how-to/claude-md.md)
- [Write a discipline with the skill or by hand](./how-to/write-disciplines.md#discipline-draft)
- [Choose advice or blocking](./how-to/configure-project.md#choose-advise-or-block)

<a id="help"></a>
### Troubleshooting

[Blocked calls](./troubleshooting.md#opening-a-blocked-call) ·
[Skipped checks](./troubleshooting.md#reading-verdict) · [All symptoms](./troubleshooting.md)

<a id="recipes"></a>
## Recipes

[Protect generated SQL](./recipes/migrations-are-generated.md) or
[browse all recipes](./recipes/index.md). Check the required host evidence before you copy a
discipline.

<a id="memory"></a>
## Polydeukes Memory

Record decisions in Markdown and search them locally. You can install Memory independently.

[Install and search](./how-to/use-memory.md) · [Architecture and trade-offs](./concepts/memory.md) ·
[Search benchmarks](./concepts/memory-benchmarks.md)

<a id="further-reading"></a>

<a id="concepts"></a>
## Concepts

Start with [disciplines and covenants](./concepts/judgment.md#terms). A discipline describes a
practice. A covenant states what the judge can check.

[When to use Polydeukes](./when-to-use-polydeukes.md) · [Design decisions](./why-polydeukes.md) ·
[The story](./story.md)

<a id="the-shape-of-the-thing-in-one-page"></a>

<a id="shape-of-the-thing"></a>
### One judge, several clients

Host adapters translate tool calls for the Rust judge `pdks`. The SDKs invoke the same executable.

<a id="two-surfaces"></a>
### When checks run

A session checks a tool call before it runs. Git checks a diff after edits. The
[judgment model](./concepts/judgment.md) explains what each can observe.

<a id="reference"></a>
## Reference

<a id="reference-configuration"></a>
### Configuration and schemas

[Keys, enforcement and witness settings](./reference/configuration/index.md)

<a id="reference-declaration-language"></a>
#### Declarations and inputs

[Declaration language](./reference/declaration-language/index.md) ·
[Input and schemas](./reference/packages/core.md)

<a id="reference-cli"></a>
### CLI commands

- Setup · [`pdks init`](./reference/cli/init.md) · [`pdks explain`](./reference/cli/explain.md)
- Judgment · [`pdks covenant check`](./reference/cli/covenant-check.md) ·
  [Exit codes](./reference/cli/covenant-check.md#covenant-check-results) ·
  [`pdks gain`](./reference/cli/gain.md)
- Search · [`pdks docs`](./reference/cli/docs.md) · [`pdks memory`](./reference/cli/memory.md)

<a id="reference-hosts"></a>
### Hosts and adapters

[Compare evidence](./reference/host-support.md) ·
[Claude Code](./reference/packages/adapter-claude-code.md) ·
[Codex](./reference/packages/adapter-codex.md) ·
[Antigravity](./reference/cli/init.md#init-antigravity)

<a id="reference-packages"></a>
### Executables and SDKs

[pdks](./reference/packages/polydeukes.md) · [pdks-memory](./reference/packages/memory.md) ·
[TypeScript](./reference/packages/sdk-ts.md) · [Rust](./reference/packages/sdk-rust.md) ·
[Python](./reference/packages/sdk-python.md)

<a id="reference-maintenance"></a>
### Maintenance

[Compatibility](./reference/compatibility.md) · [Migration](./how-to/migrate-to-rust.md) ·
[Contributing](./contributing.md)
