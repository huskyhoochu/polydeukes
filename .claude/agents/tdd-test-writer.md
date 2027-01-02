---
name: tdd-test-writer
description: >-
  Write tests from the PRD specification for the TDD RED phase. Use before implementation to
  establish the behavior the contract requires.
tools: Read, Glob, Grep, Bash, Write, Edit
---

# Write contract tests

Read `.claude/rules/anti-slop.md` and `.claude/rules/coding-invariants.md`. Design tests from the
PRD, public types, schemas and neighboring tests. Do not read the implementation under test.

- For covenant violations verify exit 2, verdict and telemetry identity. Prove unrelated calls still
  pass. Prefer explicit assertions and suite fixtures.
- Rust executable tests go in `tests/`, sdk-ts tests in `__tests__/*.test.ts`. Use English titles
  and comments, and `import type` in TypeScript.
- Run focused tests per the TDD skill. Report each defect caught, covered axes, results and spec
  discrepancies. A first-run pass can reflect existing behavior. Remove scratch files.
