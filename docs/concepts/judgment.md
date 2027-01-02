# How a judgment works

**English** · [한국어](./judgment.ko.md)

<a id="terms"></a>
## How does a discipline become a covenant?

A **discipline** is a development practice you want an agent to follow. A **covenant** is a
condition derived from that practice that the judge can check against observable evidence.

| Concept    | Migration example                                                                                       |
| ---------- | ------------------------------------------------------------------------------------------------------- |
| Discipline | Edit the source schema and regenerate migrations.                                                       |
| Covenant   | Never use the editing tool to modify SQL files under `migrations/` directly.                            |
| Evidence   | The agent requests an edit to `migrations/001.sql`.                                                     |
| Verdict    | The call breaks the covenant. Advice records `advised`. With blocking enabled, the result is `blocked`. |

The **judge** checks the requested path. That **verdict** cannot establish whether the generator ran
or the schema design is sound. See the [migration recipe](../recipes/migrations-are-generated.md)
for path patterns.

<a id="surfaces"></a>
## When is evidence available?

A **surface** determines when evidence is gathered:

- The session surface observes a supported host's tool call before it runs.
- The change-set surface observes staged changes, working-tree changes, or a revision range.

Connect a surface through a supported integration, then confirm it observes an actual call or diff.
See [connect the surfaces](../how-to/connect-surfaces.md).

<a id="declarations"></a>
## Declarations and their limits

Each entry in `disciplines` identifies a practice by `id`. State its covenant with a keyword such as
`forbid.edit` or [use `declare`](../reference/declaration-language/index.md) for more complex
conditions. `why` explains the practice. `enforce` selects the response to a violation. The judge
checks the covenant even when the response is advice.

The fixed sources are `target.path`, `pre`, `post`, `state`, `changes`, `command`, and `actor`.
Additional bindings can read a named file, a sidecar channel, or session history. A declaration can
only use sources the surface supplies. The same declaration can therefore be judged on one surface
and skipped, or not match its scope, on another.

`state` pairs before and after values on a modification. It is not persistent state across runs, an
assertion that a workflow advanced, or proof that a command succeeded. The `unchanged` relation
consumes a paired extraction; other relations consume single extractions. Additions and deletions do
not carry that modification pair. Missing evidence follows the declaration's `supply` policy, not a
fabricated empty file.

A `draft: true` entry records a practice that has not been promoted into a declaration. It does not
judge or emit a telemetry row. Do not use a draft merely because a valid declaration needs more
testing. Conversely, do not invent a step or mechanism when the grammar lacks the evidence or
comparison you need. [Write disciplines](../how-to/write-disciplines.md) starts with a check for
added direct requests and also covers locale key comparison and a draft the engine cannot judge.

<a id="relations"></a>
## Seven relations

A relation returns the elements for which its comparison fails. The judgment log calls these
elements `witnesses`. An empty witness list means the relation holds. For the `empty` relation
specifically, that happens when its input has no items.

| Relation    | Requirement                                                          |
| ----------- | -------------------------------------------------------------------- |
| `empty`     | The extraction contains no items.                                    |
| `nonEmpty`  | The extraction contains at least one item.                           |
| `equal`     | Both extracted collections agree.                                    |
| `subset`    | Every item on the left is present on the right.                      |
| `implies`   | The left-hand key requirements have corresponding keys on the right. |
| `ordered`   | The extracted sequence satisfies the declared ordering.              |
| `unchanged` | Values at shared keys agree before and after a modification.         |

Keys and values have different roles. Keys identify items for keyed comparisons and combination;
values are compared structurally. A comparison of translation keys does not compare translated text.
Extraction decides which distinction a relation can see.

<a id="mechanisms"></a>
## Seventeen mechanism names

A mechanism names the purpose and allowed shape of a declaration, not a new comparison operator. The
compiler derives the evidence axes and relations from the syntax and checks that they fit the chosen
mechanism.

`pairing`, `companion`, `monotonic-order`, `fingerprint-sync`, `producer-owned`,
`self-absolution-ban`, `actor-scope`, `precedent`, `phase-order`, `turn-locality`, `stated-ground`,
`controlled-vocabulary`, `naming`, `added-only`, `one-way-marker`, `scoped-valve`, and
`forbidden-command` are the closed catalog.

`scoped-valve` requires a declaration-level `witness` block; `naming` scopes on `target.path`;
`forbidden-command` scopes on `command`. See the
[configuration
reference](../reference/configuration/index.md#disciplines)
for syntax and extraction steps.

<a id="verdicts"></a>
## Interpret the result, not just the exit code

| Record         | Meaning                                                                      |
| -------------- | ---------------------------------------------------------------------------- |
| `passed`       | The observed input was judged and upheld the covenant.                       |
| `blocked`      | The observed input broke the covenant and was refused.                       |
| `witnessed`    | A blocking judgment was allowed through its witness valve.                   |
| `advised`      | A violation was recorded without stopping the operation.                     |
| `skipped`      | The absence of a judgment was recorded. It is not a pass.                    |
| `unattributed` | Baseline comparison found protected movement without an explaining judgment. |

The final record is a comparison finding, not a judge's verdict. Telemetry uses the same event
column to record it. An `advised` or `skipped` observation may exit 0; that does not establish that
the practice was followed. An empty observation set establishes nothing about other files.

<a id="enforcement-and-witness"></a>
## Enforcement and the witness valve

Discipline entries default to `advise`. Promote an entry with `enforce: block` only after checking
both its violating and valid cases. The change-set surface's level and an entry's level compose:
**the lenient side wins**. Setting only the surface to `block` does not enable blocking for every
entry. Protection of the judging chain is separate from ordinary discipline entries.

The top-level `witness` setting configures the human witness valve. In a session that supplies human
evidence, a person can use the token to allow a call blocked by a protected path or by an ordinary
discipline with `enforce: block`. The row records `witnessed` and retains the discipline's offending
items in `witnesses`. The change-set command returns an exit code to Git or CI. On an `--unattended`
call, including SDK calls, the human witness valve stays closed. A declaration's own `witness` block
evaluates evidence for that discipline's valve. See
[witness and recovery](../how-to/connect-surfaces.md#witness-and-recovery) and
[troubleshooting](../troubleshooting.md).
