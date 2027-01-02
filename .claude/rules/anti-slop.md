---
paths:
  - "packages/**"
  - "conformance/**"
  - "scripts/**"
---

# Review complexity against real failures

State the promised inputs and outcomes before reviewing a counterexample. Record cases outside that
scope as limits. Check public contracts and protection invariants before classifying a limit. A
second distinct failure of the same assumption calls for revisiting the decision or removing
redundant state. Get approval before narrowing a promised guarantee.

Remove obsolete branches first. Keep behavior-preserving cleanup separately reviewable and run
unchanged tests before changing behavior. Cite each remaining exception's failure and evidence.
Preserve fail-closed judgment, protected paths, policy locks and witness checks.

## Follow the production path

- Trace a judgment through the real wiring: host payload → adapter `translate.rs` → `check.rs`
  `read_input` → `dispatch` → telemetry row. A helper that is right alone but unreached proves
  nothing.
- Settle config, tools and session once per run in `check.rs`, then pass them typed (`Settled`,
  `Tools`, `Session`). Reuse `self_mod::Protected` and `review::policy_diff` instead of a second
  comparison.
- Keep path spelling in `core/path_text.rs`. A new spelling is a case for that module, not a branch
  at the call site.

## Keep one source of truth

- Parse untrusted input once at the boundary: `protocol::parse_input` for the IR, `diff::translate`
  for `--diff`, `load_config` for config text. Reject a malformed shape; never fold it into an empty
  default.
- Authoring keywords lower to `declare` in `core/surface.rs`. Do not give a keyword its own judging
  path.
- `schema/` owns the public shapes and the SDK types are generated from it. Regenerate them; never
  edit them by hand.
- Inside `pdks`, promote a helper shared by 3+ modules to `core/`. The three adapters are standalone
  crates that mirror helpers such as `paths.rs`: apply a fix to one in all three.

## Falsify the evidence

- Inspect existing cases first. Name the defect that would escape without each test. Exercise both
  ends of each contract axis, including empty or malformed inputs. For close calls, change one
  boundary or remove one branch and check which tests fail.
- Retire obsolete checks with their retired requirement. For duplicates cite the surviving test. Cut
  constructor echoes and mock self-checks. Keep distinct regressions and safety boundaries
  regardless of test counts. Reproduce races by controlling ordering instead of sleeping.
- Cover judgment in `conformance/covenant/`, host translation in `conformance/adapter/<host>/`, and
  schema agreement in `packages/pdks/tests/schema.rs`. Check static assets at build time where
  possible. Keep runtime validation at untrusted boundaries.
