# Connect Claude Code hooks, Codex CLI, Antigravity and Git

**English** · [한국어](../how-to/connect-surfaces.ko.md)

[Install the judge](./install.md) and the adapter for your host. Run its command in the project
root, then [verify the connection](#what-to-check). For [Git](#change-set-surface), install only the
judge.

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

```sh
git diff --cached --no-color --no-ext-diff --no-textconv --no-renames --src-prefix=a/ --dst-prefix=b/ | pdks covenant check --diff
```

- By default, violations produce a diagnostic and exit 0, including changes to protected paths.
- Add `--enforce block` to return 2 for protected paths and disciplines set to `block`.
  [Configure your hook or CI](./git-hooks.md) to honor the exit code.
- Assembly errors exit 2. Unreadable input exits 3. Git checks never prompt for a witness.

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

<a id="witness-and-recovery"></a>
## Recover a blocked session

If the host supplies [human evidence](../reference/host-support.md#human-evidence), follow the
[witness procedure](../troubleshooting.md#opening-a-blocked-call). Otherwise, make protected changes
in your own terminal.

[Register again](../reference/cli/init.md#init-results) after moving the project or an executable.
Check host approval and retry a real call.

<a id="linked-worktrees"></a>
## Linked Git worktrees

For a write in a linked worktree, the registered project supplies the configuration and log.
Protected paths still match the absolute file path. Project-relative `target.path` patterns do not
apply there.
