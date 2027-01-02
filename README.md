# [![Polydeukes](./.github/assets/polydeukes.png)](https://polydeukes.dev/)

**English** · [한국어](./README.ko.md) · [Documentation](./docs/README.md) · [MIT](./LICENSE) ·
<a href="https://deepwiki.com/huskyhoochu/polydeukes"><picture><source type="image/svg+xml" srcset="./.github/assets/deepwiki.svg"><img alt="Ask DeepWiki" src="https://deepwiki.com/badge.svg" width="116" height="24" align="absmiddle"></picture></a>

**Polydeukes checks file edits and shell commands before AI coding agents run them.** It works with
Claude Code, Codex CLI and Antigravity. You can also check Git diffs in CI.

For example, an agent can write a new file in your project. What happens if it tries to overwrite
the settings that register its own hooks?

| Proposed write                | Default judgment       |
| ----------------------------- | ---------------------- |
| `Write .claude/settings.json` | **Blocked** · `exit 2` |
| `Write example.txt`           | **Allowed** · `exit 0` |

<a id="quick-start"></a>
## Try both writes

Use your own terminal outside an existing project. On macOS or Linux with Homebrew, install the
open-source Rust judge and the Claude Code adapter.
[Other installation options, including Windows](./docs/how-to/install.md).

```sh
brew install huskyhoochu/polydeukes/pdks huskyhoochu/polydeukes/pdks-claude-code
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

Suppose your [CLAUDE.md instruction](./docs/how-to/claude-md.md) says “Edit the schema and
regenerate migrations.” Make the part you can check explicit. In your editor, add this discipline to
the generated `polydeukes.config.yaml`. Keep the existing protection settings.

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

This example checks Claude Code file tools. Codex and Antigravity omit the
[actor information](./docs/reference/host-support.md#actor) this discipline needs.

<a id="supported-platforms"></a> <a id="thin-core-and-packages"></a> <a id="status-and-cli"></a>
## Connect your project

Install the adapter for your host alongside `pdks`, then run its command in the project root. Git
needs only `pdks`.

| Host        | Setup                   |
| ----------- | ----------------------- |
| Claude Code | `pdks-claude-code init` |
| Codex CLI   | `pdks-codex init`       |
| Antigravity | `pdks-antigravity init` |
| Git         | `pdks init`             |

On Codex, approve hooks with `/hooks`. Each adapter supplies
[different evidence](./docs/reference/host-support.md). A skipped check tells you the judge could
not evaluate it. Only a completed check can pass.

Prebuilt binaries support macOS arm64, Linux x64 and arm64, and Windows x64 and arm64.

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
- [Check compatibility](./docs/reference/compatibility.md),
  [migrate](./docs/how-to/migrate-to-rust.md) or [read the changelog](./CHANGELOG.md).

[Documentation index](./docs/README.md) · [The story behind the name](./docs/story.md) ·
[Author’s introduction (Korean)](https://funes-days.com/dev/polydeukes-open-source)

<a id="license"></a>

[MIT](./LICENSE) © Hyung Soo Seung
