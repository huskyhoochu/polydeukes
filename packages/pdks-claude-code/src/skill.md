---
name: discipline-draft
description: >-
  Turn a described problem into a registered discipline in polydeukes.config. Use when the user
  describes a recurring problem they want promised away ("I keep...", "stop X from happening", "we
  should never...", "how do I enforce Y"), or asks to rewrite or fix a discipline.
---

# discipline-draft

The grammar is in the docs bundled with the installed `pdks`, so it always matches the version that
judges. Read it there; do not write an entry from memory. Add `--lang ko` for Korean.

1. **Read.** Run `pdks docs discipline`. It has the authoring steps and every key each keyword
   accepts. For one keyword, run `pdks docs show configuration --section <id>` with
   `forbid-command`, `forbid-added`, `forbid-path`, `forbid-actor`, `forbid-edit`, `require-before`,
   `keep-lines`, `require-companion` or `match-json`. `pdks docs recipes` lists complete entries to
   copy.
2. **State one promise.** "X must not happen" or "before A, B must have happened". Split it if it
   needs more than one "unless". A path nobody may edit goes in `protectedPaths:` instead.
3. **Write the entry** in the root config's `disciplines:` list with your file editing tool, using
   one authoring keyword. Use `declare` only when no keyword can express the promise, and
   `draft: true` with a `why` when `declare` cannot either. Write the regular expressions yourself.
4. **Leave the level to the user.** Omit `enforce`, so a break is recorded and work continues. The
   user chooses `enforce: block`. Offer `locked: true` once the entry judges as intended: after
   that, only a person can change it.
5. **Prove it.** Run `pdks explain`, then trigger one harmless violation and one valid case. Look
   for the entry's `id` in `.polydeukes/roi.log` (or `telemetry.logPath`) as `advised` and `passed`.
   `skipped` is not a pass. Undo the violation. A draft records no row: check that `explain` lists
   it as `unpromoted` instead.
6. **Report** the entry, both rows or `unpromoted`, and what it cannot observe.
