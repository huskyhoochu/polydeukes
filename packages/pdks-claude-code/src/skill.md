---
name: discipline-draft
description: >-
  Turn a described discipline problem into a registered entry in polydeukes.config — a judged entry
  when the declaration grammar and observed evidence can express it, a draft entry otherwise. Use
  when the user describes a recurring problem they want promised away ("I keep...", "stop X from
  happening", "we should never...", "how do I enforce Y").
---

# discipline-draft — from a problem to a registered discipline

A discipline climbs one ladder: `draft` (registered, never judged) → `advise` (judged, recorded,
never blocks — the default) → `block` (stops the call; **only the user chooses `enforce: block`**,
never write it from this skill).

For worked declarations and the full grammar, run `pdks docs show write-disciplines` and
`pdks docs show configuration --section disciplines` (`--lang ko` for Korean).

## 1. Restate as one promise

Write one sentence: _"X must not happen"_ or _"when A happens, B must also happen"_. If it needs
more than one _"unless"_, split it into separate promises. A path nobody may edit belongs in
top-level `protectedPaths:`, not `disciplines:`.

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

**Check observation limits before authoring:**
- Files outside the repo and writes inside child processes are not observed as session tool calls.
- Commit diffs have no transcript or `actor`; set `supply: pass` explicitly (logs `skipped`).
- Judgment compares supplied evidence only — it never executes benchmarks or proves prose true. Keep
  unmet promises as `draft: true` instead of downgrading them to a weak regex.

## 3. Author the entry (judged or draft)

**Expressible now:** Add to `disciplines:` (result/diff checks) or `sessionDisciplines:` (`command`,
`transcript`, `sidecar`, `actor` checks) with default `advise`:

```yaml
disciplines:
  - id: "no-focused-tests"
    why: "a committed .only silently shrinks the suite to one test"
    declare:
      mechanism: "added-only"
      scope: { source: "target.path", include: ["^src/"] }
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

**Regex authoring rules (write the pattern yourself; never punt it to the user):**
1. Patterns answer syntax, not semantics — narrow `scope` when the question is semantic.
2. `lines` splits and trims leading whitespace; on unsplit text, `^` matches only line 1 (use
   `(?:^|\n)`).
3. Test both directions: one string that must match and one nearby string that must not.

**Not expressible yet:** Register a draft (`id`, `why`, `draft: true` only) naming the missing
capability inside `why`.

## 4. Prove it fires, then close

1. Run `pdks explain` to verify the entry loads on the expected surfaces (or as an unpromoted
   draft).
2. For a judged entry, trigger one real scratch break — for `forbidden-command`, run one
   **harmless** matching command (at `advise` the command still executes) — and verify its `id`
   appears in `git diff HEAD | pdks covenant check --diff` (file declarations) or the configured
   `telemetry.logPath` (default `.polydeukes/roi.log`) for `forbidden-command` / `precedent`. Then
   revert and confirm a passing row (not `no-observation` or `supply-pass`).
3. Report which rung it landed on and note that `enforce: block` is the user's choice later.

## Notes

- **Upgrading without losing local edits:** `pdks claude-code init` never overwrites an existing
  skill. Generate a fresh copy in a scratch directory and merge manually.
- **Reading advisories:** Hook stderr is not shown to you; inspect `telemetry.logPath` (default
  `.polydeukes/roi.log`) at task boundaries and act on `advised` rows.
