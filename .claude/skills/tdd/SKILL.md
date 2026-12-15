---
name: tdd
description: >-
  Run the TDD cycle for production code under packages/. Use audit entry for 'test audit', 'prune
  tests', '요식행위 테스트', '낮은 가치 테스트', or 'test 가치 평가'.
user_invocable: true
argument: "<feature-description> | audit <path-or-glob>"
---

# TDD cycle

Phases: **PRE-FLIGHT → RED → AUDIT → GREEN → REVIEW → VALIDATE**. `audit <path-or-glob>` enters at
AUDIT and stops after DELETEs land.

Invoke the three workers (`tdd-test-writer`, `tdd-test-auditor`, `tdd-implementer` in
`.claude/agents/`) on the execution tier per `.claude/rules/model-tiers.md`.

1. **PRE-FLIGHT (main session):** Search the touched area, symbols, and ticket ID via
   `./target/release/pdks-memory search` / `show`, read the PRD, and check current docs for any
   external library API. Ground findings in this session's tool output.
2. **RED (`tdd-test-writer`):** Pass the PRD spec, schemas/types, and existing test helpers (do not
   pass the implementation). First-run passes are valid when behavior already holds.
3. **AUDIT (`tdd-test-auditor`):** Classify every test as `P0`, `P1`, or `DELETE` and report
   coverage gaps. The main session applies DELETEs without asking and reports the pruned summary.
4. **GREEN (`tdd-implementer`):** Pass the surviving tests and source tree; implement the minimum
   code that passes without modifying test files.
5. **REVIEW (main session):** Check naming, duplication, alignment after deletions, and PRD
   invariants no test enforces. Rerun touched tests after edits.
6. **VALIDATE (main session):**
   - Rust: `cargo test -p <crate>`, `cargo fmt --all --check`,
     `cargo clippy -p <crate> --all-targets -- -D warnings`.
   - sdk-ts: `cargo build -p pdks`, `pnpm -F @polydeukes/sdk-ts test`,
     `pnpm -F @polydeukes/sdk-ts typecheck`, `pnpm check`.
   - Focused runs: `cargo test -p <crate> --test <target> [filter]` or
     `pnpm -F <pkg> exec vitest run <path>`.

Return any failure to its owning phase. After VALIDATE passes, run `/post-task`.
