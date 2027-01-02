# Polydeukes

Polydeukes is a development discipline framework for building alongside an AI coding partner —
deterministic covenants, local memory, and verification on one thin Rust core (`pdks`), distributed
as standalone executables, npm packages, Rust crates, and a Python SDK.

## Before 1.0

All installations are the owner's dogfooding environments. Maintain one current contract. Update the
source configurations and fixtures with it. Exclude compatibility branches, data backfills and
staged migrations for earlier releases from plans, implementation and review.

## How to think here

- **Intent over checklists.** Rules are pointers, not substitutes for reasoning. When a rule and the
  real goal conflict, surface the conflict instead of complying blindly.
- **Simplify before adding.** Prefer deleting or tightening over layering another patch. Keep one
  source of truth; do not repeat in prose what `pdks`, schemas, or the compiler already enforce.
- **Prove, do not assume.** Ground claims, verdicts, and completion checks in commands or tool
  output from this session. Separate proven facts from guesses.
- **Read additive machine-local context.** If `AGENTS.local.md` exists, read it for this machine's
  Forgejo, release, and Plane endpoints; it never overrides shared repo instructions.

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
5. **Self-dogfooding:** Session hooks run the pinned Rust binaries in `.polydeukes/bin/`. Protected
   paths (`polydeukes.config.yaml` + `protectedPaths` + session transcript) block unasked; open them
   only via the owner's witness valve or terminal.

## Reference knowledge (`pdks-memory show <id>`)

Load only what your task touches — do not preload everything:

| Topic                                                                                   | Memory ID                                                              |
| --------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| Workspace layout, SDKs, `pdks-memory`, release/new-package checklist, hook recovery     | `_docs/knowledge/foundation.adr.repo-workspace-and-release`            |
| Declaration grammar, extract steps, config/schema traps, IR/evidence, judging axes      | `_docs/knowledge/covenant.adr.declaration-and-judgment-reference`      |
| Rust toolchain, `.cargo/config.toml` lints, process contract (`0/2/3`, no stdout/panic) | `_docs/knowledge/foundation.adr.rust-conventions-and-process-contract` |
| Domain vocabulary, telemetry verdicts, Korean canon & verb table                        | `_docs/knowledge/foundation.adr.korean-canon-and-vocabulary`           |
| Past decisions, measurements, archived PRDs                                             | `./target/release/pdks-memory search <words>`                          |

## Rules & workflows

- **Rules (`.claude/rules/`):** `coding-invariants.md` (`packages/**`), `anti-slop.md` (removing
  redundant paths and tests), `docs-and-process.md` (`_docs/**`, `docs/**`, `**/*.md`),
  `model-tiers.md` (roles, authority, cross-model PR review), `polydeukes.md` (bundled docs lookup).
- **Workflows (`.claude/skills/`):** `/ticket <ID>` (roadmap or `ISSUE-<n>` loop), `/tdd` (RED →
  AUDIT → GREEN → REVIEW → VALIDATE), `/post-task` (pre-PR / chore closing checks),
  `/discipline-draft` (problem → registered discipline).
- **Trackers:** Open work and milestone Exit Criteria live in Forgejo (`b95labs/polydeukes`) and
  Plane (`POLY`).
