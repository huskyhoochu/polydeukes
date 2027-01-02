# Connect Claude Code hooks, Codex CLI, Antigravity and Git

**English** · [한국어](../how-to/connect-surfaces.ko.md)

[Install the judge and your adapter](./install.md), then run the command for your host in the
project root. Choose [Claude Code](#claude-code), [Codex CLI](#codex) or [Antigravity](#antigravity)
to check tool calls before execution. To check a diff, use [Git](#change-set-surface) with the judge
alone. After setup, [verify a real call](#what-to-check).

Claude Code and Codex keep existing settings and handlers and register absolute paths.
[Register again](../reference/cli/init.md#init-results) after moving the project or executables.

A write in a linked git worktree of the registered project is judged with the registered project's
config, by the file's absolute path: protected entries still match, while disciplines scoped by a
project-relative `target.path` pattern do not apply there. Its rows land in the registered project's
telemetry.

<a id="claude-code"></a>
## Connect Claude Code

```sh
pdks-claude-code init
```

Check the next call in the current session. Hooks can take effect immediately. If no telemetry
appears, reopen the project and check again. See the
[human evidence row](../reference/host-support.md#human-evidence) for witness valve support.

[Registration details](../reference/cli/init.md#init-claude-code)

<a id="codex"></a>
## Connect Codex CLI

```sh
pdks-codex init
```

Approve the definition through `/hooks`. Which nested Code Mode calls reach the hook depends on the
Codex version, so verify that an actual nested call is judged. Transcript files are never read. See
the [human evidence row](../reference/host-support.md#human-evidence) for witness valve support.
Perform protected changes from your own terminal.

[Registration details](../reference/cli/init.md#init-codex)

<a id="antigravity"></a>
## Connect Antigravity

```sh
pdks-antigravity init
```

Check that `.agents/hooks.json` contains the `polydeukes` entry. Open the project in Antigravity and
[verify a tool call](#what-to-check). Check [host support](../reference/host-support.md) before
choosing a discipline.

[Registration details](../reference/cli/init.md#init-antigravity)

<a id="change-set-surface"></a>
## Check staged changes with Git

Use this when you want git to judge staged changes before they become history.

```sh
git diff --cached --no-color --no-ext-diff --no-textconv --no-renames --src-prefix=a/ --dst-prefix=b/ | pdks covenant check --diff
```

Run it by hand, in CI, or from a commit hook. See
[Run the change-set check from git](./git-hooks.md) for hook tool setup and running without a hook.

The judge emits exit 0, 2, or 3 (an input it could not read) and never prompts. By default every
break on this surface — a `protectedPaths` violation included — lands as a row with a diagnostic on
stderr and exit 0: a staged gate-file change has already passed the session surface or was made by a
human, and this surface has no valve a human could answer. Add `--enforce block` to the command when
you want a `protectedPaths` violation or an entry set to `enforce: block` to exit 2. Whether a
commit stops is your hook wiring: configure it to honour the exit code. Assembly errors always exit 2.

<a id="witness-and-recovery"></a>
## Retry an intentional change with a witness

In a session whose host supplies [human evidence](../reference/host-support.md#human-evidence), send
the configured token alone on the first line, then retry the intentional change within its TTL. The
witness valve is consulted after a blocking result. Perform protected changes from your own terminal
when the host supplies no human evidence. The change-set surface has no witness prompt; your hook
acts on the exit code.

A witness cannot repair a missing executable, unapproved trust, or a disabled hook. Repair the path
or host approval and verify another real call and its telemetry.

<a id="what-to-check"></a>
## Verify the connection

Run `pdks explain` to check which disciplines loaded. Then check the route you connected.

- **Agent:** ask it to create a new text file in a scratch project you connected. With default
  settings, look for a new row naming that file in `.polydeukes/roi.log`. If it is missing, check
  the project's hook registration, any required approval and the
  [executable paths](../troubleshooting.md#executable-path). Retry with a new file.
- **Git:** run the [staged diff check](#change-set-surface) with a staged change. Read the
  [exit code and verdicts](../reference/cli/covenant-check.md#covenant-check-results). Exit 0 can
  include advice or skipped checks.

To confirm a specific discipline ran, look for its own ID in the
[judgment log](../troubleshooting.md#reading-verdict).

To check tracked changes, run `git diff HEAD | pdks covenant check --diff`. For a pull request,
specify the commits with `git diff <base>..<head> | pdks covenant check --diff`.
