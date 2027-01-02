# Why does my AI agent ignore AGENTS.md?

**English** · [한국어](./claude-md.ko.md)

Even with “Never skip commit checks” in `AGENTS.md` or `CLAUDE.md`, an AI coding agent may still try
`git commit --no-verify` or edit generated files directly. Prompt files guide the model, but they do
not check tool calls before execution. To enforce `AGENTS.md` and `CLAUDE.md` instructions
deterministically—and block AI coding agents before writing files or running commands—you need a
pre-execution check such as `PreToolUse` hooks for Claude Code, Codex CLI, or Antigravity.

<a id="check-instruction"></a>
## Did the instruction reach the agent?

1. Check which project instructions your host reads. Look for [AGENTS.md](https://agents.md/)
   support. For Claude Code, check [CLAUDE.md](https://code.claude.com/docs/en/memory) too.
2. Check the working directory, more specific instructions in subdirectories and conflicting
   requests.
3. Describe the expected behavior and exceptions. For subjective preferences like “keep the code
   clean,” include an example and explain why.

<a id="stop-command"></a>
## Enforce AGENTS.md and CLAUDE.md with PreToolUse hooks

Repeating “never” in `AGENTS.md` or `CLAUDE.md` cannot install a check before execution. Try host
permissions for a tool-wide restriction, or
[linters, tests, and Git hooks](../when-to-use-polydeukes.md) for problems visible after files are
written.

To block specific file edits or shell commands before execution, turn the instruction into a
Polydeukes **discipline** and **covenant** in `polydeukes.config.yaml`:

1. [Connect an adapter](./connect-surfaces.md) so `PreToolUse` hooks for Claude Code, Codex CLI, or
   Antigravity send each tool call to `pdks` before execution.
2. Apply a recipe such as the [commit hook discipline](../recipes/hooks-stay-armed.md) or the
   [generated migration discipline](../recipes/migrations-are-generated.md).
3. Verify that an ordinary action proceeds and a forbidden request is blocked. Commands in an
   unconnected terminal are outside its scope.

Polydeukes uses one declarative YAML file across host adapters. You can use a **witness** token to
approve an exception only in sessions where the host supplies evidence of human messages. By
default, `pdks` writes tab-separated judgment records to `.polydeukes/roi.log`. See
[how Polydeukes compares](../when-to-use-polydeukes.md#comparison-axes) for the full breakdown.

Already connected but missing judgments?
[Troubleshoot the installation](../troubleshooting.md#diagnose-setup).
