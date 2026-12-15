---
name: post-task
description: >-
  Pre-PR closing checks for any completed work session: public-symbol comments, docs-drift check,
  dev-log self-question, public-language promotion, and release-impact classification. Invoke after
  TDD VALIDATE before creating a PR, or standalone before committing substantial chores to main.
  Triggers on 'post-task', '작업 마무리 점검', 'PR 내기 전에 점검'.
user_invocable: true
argument: "(none — operates on the current session's uncommitted changes)"
---

# Post-task checks

Run these five checks grounded in this session's tool output, then emit the mandatory block. Only
the user's literal `skip post-task` in their most recent message exempts a run.

1. **Public-symbol comments:** Review changed exported Rust/TypeScript symbols against
   `.claude/rules/coding-invariants.md` (no `_docs/` links, no ticket/process jargon, delete
   redundant comments). Record files checked or `"no exported symbols changed"`.
2. **Docs drift:** Check whether this change made `AGENTS.md`, `.claude/rules/*.md`, `README.md` /
   `README.ko.md`, or affected package READMEs stale. Fix drift directly (keep bilingual pairs in
   sync) or record `"no drift"` with checked files.
3. **Dev-log self-question:** Ask: ① did something look like X but turn out to be Y? ② did we pivot
   approaches? ③ did a measurement contradict a doc? If yes, write
   `_docs/knowledge/<scope>.dev-log.<name>.md` (OKF frontmatter, `ticket: <ID>` only inside
   `/ticket`), register it in `_docs/knowledge/index.md`, and when running standalone commit & push
   `_docs` (`git -C _docs add -A && git -C _docs commit && git -C _docs push`). Otherwise record
   `"none"`.
4. **Public-language promotion:** Did this session settle a shipped decision worth adding to
   `docs/why-polydeukes.md` (+ `.ko.md`)? If yes and already true on `main`, update both files in
   present tense; if waiting on an unmerged ticket, park it in the PRD/dev-log, never in public
   docs. Otherwise record `"none"`.
5. **Release impact (`/ticket` only):** Compare the approved PRD's release impact against the actual
   diff (`patch` → `fix`, `minor` → `feat`, `breaking` → `<type>!`, `none` → non-release type).
   Never use `feat` merely because a ticket ID exists. Outside a ticket, record `"not a ticket"`.

## Mandatory output block

```text
### Post-task
- Comments: <files checked | "no exported symbols changed">
- Docs drift: <stale text + fix | "no drift" (checked: <files>)>
- Dev-log: <_docs/knowledge/<file>.md — one-line conclusion | "none">
- Public docs: <section/sentence added | "none">
- Release impact: <patch → fix | minor → feat | breaking → <type>! | none → <type> | "not a ticket">
```
