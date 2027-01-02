# Polydeukes documentation

**English** · [한국어](./README.ko.md)

Polydeukes is an open-source tool that checks file edits and shell commands before AI agents run
them in Claude Code, Codex CLI and Antigravity.

- **New here?** [Install Polydeukes](./how-to/install.md) or
  [try two safe writes](./tutorials/first-judgment.md) in a sample project.
- **Something stopped working?** [Find your symptom](#help) or
  [read a verdict](./troubleshooting.md#reading-verdict).
- **Looking up a value?** Check [configuration keys](#reference-configuration),
  [exit codes](./reference/cli/covenant-check.md#covenant-check-results) or
  [host support](./reference/host-support.md).

<a id="choose-a-tool"></a>

<a id="start-here"></a>
## Get started

1. [Install the judge](./how-to/install.md). Run `pdks --version` to confirm your shell can find it.
2. Connect [Claude Code](./how-to/connect-surfaces.md#claude-code),
   [Codex CLI](./how-to/connect-surfaces.md#codex) or
   [Antigravity](./how-to/connect-surfaces.md#antigravity). For [Git or CI](./how-to/git-hooks.md),
   the judge alone is enough.
3. [Check a real call](./how-to/connect-surfaces.md#what-to-check). Look for a new entry for that
   call in `.polydeukes/roi.log` with the default settings.
4. [Configure the project](./how-to/configure-project.md) and
   [test one discipline](./how-to/write-disciplines.md#authoring) with an allowed and a violating
   example.

Still deciding?
[Compare Polydeukes with instructions, hooks and linters](./when-to-use-polydeukes.md).

<a id="guides"></a>
## Guides

- [Choose between advice and blocking](./how-to/configure-project.md#choose-advise-or-block).
- [Check staged changes or a pull request](./how-to/git-hooks.md).
- [Find a previous decision in project memory](./how-to/use-memory.md).

<a id="help"></a>
### Find the cause of a problem

- [Claude Code ignores CLAUDE.md](./how-to/claude-md.md).
- [A tool call was blocked](./troubleshooting.md#opening-a-blocked-call) or
  [a commit failed](./troubleshooting.md#blocked-commit).
- [A check was skipped](./troubleshooting.md#reading-verdict) or
  [a configuration change broke the hook](./troubleshooting.md#invalid-config).
- [See all troubleshooting steps](./troubleshooting.md).

<a id="recipes"></a>
## Recipes

[Protect generated SQL](./recipes/migrations-are-generated.md) or
[browse all recipes](./recipes/index.md). Check the required host evidence before you copy a
discipline.

<a id="further-reading"></a>

<a id="concepts"></a>
## Concepts

Read [the judgment model and observation limits](./concepts/judgment.md) to understand what your
disciplines can establish, and the [design explanation](./why-polydeukes.md) for the project's
design rationale. [The story of Polydeukes](./story.md) explains how the twins gave the project its
name.

[Project memory](./concepts/memory.md) explains which changes your teammates can see.

<a id="the-shape-of-the-thing-in-one-page"></a>

<a id="shape-of-the-thing"></a>
### How it works

**One judge checks both agent calls and Git diffs.** The Claude Code, Codex CLI and Antigravity
adapters translate tool calls into observations for the Rust executable `pdks`. Git diffs go
directly to `pdks`. The TypeScript, Rust and Python SDKs invoke that executable. The optional
`pdks-memory` extension searches project documents.

**Covenants carry your development practices into agent sessions.** For example, a discipline can
block direct edits to generated migrations while letting the agent edit the source schema.

**Judging and stopping are separate decisions.** Every declared discipline is judged on matching
calls. By default, a violation is recorded with its reason and the call continues. Set
`enforce: block` on an entry to stop violations. The framework's own protections block session calls
by default.

**Judgments are recorded.** `.polydeukes/roi.log` stores verdicts and their context. Use the log to
investigate violations, skipped checks, and unexpected results. The
[design
explanation](./why-polydeukes.md)
describes how these records informed the project.
[When Polydeukes fits and when another tool does](./when-to-use-polydeukes.md) helps you choose a
tool for your check.

<a id="two-surfaces"></a>
### When does a check run?

- **Session:** an adapter sends a tool call to the judge before execution.
  [Connect an agent](./how-to/connect-surfaces.md).
- **Change set:** the judge reads a Git diff.
  [Run the check locally or in CI](./how-to/git-hooks.md) and use the exit code to decide whether to
  continue.

<a id="reference"></a>
## Reference

Use the reference pages when you need exact keys and exit codes.

<a id="reference-configuration"></a>
### Configuration

[Configuration reference](./reference/configuration/index.md) covers `polydeukes.config.yaml` keys,
enforcement levels, discipline lists, and witness settings.

<a id="reference-cli"></a>
### CLI commands

| Command                                                    | Purpose                                                              |
| ---------------------------------------------------------- | -------------------------------------------------------------------- |
| [`pdks covenant check`](./reference/cli/covenant-check.md) | Judge an input IR or unified diff; read verdicts and exit codes      |
| [`pdks init`](./reference/cli/init.md)                     | Create project configuration                                         |
| [`pdks explain`](./reference/cli/explain.md)               | Inspect registered disciplines and enforcement                       |
| [`pdks gain`](./reference/cli/gain.md)                     | Summarize telemetry verdicts, advisory consumption, dead disciplines |
| [`pdks docs`](./reference/cli/docs.md)                     | Search and retrieve installed documentation                          |
| [`pdks memory`](./reference/cli/memory.md)                 | Search current Markdown documents and open their sections            |

<a id="reference-hosts"></a>
### Hosts & adapters

[Host support](./reference/host-support.md)

| Package                                                           | Responsibility                                                                                    |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| [`pdks-claude-code`](./reference/packages/adapter-claude-code.md) | Claude Code session surface — hook payloads become the input IR                                   |
| [`pdks-codex`](./reference/packages/adapter-codex.md)             | Codex session surface — hook payloads become the input IR, one element per file the patch touches |
| [`pdks-antigravity`](./reference/host-support.md#capabilities)    | Antigravity session hooks translate tool calls into judge input                                   |

<a id="reference-packages"></a>
### SDKs & binaries

| Package                                                             | Responsibility                                                                                                                     |
| ------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| [`polydeukes` (the `pdks` CLI)](./reference/packages/polydeukes.md) | Package contract, and the judge that lives inside it; subcommands live under [`reference/cli/`](./reference/cli/covenant-check.md) |
| [`pdks-memory`](./reference/packages/memory.md)                     | Optional Markdown queries over current files                                                                                       |
| [`@polydeukes/sdk-ts`](./reference/packages/sdk-ts.md)              | Call the judge from TypeScript and handle its result                                                                               |

[Rust SDK](./reference/packages/sdk-rust.md) · [Python SDK](./reference/packages/sdk-python.md)

<a id="reference-declaration-language"></a>
### Advanced

[Declaration language reference](./reference/declaration-language/index.md) lists every source,
extraction step, combinator, relation, and mechanism with its syntax and constraints.

| Package                                            | Responsibility                                           |
| -------------------------------------------------- | -------------------------------------------------------- |
| [Input IR / schemas](./reference/packages/core.md) | The protocol, the input IR, the config schema, telemetry |

<a id="reference-maintenance"></a>
### Policy & maintenance

[Compatibility policy](./reference/compatibility.md)

| Your task                                                        | Guide                                          |
| ---------------------------------------------------------------- | ---------------------------------------------- |
| Upgrade note for the Node judge or earlier all-in-one executable | [Migrate to Rust](./how-to/migrate-to-rust.md) |
| Write and maintain documentation                                 | [Contributing](./contributing.md)              |
