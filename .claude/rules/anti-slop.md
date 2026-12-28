---
paths:
  - "packages/**"
  - "conformance/**"
  - "scripts/**"
---

# Review complexity against real failures

For every feature, review the existing path for branches, settings and state the change makes
redundant. Remove them before adding another special case. In review, name what was removed and what
would break without any remaining exception. Cite the location and verification. Preserve the
fail-closed, protected-path, `policy-lock` and witness safeguards.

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

- Inspect affected existing tests and `conformance/` fixtures before adding cases. Adapt them to the
  current requirement; merge or delete obsolete cases, duplicate assertions, constructor echoes and
  mock self-checks. Cite the retired requirement for obsolete coverage and the surviving test for
  duplicate protection. Preserve distinct regressions, boundary cases and the safeguards above;
  test-count quotas never justify adding or deleting a test.
- Add a case only for a distinct failure the retained tests do not catch, and name that defect.
  Cover judge behavior once in `conformance/covenant/`, host payload translation in
  `conformance/adapter/<host>/`, and schema agreement in `packages/pdks/tests/schema.rs`.
