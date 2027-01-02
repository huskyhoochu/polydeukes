---
paths:
  - "_docs/**"
  - "docs/**"
  - "**/*.md"
---

# Docs, claims, and development process

For the full Korean canon and verb table, run
`./target/release/pdks-memory show _docs/knowledge/foundation.adr.korean-canon-and-vocabulary`.

## Writing & claims

- **Describe what is, not what was left out.** No "deliberately omitted", no rejected-alternative
  markers, and no mannered metaphors where a literal phrase exists.
- Prefer examples with widely recognized tools. Explain the mechanism when a niche product
  distracts. Keep commands, integrations and evidence exact.
- **Finite domains only.** Acceptance criteria and deferrals must name either code paths or an
  enumerated list — never universals over an infinite input space ("cannot be bypassed").
- **Numbers require their domain.** Always state the corpus, size, and denominator. Note that
  dogfooding `passed` is an upper bound and `blocked` a lower bound (preemptive shaping leaves no
  row). Re-measure before reusing old numbers on a changed codebase.
- **Korean public docs:** Use `합니다` / `하세요`, Latin script for product/host names
  (`Polydeukes`, `Claude Code`, `Codex`), no clipped Sino-Korean (`실측` → `실제 측정`), and keep
  `*.md` / `*.ko.md` in sync.

## Development process

- Follow [the ticket workflow](../skills/ticket/SKILL.md) for roadmap work.
- **Retrofits & external reports:** A gap in a finished ticket gets a suffix retrofit ticket
  (`COVENANT-01b`); an outside GitHub report (`huskyhoochu/polydeukes#<n>`) takes `ISSUE-<n>` after
  reproduction in a scratch repo with the released `pdks` binary. Archived PRDs stay immutable (add
  only a footnote pointing to the retrofit/`ISSUE-<n>`).
- **Code vs design docs:** Shipped code and archived PRDs own current behavior; design docs own
  unimplemented plans. Triage disagreements rather than assuming either side wins.
- **Milestone gate:** When all Exit Criteria hold: ① verify every criterion's command and run
  `uv run bench/memory/run.py ./target/release/pdks-memory` (record results in
  `memory.research.public-benchmark.md`), ② add a dogfooding journal round, ③ obtain owner approval
  and merge the release-please PR, ④ append the gate entry and Exit Criteria to
  `_docs/roadmap.history.md`.
