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
## When is the evidence available?

**Before a write.** If only a generator should write SQL migrations, the path and the tool matter. A
generated file and a hand edit can have identical contents.
[Checking the requested path](./recipes/migrations-are-generated.md) lets you stop a connected
editor before it writes. That check alone cannot stop a shell command from writing the same file.

**Once the edits are together.** If saving an English page requires its Korean translation to have
changed already, which file can you save first? Instead,
[check both paths](./recipes/docs-stay-bilingual.md) in the staged change set. A reviewer still
needs to check that the translation says the same thing.

**When the service runs.** Can a customer still open an old order after the migration? Load a
representative order in a test. Neither the sequence of calls nor the list of files can answer that
question.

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

<a id="choosing-order"></a>
## Try one check first

Choose a mistake you have flagged twice in review. Write down a request that should fail and one
that should pass. What evidence distinguishes them? For example, you may want to stop edits to
generated SQL while allowing edits to the source schema. Try both requests. If both trigger the
check, narrow the path pattern before you turn on blocking.

<a id="q-agent-instructions"></a> [When AI ignores AGENTS.md](./how-to/claude-md.md) ·
[Why Polydeukes?](./why-polydeukes.md)
