# Why Polydeukes?

**English** · [한국어](./why-polydeukes.ko.md)

Imagine regenerating a schema and losing an agent’s fix. The agent edited a generated file directly.
The tests passed at the time.

Developers learned how to avoid mistakes like this through experience. Polydeukes lets you pass
those practices to an AI agent and maintain a minimum standard without watching every edit.

<a id="shared-covenants"></a>
## How do you pass on a practice?

A **discipline** is a practice you choose, such as editing the source schema and regenerating
migrations.

A **covenant** is a condition derived from that practice that you can check against evidence. “Never
edit generated migrations directly with the file tool” can be checked from the requested path.

With [this discipline configured](./recipes/migrations-are-generated.md), the judge checks the path
before the connected editing tool writes the file. Preventing a direct edit cannot prove that the
generator ran. To verify that the output matches the source, regenerate the files and compare them
in CI.

## Can you pass on design decisions and personal preferences?

Where does “keep database access out of the order screen” first break down? It might start with a
single import. A view reaches into the orders package for an internal query instead of using a
public function. [Checking the package entry point](./recipes/packages-meet-at-the-entry-point.md)
can catch that line. If the view can reach the database another way, you still need to examine that
path.

Personal preferences work the same way. “Only comment when necessary” asks the agent to decide what
you find useful on each edit. You can instead ask for a second look whenever an edit
[adds four consecutive comment lines](./recipes/comments-stay-short.md). Existing comments stay
untouched.

A fix that will disappear on regeneration is worth stopping before the write. A four-line comment
may be essential to understanding a calculation. Consider the cost of a mistake and how often
exceptions arise when choosing between blocking and advice. An agent can meet every condition and
still choose the wrong data model. That question belongs in design review.

<a id="decisions-the-measurements-forced"></a>
## What stays in your hands?

Start with advice. Test one valid edit and one violation. Once the scope is right, turn on blocking.
Lock the discipline if the agent must not change the condition. If the judge recorded `skipped` for
missing evidence, keep it separate from passes.

## What can you learn from a judgment?

Pick one advisory in the [judgment log](./concepts/judgment.md#terms). Did the agent try the same
target again in that session? If the next request passed, compare the requests to see what changed.
If there is no later request, the log cannot tell you whether the agent abandoned the task or
finished it another way.

In this project's v0.5.0 trial, 73 of 735 advisories (9.9%) had a later pass on the same target in
the same session. That count alone cannot tell us how many mistakes the advice prevented. When the
same advisory keeps appearing, check whether it catches legitimate work and whether its message
tells the agent what to do next.

<a id="local-memory-and-further-reading"></a> [Compare with linters](./when-to-use-polydeukes.md) ·
[Write a discipline](./how-to/write-disciplines.md) · [The story](./story.md)
