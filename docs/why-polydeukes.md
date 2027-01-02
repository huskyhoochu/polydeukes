# Why Polydeukes?

**English** · [한국어](./why-polydeukes.ko.md)

Even if you write “Use only public functions from other packages” in `CLAUDE.md` or `AGENTS.md`, an
AI agent can still import an internal function. The instruction itself can't check whether the agent
followed it on each edit. Polydeukes checks proposed changes before the editor writes the file and
can warn the agent or block the edit, so you don't have to watch every change.

<a id="shared-covenants"></a>
## How can you avoid repeating the same review comment?

The order screen might import `@acme/orders/internal/query` and still pass every test today. If the
orders package moves that internal file, the screen needs a fix too. That's why the team agreed to
use only the functions that `@acme/orders` exposes publicly.

Polydeukes calls a practice like this a **discipline**. A **covenant** is a condition you draw from
that practice and state precisely enough for a tool to check. For example, you can
[block edits that add imports from internal package paths](./recipes/packages-meet-at-the-entry-point.md).
Reviewers can then focus on which public function best fits the screen.

<a id="decisions-the-measurements-forced"></a>
## How much should you automate?

“Only write comments when necessary” depends on what the code does. You can ask the agent to take
another look only when
[an edit adds four or more consecutive `//` lines](./recipes/comments-stay-short.md). Existing
comments stay untouched, and the agent can keep a comment that explains a tricky calculation.

You decide [when to warn or block](./how-to/configure-project.md#choose-advise-or-block) and can
[lock the discipline](./how-to/write-disciplines.md) to keep the agent from changing the condition.
When Polydeukes lacks the information to run a check, it
[records `skipped`](./troubleshooting.md#reading-verdict) so you can distinguish an unchecked action
from one that passed.

<a id="reading-the-log"></a>
## How can you tell if a warning helped?

Compare the request that triggered a warning with the next request in the
[log](./concepts/judgment.md#terms) to see what the agent changed. If a warning keeps recurring,
check whether it also flags legitimate edits.

Of the 735 warnings this project recorded with v0.5.0, 73 (9.9%) had a later request that passed on
the same target in the same session. That figure alone can't tell you how often the warning caused
the agent to correct a mistake.

<a id="local-memory-and-further-reading"></a>
[When should you use Polydeukes?](./when-to-use-polydeukes.md) · [The story](./story.md)
