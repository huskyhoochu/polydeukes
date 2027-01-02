# Install and get your first judgment

**English** · [한국어](./first-judgment.ko.md)

Use a scratch Git project and a POSIX shell. You can run both probes without opening Claude Code.

<a id="claude-code"></a>
## Prepare a sample project

Install `pdks` and `pdks-claude-code` using the [installation guide](../how-to/install.md). In a
terminal outside any protected project, run:

```sh
mkdir pdks-example
cd pdks-example
git init
pdks-claude-code init
```

[Registration](../reference/cli/init.md#init-claude-code) creates the starter configuration and adds
hooks to `.claude/settings.json`.

<a id="compare-writes"></a>
## Compare two proposed writes

> Send these simulated `PreToolUse` events in the same terminal. Neither request writes a file.

**Protected settings**

```sh
printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Write","tool_input":{"file_path":".claude/settings.json","content":"{}"}}' \
  | pdks-claude-code hook --project-root "$PWD" --pdks "$(command -v pdks)"
printf 'exit=%s\n' "$?"
tail -n 5 .polydeukes/roi.log
```

Expect `exit=2`, a diagnostic naming the protected path and a `blocked` row.

**Ordinary file**

```sh
printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Write","tool_input":{"file_path":"example.txt","content":"hello"}}' \
  | pdks-claude-code hook --project-root "$PWD" --pdks "$(command -v pdks)"
printf 'exit=%s\n' "$?"
tail -n 5 .polydeukes/roi.log
```

Expect `exit=0` and a `passed` row. Always [read the verdict](../troubleshooting.md#reading-verdict)
because `advised` and `skipped` can also exit 0.

<a id="live-session"></a>
## Verify a live Claude Code session

The probes tested the adapter directly. To test hook registration, open Claude Code in
`pdks-example` and ask it to create `example.txt` with the Write tool.

Check for a **new** row for that file in `.polydeukes/roi.log`. If none appears,
[check registration](../how-to/connect-surfaces.md#claude-code) and the
[judge path](../troubleshooting.md#judge-cannot-be-loaded).

<a id="next-step"></a>
## Use your own project

[Connect your host or Git](../how-to/connect-surfaces.md),
[configure the project](../how-to/configure-project.md) and
[test one discipline](../how-to/write-disciplines.md#discipline-draft).

If a config edit is blocked, use your own terminal or follow the
[witness procedure](../troubleshooting.md#opening-a-blocked-call). Repair
[invalid configuration](../troubleshooting.md#invalid-config) before retrying.
