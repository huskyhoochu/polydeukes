# When should you use Polydeukes?

**English** · [한국어](./when-to-use-polydeukes.ko.md)

<a id="what-it-is-not"></a> **Can you spot the violation in the finished code?** Start with your
existing linter. Consider Polydeukes when the same change is acceptable in one sequence of actions
and unacceptable in another.

<a id="fits"></a>

<a id="fits-approach"></a>
## Same change, different process

Two agents put the same version in `package.json`. One queried the registry with `npm view`. The
other relied on memory. The final file and Git diff are identical.

The [registry lookup recipe](./recipes/manifest-needs-evidence.md) looks for a successful earlier
`npm view` call in the session when the agent requests the edit. It cannot establish whether the
agent looked up the right package or chose a suitable version.

<a id="fits-needs"></a>

<a id="fits-elsewhere"></a>

<a id="q-claude-code-permissions"></a>

<a id="check-outcomes"></a>

<a id="q-biome"></a>

<a id="q-ast-grep"></a>

<a id="q-semgrep"></a>

<a id="q-commitlint"></a>

<a id="q-codeowners"></a>

<a id="comparison"></a>
## What do you need to check?

| Question                                               | Start with                                                                  |
| ------------------------------------------------------ | --------------------------------------------------------------------------- |
| Unused variables, restricted imports or formatting     | ESLint, Biome                                                               |
| Syntax patterns or data flow                           | ast-grep, Semgrep                                                           |
| Types and behavior                                     | Type checker, tests                                                         |
| Commit message format or required reviews              | commitlint, CODEOWNERS with branch protection                               |
| Forbidding a command on one host                       | Host permissions                                                            |
| Whether a lookup preceded an edit or who edited a test | Polydeukes [if the host supplies the evidence](./reference/host-support.md) |
| Whether two translation files changed together         | A Git diff script or Polydeukes `requireCompanion`                          |

<a id="q-git-hooks"></a>
## Already have a hook?

A hook can run a linter too. Keep a short script that handles one project well. Consider Polydeukes
when you find yourself repeatedly translating host events, switching between advice and blocking,
and recording why a check could not run.

A Git pre-commit hook never sees a commit that skips it.
[Check the command before execution](./recipes/hooks-stay-armed.md). Run tests in CI to cover
changes from other terminals too.

<a id="q-agent-instructions"></a>

<a id="choosing-order"></a> [When AI ignores AGENTS.md](./how-to/claude-md.md) ·
[Why Polydeukes?](./why-polydeukes.md)
