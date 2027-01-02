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

<a id="decisions-the-measurements-forced"></a>
## What stays in your hands?

Start with advice. Test one valid edit and one violation. Once the scope is right, turn on blocking.
Lock the discipline if the agent must not change the condition. If the judge recorded `skipped` for
missing evidence, keep it separate from passes.

You still decide whether the design is sound and which exceptions to allow. The
[judgment record](./concepts/judgment.md#terms) tells you which covenant was checked on which
request.

<a id="local-memory-and-further-reading"></a> [Compare with linters](./when-to-use-polydeukes.md) ·
[Write a discipline](./how-to/write-disciplines.md) · [The story](./story.md)
