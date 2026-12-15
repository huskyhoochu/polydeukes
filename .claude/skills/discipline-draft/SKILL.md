---
name: discipline-draft
description: >-
  Turn a described discipline problem into a registered entry in polydeukes.config — a judged entry
  when the declaration grammar can express it, a draft entry otherwise. Use when the user describes a
  recurring problem they want promised away ("I keep...", "stop X from happening", "we should
  never...", "how do I enforce Y").
---

# discipline-draft — from a problem to a registered discipline

A discipline climbs one ladder: `draft` (registered, never judged) → `advise` (judged, recorded,
never blocks — the default) → `block` (stops the call; **only the user chooses `enforce: block`**,
never write it from this skill).

Query the bundled docs from the repo root: `cargo run -q -p pdks -- docs show write-disciplines` and
`cargo run -q -p pdks -- docs show configuration --section disciplines` (`--lang ko` for Korean).

## 1. Restate as one promise

Write one sentence: _"X must not happen"_ or _"when A happens, B must also happen"_. Split if it
needs more than one _"unless"_. A path nobody may edit belongs in top-level `protectedPaths:`, not
`disciplines:`.

## 2. Classify the mechanism and evidence boundary

Pick a mechanism whose admitted axes and relations contain what your declaration reads (`scope`
filtering does not count toward extracted axes):

| Mechanism                         | Axes               | Relations            | Use when                                                               |
| --------------------------------- | ------------------ | -------------------- | ---------------------------------------------------------------------- |
| `added-only`                      | `change`           | `empty`              | Forbid newly added matches (`onlyIn` over `pre`/`post`, `count: true`) |
| `one-way-marker`                  | `change`           | `subset`             | Existing markers must remain after edit                                |
| `naming`                          | `change`           | `empty`, `nonEmpty`  | `scope` reads `target.path`                                            |
| `forbidden-command`               | `change`           | `empty`              | `scope` reads `command` (syntax match, not shell semantics)            |
| `self-absolution-ban`             | `change`           | `unchanged`, `empty` | Protect extracted fields/paths from removal                            |
| `pairing`                         | `world`            | `equal`, `subset`    | Compare supplied files/keys (e.g. locale parity)                       |
| `companion`                       | `change`, `world`  | `implies`            | Multi-file co-change presence (`changes`)                              |
| `controlled-vocabulary`           | `change`, `world`  | `subset`             | Extracted values must belong to an allowed set                         |
| `monotonic-order`                 | `change`, `world`  | `ordered`            | Sequence ordering (not presence)                                       |
| `fingerprint-sync`                | `world`            | `equal`              | Compare supplied stamps (no generator runs at judgment)                |
| `producer-owned` / `actor-scope`  | `actor`            | `empty`, `nonEmpty`  | Requires host-provided `actor`                                         |
| `precedent`                       | `history`, `world` | `nonEmpty`           | Requires observed earlier call in session transcript                   |
| `turn-locality` / `stated-ground` | `history`          | `nonEmpty`           | Requires observed turns or recorded reasoning text                     |
| `phase-order`                     | `history`          | `ordered`            | Observed call ordinals                                                 |
| `scoped-valve`                    | any                | any                  | Requires an explicit `witness` block                                   |

`delegated-scope` is reserved and rejected in current declarations.

**Observation limits:** files outside the repo and child-process writes are not observed as session
tool calls; commit diffs have no transcript/`actor` (`supply: pass` logs `skipped`); judgment
compares supplied evidence only and never executes benchmarks or proves prose true (keep unmet
promises as `draft: true`).

## 3. Author the entry (judged or draft)

**Expressible now:** Add to `disciplines:` (result/diff checks) or `sessionDisciplines:` (`command`,
`transcript`, `sidecar`, `actor` checks) with default `advise`:

```yaml
disciplines:
  - id: "no-focused-tests"
    why: "a committed .only silently shrinks the suite to one test"
    declare:
      mechanism: "added-only"
      scope: { source: "target.path", include: ['\.test\.[tj]s$'] }
      supply: { pre: "empty", post: "empty" }
      extract:
        before:
          [{ op: "source", of: "pre" }, { op: "lines" }, { op: "keyByPattern", re: '(\.only\()' }]
        after:
          [{ op: "source", of: "post" }, { op: "lines" }, { op: "keyByPattern", re: '(\.only\()' }]
        added: [{ op: "onlyIn", of: "after", notIn: "before", count: true }]
      relate:
        - {
            id: "nothing-added",
            relation: { op: "empty", of: "added" },
            message: "adds {key}: {value}",
          }
```

**Regex rules (author it yourself):**
1. Patterns answer syntax, not semantics — narrow `scope` for semantic questions.
2. `lines` splits and trims leading whitespace; on unsplit text, `^` matches only line 1 (use
   `(?:^|\n)`).
3. Test one must-match and one nearby must-not-match string before registering.

**Not expressible yet:** Register a draft (`id`, `why`, `draft: true` only) naming the missing
capability inside `why`.

## 4. Prove it fires, then close

1. Run `cargo run -q -p pdks -- explain` to confirm the entry loads on the expected surfaces.
2. Trigger one real scratch break — for `forbidden-command`, run one **harmless** matching command
   (at `advise` it still executes) — and confirm its `id` appears in
   `git diff HEAD | ./target/release/pdks covenant check --diff` (file declarations) or
   `.polydeukes/roi.log` (`forbidden-command` / `precedent`), then revert and confirm a passing row.
3. Report the rung (`draft` / `advise`) and note that `enforce: block` is the user's choice later.
   Inspect `.polydeukes/roi.log` at task boundaries to act on `advised` rows.
