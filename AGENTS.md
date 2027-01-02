# Polydeukes

Polydeukes is a development discipline framework for building alongside an AI coding partner —
deterministic covenants, local memory, and verification on one thin Rust core (`pdks`), distributed
as standalone executables, npm packages, Rust crates, and a Python SDK.

## Compatibility

From v1.0.0, follow the [compatibility policy](docs/reference/compatibility.md). Reserve breaking
changes to guaranteed surfaces for major releases. Mark a guaranteed item as deprecated in at least
one minor release before removing it and keep it working until the major release that removes it.

## How to work

- Start with the user's goal and latest corrections. Check relevant decisions in memory. Surface
  conflicts and separate verified behavior, assumptions and open questions.
- For each requirement identify its source and what fails without it. Try removing a step or
  deriving a value before adding a branch, setting or stored state.
- **Conceptual integrity comes first.** Give the same operation one interface and one meaning. Route
  special cases through it. Keep distinct host contracts explicit.
- **The main session orchestrates every user request.** Delegate execution (research,
  implementation, tests, doc edits, and reviews) to agents by default; the main session coordinates
  assignments, verifies returned evidence, manages git and tracker state, and reports back to the
  user. See `.claude/rules/model-tiers.md`.
- **One ticket = one worktree.** Reserve the `main` checkout for orchestration. Follow
  `.claude/skills/ticket/SKILL.md` for roadmap and `ISSUE-*` work: reuse any matching checkout from
  `git worktree list` (including T3-managed worktrees), pass each worker its absolute worktree path,
  branch, and distinct owned files, preserve existing changes (never reset another session's
  branch), and consider a ticket done only when its merged worktree and local/remote branches are
  removed and its PRD is archived.
- Before adding instructions, check existing tests, disciplines and memory. Retire obsolete
  guidance.
- Prove the smallest complete path with a legitimate action and the failure it must prevent. Report
  the scope actually checked and what would change your conclusion.
- Read `AGENTS.local.md` when present for local Forgejo, release and Plane details. Shared
  instructions take precedence.

## Core invariants

1. **Binding vocabulary:** Use `covenant`, `discipline`, `memory`, `witness`. Never use `guard`,
   `harness`, `kb`, `waive`/`waiver`, or user-facing `rule` (narrow exceptions live in
   `foundation.adr.korean-canon-and-vocabulary`).
2. **Languages:** Public docs under `docs/` are bilingual (`*.md` + `*.ko.md`) and move together.
   Internal docs under `_docs/` are Korean-only. `AGENTS.md` and `AGENTS.local.md` have no Korean
   mirror.
3. **Canonical commands:**
   - Lint/format: `pnpm check`
   - Typecheck: `pnpm -r --if-present typecheck`
   - Build & test workspace: `cargo build -p pdks && pnpm test` (Rust crates:
     `cargo test -p <crate>`)
   - Pre-commit judge refresh: `cargo build --release -p pdks` (lefthook runs `target/release/pdks`)
   - Bundled user docs: `cargo run -q -p pdks -- docs <topic>`
4. **Knowledge store (`_docs/`):** Write knowledge as OKF markdown under `_docs/knowledge/` (its own
   git repo). Read it through `./target/release/pdks-memory` (`cargo build --release -p pdks-memory`
   once per session) — `search <words>`, `show <id>`, `obligations <ticket>`. Open `_docs/` files
   directly only to edit them.
5. **Self-dogfooding:** Session hooks run the pinned Rust binaries in `.polydeukes/bin/`.
   `protectedPaths`, the session transcript, and `locked: true` items in `polydeukes.config.yaml`
   (`policy-lock`) block unasked; open them only via the owner's witness valve or terminal. Adding
   or editing unlocked disciplines in `polydeukes.config.yaml` via file tools is allowed (shell
   commands touching the config file still block via `shell-mod`).

## Reference knowledge (`pdks-memory show <id>`)

Load only what your task touches — do not preload everything:

| Topic                                                                                   | Memory ID                                                              |
| --------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| Workspace layout, SDKs, `pdks-memory`, release/new-package checklist, hook recovery     | `_docs/knowledge/foundation.adr.repo-workspace-and-release`            |
| Declaration grammar, extract steps, config/schema traps, IR/evidence, judging axes      | `_docs/knowledge/covenant.adr.declaration-and-judgment-reference`      |
| Rust toolchain, `.cargo/config.toml` lints, process contract (`0/2/3`, no stdout/panic) | `_docs/knowledge/foundation.adr.rust-conventions-and-process-contract` |
| Domain vocabulary, telemetry verdicts, Korean canon & verb table                        | `_docs/knowledge/foundation.adr.korean-canon-and-vocabulary`           |
| Past decisions, measurements, archived PRDs                                             | `./target/release/pdks-memory search <words>`                          |

## Load by task

Read the matching files before work or delegation. Paths below are relative to `.claude/`.

- Code, fixtures and scripts: `rules/anti-slop.md` for simplification and test value. For packages
  and conformance also read `rules/coding-invariants.md`.
- Markdown: `rules/docs-and-process.md`. Project configuration and agent instructions:
  `rules/polydeukes.md`. Authority, delegation and PR reviews: `rules/model-tiers.md`.
- Use `skills/<name>/SKILL.md` for `ticket` (Forgejo and Plane), `tdd` (implementation or test
  audit), `post-task` (closing checks) and `discipline-draft` (authoring).
