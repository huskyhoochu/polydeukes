# Why does my AI agent ignore AGENTS.md?

**English** · [한국어](./claude-md.ko.md)

Even with “Never skip commit checks” in `AGENTS.md`, an agent may try `git commit --no-verify`.
Check whether the agent received the instruction and whether anything enforces it before execution.

<a id="check-instruction"></a>
## Did the instruction reach the agent?

1. Check which project instructions your host reads. Look for [AGENTS.md](https://agents.md/)
   support. For Claude Code, check [CLAUDE.md](https://code.claude.com/docs/en/memory) too.
2. Check the working directory, more specific instructions in subdirectories and conflicting
   requests.
3. Describe the expected behavior and exceptions. For subjective preferences like “keep the code
   clean,” include an example and explain why.

<a id="stop-command"></a>
## What if the mistake keeps happening?

Repeating “never” cannot install a check before execution. Try host permissions for a tool-wide
restriction or [linters and tests](../when-to-use-polydeukes.md) for problems visible in code.

To stop specific commit commands before execution, [connect an adapter](./connect-surfaces.md) and
apply the [commit hook discipline](../recipes/hooks-stay-armed.md). Use the recipe to confirm that
an ordinary commit proceeds and a request to skip checks is blocked. Commands in an unconnected
terminal are outside its scope.

Already connected but missing judgments?
[Troubleshoot the installation](../troubleshooting.md#diagnose-setup).
