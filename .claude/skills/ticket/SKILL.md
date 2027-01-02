---
name: ticket
description: >-
  Run a ticket from PRD through implementation, review, merge, and archiving. Use when starting a
  roadmap or ISSUE ticket, including 'CORE-03 시작', 'CONFIG-01 작업해줘', or 'start the next task'.
user_invocable: true
argument: "<ticket-id> (e.g. CORE-03)"
---

# Ticket loop

The main session orchestrates every ticket and delegates execution to workers; workers return
evidence for their assigned worktree and files. Reserve the `main` checkout for orchestration.
Standalone chores and doc edits without a ticket may go directly to `main`; run `/post-task` for
substantial work.

## PRE

1. Verify an open Forgejo issue on `b95labs/polydeukes` starting with `<ID>` whose dependencies are
   closed; otherwise stop and report. Read the issue body and its milestone Exit Criteria.
2. Build `pdks-memory` once (`cargo build --release -p pdks-memory`), then query `search <area>`,
   `obligations <ID>`, and `search <ID>`. Open hits with `show <id>` and account for each in the
   PRD. Read `_docs/knowledge/foundation.research.first-principles-prd.md` in full (checked by a
   session discipline). For a new package/crate, also read
   `_docs/knowledge/foundation.adr.repo-workspace-and-release#new-package-checklist`.
3. Write `_docs/prd/<ID>.md` with OKF frontmatter (`scope`, `type: prd`, `title` = H1, `tags`,
   `created_at`, `status: draft`), relative links, release impact (`patch` | `minor` | `breaking` |
   `none` + one-sentence reason), and goal / scope / contract / acceptance criteria / invariants /
   follow-ups. Identify the source and failure for each requirement. Bound guarantees to named
   inputs and outcomes. For complex routines, sketch the decisions in pseudocode. Wait for owner
   approval before code work. Keep `status: draft` until archive. Record `in-progress` in the body
   after approval.

## WORKTREE & BRANCH

- **One ticket = one worktree.** An umbrella ticket and its sub-items delivering one PR share one
  worktree, branch, PRD, and PR; independently mergeable tickets each get their own worktree,
  branch, and PR so multiple tickets run in parallel.
- Check `git worktree list` first and reuse any matching checkout for `<ID>` (including T3-managed
  worktrees).
- Otherwise, from an up-to-date `main` checkout, create a dedicated worktree outside the repo root
  (keeping `main` clean and avoiding untracked files inside `.claude/`):
  `git worktree add ../polydeukes-worktrees/<lowercase-id> -b feat/<lowercase-id> main`
- Verify the worktree's absolute path and branch before editing or delegating. Pass every worker its
  absolute worktree path, branch, and distinct owned files. Preserve existing changes and never
  reset another session's branch.
- Move the Plane item to `In Progress` (endpoints in `AGENTS.local.md`).

## WORK

Delegate execution inside the ticket's worktree: run `/tdd` through VALIDATE and its mandatory
`/post-task` block once. Parallel workers on the same ticket must own disjoint file sets. Any extra
knowledge doc written in this loop carries `ticket: <ID>` in frontmatter. Tick each acceptance
criterion only when a run proves it, naming that run on the same line.

## PR

Commit and open the Forgejo PR (`POST /repos/b95labs/polydeukes/pulls`, base `main`) using the
release-impact commit type (`patch` → `fix`, `minor` → `feat`, `breaking` → `<type>!`, `none` →
`docs`/`test`/`ci`/`build`/`chore`).

Dispatch independent read-only cross-model reviews to the **other two model families** per
`.claude/rules/model-tiers.md`, passing the PRD invariants and three review constraints:
1. Findings must name a code path or enumerated list (infinite-space samples remain hypotheses).
2. Findings must state the cost of the fix to an end user.
3. Reviewers are read-only and run built binaries only against external fixture trees.

Triage findings against the PRD; push accepted fixes after VALIDATE passes.

## MERGE & ARCHIVE

Wait for owner merge approval. Ensure the squash title carries the release-impact type, squash
merge, and pull `main` in the primary checkout.

At merge time:
1. Close the Forgejo issue with the PR and squash commit; close any linked GitHub `ISSUE-<n>`
   separately with its shipping version. Reconcile every AC box in the PRD and issue.
2. Move `_docs/prd/<ID>.md` to `_docs/knowledge/<scope>.prd.<name>.md`, remove the frontmatter
   `status` key and record `done`, merge date and PR number in the body. Register the entry in
   `_docs/knowledge/index.md`. Stage only this ticket’s files, verify the staged diff, commit and
   push `_docs`.
3. Move newly unblocked Plane items from `Backlog` to `Todo` and confirm this ticket is `Done`.
4. Clean up the ticket's worktree and branches from the primary `main` checkout:
   `git worktree remove <worktree-path>`, `git branch -d feat/<lowercase-id>`, delete the remote
   branch on Forgejo, and run `git fetch --prune origin && git worktree prune`. Never force-remove a
   worktree with uncommitted or untracked files — report what was kept and why.
5. Before reporting done, verify all four are gone: the worktree (`git worktree list`), the local
   branch (`git branch --list 'feat/<lowercase-id>'`), the remote branch
   (`git ls-remote --heads origin 'feat/<lowercase-id>'`), and `_docs/prd/<ID>.md`.
