# [![Polydeukes](./.github/assets/polydeukes.png)](https://polydeukes.dev/)

**English** · [한국어](./README.ko.md) · [Documentation](./docs/README.md) · [MIT](./LICENSE)

**Polydeukes checks file edits and shell commands before AI coding agents run them.** It works with
Claude Code, Codex CLI and Antigravity. You can also check Git diffs in CI.

<a id="quick-start"></a> <a id="supported-platforms"></a> <a id="thin-core-and-packages"></a>
<a id="status-and-cli"></a>
## Install

On macOS arm64 or Linux with Homebrew, **run one command** for your environment. Each adapter
installs the Rust judge `pdks` as a dependency.

**Claude Code**

```sh
brew install huskyhoochu/polydeukes/pdks-claude-code
```

**Codex CLI**

```sh
brew install huskyhoochu/polydeukes/pdks-codex
```

**Antigravity**

```sh
brew install huskyhoochu/polydeukes/pdks-antigravity
```

**Git / CI**

```sh
brew install huskyhoochu/polydeukes/pdks
```

[Windows](./docs/how-to/install.md#platforms) · [npm](./docs/how-to/install.md#npm) ·
[PyPI](./docs/how-to/install.md#pypi) · [Cargo](./docs/how-to/install.md#cargo) ·
[Release archives](./docs/how-to/install.md#releases)

Check with `pdks --version`. To connect an existing project, run the matching command at its root.
To try it in a [sample project](#try-it), skip this step.

| Environment | Connect your project    |
| ----------- | ----------------------- |
| Claude Code | `pdks-claude-code init` |
| Codex CLI   | `pdks-codex init`       |
| Antigravity | `pdks-antigravity init` |
| Git         | `pdks init`             |

On Codex, approve hooks with `/hooks`.

All three agent adapters bundle the
[`discipline-draft` skill](./docs/how-to/write-disciplines.md#discipline-draft). Run the adapter’s
`init` to install it in your project, then describe a recurring mistake to your agent. The Git-only
command `pdks init` skips the skill.

> We keep bypassing our shared timeout. Warn me when someone adds a direct `fetch()` call outside
> `src/http/client.ts`.

<a id="try-it"></a>
## Try the Claude Code adapter

With the Claude Code adapter installed, open a terminal outside an existing project.

For example, an agent can write a new file in your project. What happens if it tries to overwrite
the settings that register its own hooks?

| Proposed write                | Default judgment       |
| ----------------------------- | ---------------------- |
| `Write .claude/settings.json` | **Blocked** · `exit 2` |
| `Write example.txt`           | **Allowed** · `exit 0` |

```sh
mkdir pdks-example && cd pdks-example
git init
pdks-claude-code init
```

Send two simulated `PreToolUse` events to the adapter. Only the path changes. The adapter judges the
requests without writing either file.

```sh
check_write() {
  printf '{"hook_event_name":"PreToolUse","tool_name":"Write","tool_input":{"file_path":"%s","content":"{}"}}\n' "$1" |
    pdks-claude-code hook --project-root "$PWD" --pdks "$(command -v pdks)"
  printf 'exit=%s\n' "$?"
}

check_write .claude/settings.json
check_write example.txt
```

Expect `exit=2`, then `exit=0`. The last two entries in `.polydeukes/roi.log` show `blocked` and
`passed`. To check that Claude Code actually sends events, follow the
[first judgment tutorial](./docs/tutorials/first-judgment.md).

<a id="what-it-is"></a>
## Protect generated SQL

Suppose [AGENTS.md](./docs/how-to/claude-md.md) says “Edit the schema and regenerate migrations.” A
practice you want the agent to follow is a **discipline**.

A **covenant** is a checkable condition derived from that practice. Here it is “Never directly edit
a SQL file under `migrations/`.” [See how judgment works](./docs/concepts/judgment.md#terms) or try
it below. In your editor, add this discipline to the generated `polydeukes.config.yaml`. Keep the
existing protection settings.

```yaml
disciplines:
  - id: generated-sql
    why: "Regenerate migrations from the source schema."
    enforce: block
    forbid:
      edit:
        files: ['^migrations/.*\.sql$']
        message: "Regenerate {value} from the source schema."
```

Run `pdks explain` to confirm that `generated-sql` loaded. In the same terminal, try
`check_write migrations/001.sql` (blocked) and `check_write schema.sql` (allowed). This checks the
destination of a file edit. It cannot tell you whether the schema is well designed.

Disciplines advise by default. Here, `enforce: block` stops the edit.
[Adapt this example to your generator](./docs/recipes/migrations-are-generated.md).

The `check_write` helper sends a Claude Code hook payload. The `generated-sql` discipline checks
[file edits](./docs/reference/host-support.md#file-edits) from Claude Code, Codex CLI, and
Antigravity. It checks the path even when the adapter supplies no
[actor](./docs/reference/host-support.md#actor).

<a id="documents"></a> <a id="learning-path"></a> <a id="tutorials-and-guides"></a>
<a id="reference-layer"></a> <a id="why-and-the-journal"></a> <a id="design-blueprint"></a>
## Where to go next

- [Write a discipline](./docs/how-to/write-disciplines.md) or
  [browse recipes](./docs/recipes/index.md).
- [Check Git diffs in CI](./docs/how-to/connect-surfaces.md#change-set-surface) or
  [diagnose a block](./docs/troubleshooting.md).
- [Search project decisions with `pdks-memory`](./docs/how-to/use-memory.md).
- [Call the judge from TypeScript, Rust or Python](./docs/README.md#reference-packages).
- [Understand the architecture](./docs/README.md#shape-of-the-thing) and
  [the design choices](./docs/why-polydeukes.md).
- [Check compatibility](./docs/reference/compatibility.md) or [read the changelog](./CHANGELOG.md).

[Documentation index](./docs/README.md) · [The story behind the name](./docs/story.md) ·
[Author’s introduction (Korean)](https://funes-days.com/dev/polydeukes-open-source)

<a id="license"></a>

[MIT](./LICENSE) © Hyung Soo Seung
