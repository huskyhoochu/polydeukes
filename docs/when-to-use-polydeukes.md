# When should you use Polydeukes?

**English** · [한국어](./when-to-use-polydeukes.ko.md)

Polydeukes enforces `AGENTS.md` and `CLAUDE.md` instructions deterministically through `PreToolUse`
hooks for Claude Code, Codex CLI, and Antigravity, as well as Git hooks. You declare each practice
as a **discipline** and its checkable condition as a **covenant** in `polydeukes.config.yaml`;
Polydeukes then warns or blocks AI coding agents before writing files, running commands, or
committing. Use it when the agent keeps making a mistake despite instructions in `CLAUDE.md` or
`AGENTS.md` and the finished code alone makes that mistake hard to spot.

<a id="fits"></a>
## When to use Polydeukes

<a id="fits-needs"></a>
### The agent edits generated SQL by hand

The agent should edit the source schema and regenerate the SQL so the fix survives the next run.
Before the editor writes the file, Polydeukes
[checks the path and blocks direct edits](./recipes/migrations-are-generated.md). This check doesn't
cover writes through shell commands.

<a id="fits-approach"></a>
### The agent writes a dependency version from memory

The agent should look up the version with `npm view` first. When the agent tries to edit the root
`package.json`, Polydeukes warns if it finds
[no successful lookup earlier in the session](./recipes/manifest-needs-evidence.md). It doesn't
check which package the agent looked up.

<a id="paired-docs"></a>
### The agent updates the English page and forgets the translation

The English and Korean pages should go in the same commit. Just before the commit, Polydeukes
[checks the staged files and warns if either page is missing](./recipes/docs-stay-bilingual.md).

<a id="skip-hooks"></a>
### The agent skips Git hooks

The repository's checks should run on every commit. Polydeukes
[blocks the commit command before it runs](./recipes/hooks-stay-armed.md) if it detects an option
that skips hooks.

<a id="what-it-is-not"></a>

<a id="fits-elsewhere"></a>

<a id="q-claude-code-permissions"></a>

<a id="check-outcomes"></a>

<a id="q-biome"></a>

<a id="q-ast-grep"></a>

<a id="q-semgrep"></a>

<a id="q-commitlint"></a>

<a id="q-codeowners"></a>

<a id="comparison"></a>
## When another tool fits better

| What to check                              | Tool                                          |
| ------------------------------------------ | --------------------------------------------- |
| Unused variables or formatting             | ESLint, Biome                                 |
| Syntax patterns or data flow               | ast-grep, Semgrep                             |
| Types and behavior                         | Type checker, tests                           |
| Commit message format and required reviews | commitlint, CODEOWNERS with branch protection |
| One forbidden command in a single agent    | That agent's permission settings              |

<a id="q-git-hooks"></a>

If a short Git hook script already does the job, keep it.

<a id="comparison-axes"></a>
## How Polydeukes compares to linters, Git hooks, and custom hook scripts

| Approach                      | When it checks                                                              | Configuration                               | Multi-host support                                             | Exception handling and audit log                             |
| ----------------------------- | --------------------------------------------------------------------------- | ------------------------------------------- | -------------------------------------------------------------- | ------------------------------------------------------------ |
| **Polydeukes** (`pdks`)       | Before file writes and shell commands (`PreToolUse` hooks) and on Git diffs | Declarative YAML (`polydeukes.config.yaml`) | One config across Claude Code, Codex CLI, Antigravity, and Git | Session **witness** token and tab-separated judgment log     |
| **ESLint, Biome, Git hooks**  | After files are written or at commit time                                   | Tool-specific config or shell scripts       | Repository-level (no session tool history)                     | Inline disables or `--no-verify`; no agent-session audit log |
| **Hand-written hook scripts** | Before or after tool calls                                                  | Custom script code per check                | Separate scripts per host hook schema                          | Custom code required for approvals and structured logs       |
| **Single-host hook tools**    | Host hook events                                                            | Varies by tool                              | Tied to one host's hook format                                 | Varies by tool                                               |

A **witness** token can open a blocked call only when the host supplies
[evidence of a human message](./reference/host-support.md#human-evidence). Git diff checks have no
witness valve. By default, `pdks` writes tab-separated records to `.polydeukes/roi.log`.

<a id="choosing-order"></a>

<a id="q-agent-instructions"></a>
## Pick your first check

Choose one mistake you've flagged twice in review. To try the
[generated migration recipe](./recipes/migrations-are-generated.md) with warnings first, set
`enforce: advise` before adding it to your configuration. Check that editing generated SQL triggers
a warning and editing the source schema doesn't. Once that works,
[turn on blocking](./how-to/configure-project.md#choose-advise-or-block).
