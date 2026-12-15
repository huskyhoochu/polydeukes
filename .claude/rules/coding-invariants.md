---
paths:
  - "packages/**"
  - "conformance/**"
---

# Coding invariants

Constraints the code itself does not explain. For deep architecture, closed grammar lists, or
release registrations, query `pdks-memory` using the table in `AGENTS.md`.

## Process & judging boundaries

- **Fail closed, never panic.** Judge exit codes are `0 · 2 · 3` mapped in `main`; `covenant check`
  writes nothing to stdout. No `unwrap`, indexing, or panicking slice on external input.
- **Enumerate success, never failure.** Provenance and allowlists name positive markers (executed
  and succeeded, explicit human marker), never blocklists of spoofable roles.
- **Host envelope only for `actor`.** Read `agent_type` only from the host envelope — never from
  `tool_input`, user text, transcript body, or sidecar.
- **Do what was asked, where it was asked.** Act on received arguments and cwd; do not guess user
  intent, invent extra files, or widen a protection list into locking out the owner's off-switch.
- **Declared limit vs defect.** On undecidable shell/surface cases, a `skipped` telemetry row is a
  declared limit; a missing row or unjudged `passed` is a defect. Over-blocking on ancestor matches
  is intentional.
- **Ask which code path, not which input.** When fixing a bug, check sibling branches reaching the
  same conclusion, and re-read combined fixes after review so two valid edits do not compose into
  dead code.

## Tests & fixtures

- **Test by killed mutant, not pass count.** Every test must name the concrete production bug it
  catches. Enumerate contract axes and exercise both ends (including empty/degenerate inputs).
- **Discrimination over realism.** A fixture copied from production can carry redundant fields that
  mask a deleted branch; craft payloads that isolate the branch under test.
- **Async assertions:** Use `await expect(fn()).resolves` / `.rejects`, never
  `expect(fn).not.toThrow()`.
- **Adversarial verification:** For judge/adapter changes, spawn the real built binary against real
  payloads and pin `bash` explicitly when testing shell behavior (the ambient shell is `zsh`).

## Public source comments

- **Write for an external reader.** `packages/` is public source. Never reference `_docs/`, ticket
  IDs, PRD sections, `AC-n`, `P0`/`P1`, or TDD phases in code or tests — state the fact directly.
- **Delete by default.** Keep a comment only if removing it would cause a reader to change the code
  wrongly (why a constant, ordering, or strange fixture exists). No divider lines (`// ====`).
  Shorten without over-generalizing.

## Delegated work

- Treat subagent reports and old CI logs as claims, not truth. Spot-check cited files, recount
  tables, check the live registry (`npm view`) for publish state, and run `git status` + `git diff`
  after parallel edits.
