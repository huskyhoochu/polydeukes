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

## Authority

- **Main session** triages findings and audit deletions, manages commits, pushes and trackers, and
  explains any inapplicable step. Respect mandatory checks and the explicit exemption in
  [post-task](../skills/post-task/SKILL.md).
- **Owner decides:** approving a PRD, merging a PR, launching `/code-review ultra`, changing a
  session-protected path, and opening the witness valve.
- **Workers** execute their assigned slice only.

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
