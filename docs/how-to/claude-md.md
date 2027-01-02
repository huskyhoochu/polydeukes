# Why does Claude Code ignore CLAUDE.md?

**English** · [한국어](./claude-md.ko.md)

Claude Code can read “always run commit hooks” in `CLAUDE.md` and still try
`git commit --no-verify`. The file gives Claude context. It does not inspect the command before Git
runs it.

<a id="check-instruction"></a>
## Did Claude load the instruction?

Run `/memory` in the session. Check which files loaded, whether the instruction applies to the
directory you are editing, and whether another file contradicts it. A nested `CLAUDE.md` can load
when Claude reads files in that directory. See
[Claude Code memory](https://code.claude.com/docs/en/memory).

<a id="stop-command"></a>
## What should stop the command?

Use Claude Code permissions for a fixed restriction on a tool. For a check that needs the command
text, a [PreToolUse hook](https://code.claude.com/docs/en/hooks#pretooluse) can inspect the proposed
call and refuse it. A Git pre-commit hook cannot inspect a commit that skips it.

1. [Install the judge and Claude Code adapter](./install.md). Run `pdks-claude-code init` from the
   project root to [connect the hook](./connect-surfaces.md#claude-code).
2. Add the [commit hook discipline](../recipes/hooks-stay-armed.md) to `polydeukes.config.yaml`.
   Keep `enforce: block` to refuse a match. Advice lets the call proceed.
3. Use the recipe’s examples to compare a normal commit with a request to skip verification. Only
   the latter should match this discipline.

This checks calls the adapter receives. It does not cover a separate terminal. Run required checks
in CI as well if they must apply to every change.
