# Why Polydeukes?

**English** · [한국어](./why-polydeukes.ko.md)

Polydeukes is a **discipline framework** for passing practices learned through hands-on development
to an AI agent. You declare covenants. Polydeukes judges the evidence a connected surface supplies
and records the result. The aim is to reduce repeated supervision. A judgment cannot establish what
happened outside that surface or guarantee that the generated code is correct.

Tests can pass when one package imports a private file from another. Moving that file then breaks
the caller. A [public entry point covenant](./recipes/packages-meet-at-the-entry-point.md) can warn
or block when an edit matches that import pattern. It preserves a boundary you chose. Whether you
chose the right boundary remains a design question.

## The problem is unverifiable completion

An agent saying “done, tests pass” is not the same as evidence that the relevant tests ran. A prompt
can describe a good practice, but the instruction alone does not show whether it was followed. A
useful development system must distinguish a passing check, a detected violation, a check that could
not run, and work that never entered its observation boundary.

This distinction came from developing Polydeukes itself. A file edit could be refused while a script
produced the same contents outside the observed tool path. A supposedly safe test probe could miss
routing entirely. An overly broad path comparison could reject legitimate operations. These were
different defects, not interchangeable examples of a successful block.

The response is to make narrower, testable claims: which path was observed, what evidence was
available, which comparison ran, and which result was recorded. More blocking is not necessarily
better verification.

## What exists now

The project provides the Rust pdks judge, three separate host adapters, a memory extension, and
TypeScript, Rust, and Python SDKs. Two observation surfaces serve different purposes:

- The **session surface** judges one call before it runs — an input IR on stdin. Claude Code, Codex,
  and Antigravity have installers, and a program reaches the same surface through the TypeScript,
  Rust, or Python SDK;
  [what history and witness each host can prove
  differs](./reference/host-support.md#capabilities).
  An adapter uses stable host events to assemble that evidence rather than treating an undocumented
  transcript format as a contract.
- The **change-set surface** judges a unified diff read from stdin — a staged diff piped by a
  pre-commit hook, or any diff a tool produces. It works without an AI agent. A project may connect
  either or both surfaces according to its needs.

A discipline belongs to one of two lists, determined by what its declaration reads. `disciplines`
verifies results: the change-set surface judges its declarations before work is recorded in the
repository. The session surface also judges entries computable from one call's changed file and
`file` sources, at the violating call. A declaration reading `changes` belongs in `disciplines` and
is skipped on the session surface. `sessionDisciplines` holds process and human evidence from the
command line, transcript, `sidecar` channel, or actor; only the session surface judges it. The
loader refuses a misplaced entry, and `pdks explain` shows how each surface handles it.

A discipline is configuration data with extraction steps and relations. Seven relations and
seventeen mechanisms form the vocabulary. Mechanisms constrain declaration shape; surfaces determine
available evidence. Added-only tolerates existing matches, while pairing compares selected key sets.

See [how judgment works](./concepts/judgment.md),
[write
disciplines](./how-to/write-disciplines.md),
and the
[configuration
reference](./reference/configuration/index.md).

`pdks memory` invokes the separate pdks-memory executable, computing sections and links from current
Markdown. Documents are the record and changes appear on the next query. Unresolved links do not
prevent reading; pdks memory lint reports them with exit 1. Query history is a separate local log.
See [the memory walkthrough](./how-to/use-memory.md).

## Principles and their limits

<a id="shared-covenants"></a>

### Covenants handed to the AI

A covenant states a practice the developer has built up, as a criterion for judging the AI's work.
The developer decides what it says and whether it advises or blocks. An agent can edit unlocked
entries in the root `disciplines` list with a file tool. Set `locked: true` on a discipline to keep
the agent from relaxing it after a block.

Protection applies to observed actions. In a session, `shell-mod` blocks commands naming the root
config unless it can prove they are read-only. To protect an entire file, list it in
`protectedPaths`. Edits outside connected surfaces can go unobserved.

A human witness can allow a blocking judgment without rewriting the policy. In a supported session,
the token must stand alone on the first line of a human message and remain within its TTL. The
change-set surface has no prompt: the valve is the session surface's TTL witness, and the change-set
surface only emits an exit code that the user's hook consumes. The valve is consulted after judgment
and does not repair a broken assembly. An SDK call is judged as a call with no person in it: the
SDK's IR verb passes `--unattended`, so caller-supplied `session.userMessages` text never reaches a
declaration as a user message — it opens no witness valve, and a discipline using the `userTexts`
step records `skipped`. The SDK's caller is a program, the judge cannot distinguish SDK input from
adapter input, and only an adapter can distinguish a human message from other text.

### Deterministic judgment, explicit enforcement

The judge evaluates supplied data without opening files or making network requests. Reproducing a
verdict requires the same declaration and supplied evidence, not merely the same path name. The two
surfaces need not produce the same result when their observations differ.

An ordinary discipline defaults to `advise`. Promotion to `block` is the author's decision after
exercising both valid and violating cases. A surface's level and an entry's level compose with the
lenient side winning. Assembly errors remain failures; telemetry write failures do not change a
verdict. A declaration that cannot compile makes the whole configuration invalid, because an entry
that loads but can never judge reads as installed while it protects nothing. Missing evidence
follows the declared supply policy rather than an invented empty source.

One call leaves one row, and one component writes it. An agent adapter translates a host's payload
into the judge's input and hands it over; it decides nothing and records nothing. That holds on the
failure path too: when an adapter cannot build the input, it sends the reason to the judge instead
of recording the failure itself, so the writer never changes with the outcome.

A shared layer structure does not imply identical evidence. The three language SDKs call the
executable and return values for the same four operations. The three host adapters own event
translation, registration, and responses; the common runtime invokes the judge through the same
executable. Execution and failure handling are shared while each host supplies only what it can
prove. An unknown prompt origin is not promoted to a human message to make capabilities match.

When the judge cannot start, the Claude Code, Codex, and Antigravity adapters let the call proceed
unjudged and print installation guidance. If the judge starts but does not answer before its
deadline, the adapter stops it and the file-changing or shell call is refused. Prompts and session
end proceed.

### Evidence with a stated boundary

`passed`, `blocked`, `witnessed`, `advised`, and `skipped` describe judgment outcomes.
`unattributed` records a baseline finding, not a verdict. An empty observation, a skipped
registration, or a successful command exit is not proof that the whole project meets its promises.

Arbitrary child-process writes are not individually observed as session tool calls. Baseline
comparison can reveal unexplained protected changes afterward, but cannot reconstruct the missing
judgment. Logs and baseline files are local state; a Git clone does not transfer the history.
Instructions read by an agent are also not proof that a host invokes the installed hook.

## What the measurements say

These are historical observations from this repository, not a benchmark of other projects or a
measurement of the current release.

| Period                                           | Recorded observations                                                                                                                                                                                               |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| First self-use ticket                            | 133 rows: 75 passes, 2 blocks, 56 valve openings.                                                                                                                                                                   |
| v0.1 milestone                                   | 1,020 verdicts across three tickets: 455 passes, 13 blocks, 552 valve openings. The milestone audit also found five path-matching escapes to repair.                                                                |
| Five rounds before the advisory-default decision | No measured case of a real-time block preventing a bad edit; 93% of human valve openings concerned repairs to the judging chain. These are findings within those rounds, not proof that blocking is always useless. |
| Through 2026-08-26, five weeks                   | 7,446 rows: 6,438 `passed`, 686 `skipped`, 173 `blocked`, 88 `advised`, 47 `unattributed`, 14 `witnessed`.                                                                                                          |
| v0.5.0 advisory round                            | 73 of 735 advised rows, or 9.9%, had a later pass on the same target in the same session. One read-first discipline reached 77%; another reached 0% across 292 rows.                                                |
| v0.5.0 blocking observations                     | 88% of 162 blocks protected the judging chain; no false-block reports were filed. An assembly failure refused and recorded eight calls in 71 seconds.                                                               |

The advisory denominator counts calls, not independent decisions. An ignored advisory may recur. A
later pass is the measurement's operational definition of consumption, not proof that advice caused
improvement. No false-block reports is not proof that no false blocks occurred.

There is also selection bias: an agent may reshape a call before submitting it to avoid a predicted
refusal. In the project's interpretation, `passed` is an upper bound on compliance and `blocked` a
lower bound on intended violations. Neither count measures unsubmitted actions. The earlier
aspiration of “90-plus” predictability is a design goal, not an achieved rate.

The measurements motivated advice by default, a time-limited witness, and more explicit observation
records. They do not establish that the current delivery of advice is sufficient. In the recorded
host probe, stderr advice did not reach the model; the generated skill therefore asks the agent to
read telemetry at task boundaries. Host behavior must be checked rather than assumed.

<a id="decisions-the-measurements-forced"></a>
### Decisions the measurements forced

Five incidents changed a mechanism rather than a number. They are listed here because the current
design is hard to explain without them.

- **A banned word that edits respected and a shell heredoc did not.** The tool axis refused an edit
  carrying a banned word. The same content inside a heredoc reached the repository without a row,
  because the call never reached judgment. The shell axis gained heredoc-aware analysis and write
  detection for redirects.
- **A token that opened the valve from the middle of a sentence.** The witness token was matched
  anywhere in a human message, so asking when the witness would expire extended the window. The rule
  became first line, alone.
- **A request accepted as evidence.** The first `precedent` judgment counted a call that had merely
  been issued, so `echo "npm view yaml"` satisfied it more cheaply than running the check. Evidence
  now means a call that ran and reported success.
- **One file protected through its ancestors.** Protecting a single path by ancestry made the whole
  home directory protected; `cd` into it was refused for two weeks before anyone noticed. That path
  is now judged by full-path equality, and anything above the project root is out of scope.
- **Two hosts that agreed, and a third that did not.** Routing a call to the covenants that might
  judge it read the tool's arguments, while the judgment itself read the proven file change. Two
  hosts name their target in both places, so the disagreement stayed invisible until a third arrived
  whose edits carry a patch text and no path argument: its calls were routed nowhere and recorded as
  passed. Routing now reads the proven change as well. Passing on two hosts said they spell a path
  twice, not that the layer beneath them was right.

<a id="local-memory-and-further-reading"></a>
## Local memory and further reading

Of local **memory**, search and show over the project's documents, the links between them, the
obligations carried over to a key, and the chain of replaced records ship.

What Polydeukes is not, and which tool or role does each of those jobs, is listed in
[When Polydeukes fits and when another tool does](./when-to-use-polydeukes.md#what-it-is-not).

The name's story is in [STORY.md](../STORY.md). To try the implemented system, follow
[the
first-judgment tutorial](./tutorials/first-judgment.md).
For current limits and recovery, see [troubleshooting](./troubleshooting.md). The project's claims
should be read with those limits, not as a promise of complete supervision-free development.

## Observing shell commands and file contents

Protected-path mentions in shell commands are judged conservatively even when the command looks
read-only: a shell string and a direct file tool provide different evidence. When a shell write
cannot supply file contents, content disciplines record a skipped observation. Judge the finished
diff on the change-set surface to inspect its content. Connecting both surfaces lets a project check
the process and the resulting changes at their respective observation boundaries.
