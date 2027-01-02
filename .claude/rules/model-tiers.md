# Model tiers, authority, and cross-model review

Use the strongest reasoning tier for judgment and review; use a faster execution tier for bounded
implementation against a fixed spec.

## Tiers

| Tier     | Runs                                                    |
| -------- | ------------------------------------------------------- |
| `opus`   | Architecture, PRD, review finders/verifiers, synthesis  |
| `sonnet` | Bounded TDD workers (`tdd-*`) and fixed-procedure tasks |
| `pro`    | Cross-model review / primary session on Gemini          |
| `flash`  | Lightweight read-only lookups on Gemini                 |

`.claude/agents/*.md` files name no model; callers pass the execution tier explicitly when spawning
workers so defaults stay on the primary reasoning tier.

## Authority & orchestration

- **Main session (orchestrator only):** Orchestrates every user request and delegates execution
  (codebase research, PRD drafting, implementation, test writing/auditing, doc edits, and reviews)
  to agents by default. Keeps the `main` checkout reserved for orchestration, passes every worker
  its absolute worktree path, branch, and non-overlapping owned files, verifies returned claims
  against live tool output and diffs (per `coding-invariants.md`), triages findings and audit
  deletions, manages commits, pushes and trackers, and explains any inapplicable step. Respect
  mandatory checks and the explicit exemption in [post-task](../skills/post-task/SKILL.md).
- **Owner decides:** approving a PRD, merging a PR (including release-please PRs), launching
  `/code-review ultra`, changing a session-protected path, and opening the witness valve.
- **Workers** execute only their assigned slice inside the given worktree path and owned files, and
  return concrete evidence (commands run, paths changed, unresolved gaps). Workers never edit files
  outside their assignment or reset another session's branch.

## Cross-model PR review

PR code review must be run by the **other two model families** (via T3 Code `delegate_task` or
cross-provider dispatch), never solely by the implementing family:

| Implementing family  | Required PR reviewers         |
| -------------------- | ----------------------------- |
| Claude               | Gemini (Antigravity) + Codex  |
| Codex                | Claude + Gemini (Antigravity) |
| Gemini (Antigravity) | Claude + Codex                |

If a required provider is unavailable, report the gap explicitly to the owner instead of silently
substituting the implementing family.
