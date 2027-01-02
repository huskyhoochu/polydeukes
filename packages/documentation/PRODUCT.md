# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

The primary user delegates implementation to AI and still wants their choices reflected in the code.
They care about details like file names and about boundaries like which package may import another
package's internals. They want those decisions to survive the next session.

Secondary audiences have lower priority:

- A maintainer making a development practice checkable for contributors and CI.
- Someone comparing Polydeukes with linters, commit hooks or agent permissions.
- An existing user resolving an unexpected block or upgrading an installation.

## Product Purpose

Polydeukes helps developers keep a quality floor for AI-written code. A developer turns a practice
learned through experience into a check on an observable action. Show which convention or boundary
the check preserves, how it can fail and what the agent can still do. Passing the check says nothing
about the overall quality of the design.

Success for the site is a visitor copying one discipline, pasting it into their configuration, and
seeing its first judgment.

## Positioning

Polydeukes judges an agent's command or edit before it runs. Its distinguishing capability is
combining that judgment with observed session history and the identity of the acting subagent.
Session evidence includes documents read, tools called, and, on Claude Code, the human's turns.

Judgment depends on the evidence supplied by the host. The documentation must distinguish what each
host can observe from what a discipline can compare.

## Operating Context

The documentation site is https://polydeukes.dev. Developers use it alongside their editor, agent
session, terminal, project configuration, and CI.

Polydeukes ships the native Rust executable `pdks`, the judge. Optional executables are
`pdks-claude-code`, `pdks-codex`, `pdks-antigravity`, and `pdks-memory`. TypeScript, Rust, and
Python SDKs invoke the judge from programs.

Homebrew is the recommended installation route, as confirmed by the owner on 2026-11-10. Other
routes are crates.io, npm/pnpm, and PyPI. Prebuilt executables support macOS arm64, Linux x64, Linux
arm64, Windows x64, and Windows arm64. Homebrew covers macOS arm64 and Linux only.

The documentation body comes from Markdown under `docs/` and `docs/catalog.json`, through
`packages/documentation/scripts/sync-docs.mjs`. The same Markdown is compiled into the executable
for `pdks docs`. Installed documentation describes that executable's build; the site may describe a
newer release. The landing routes `/` and `/ko/` render one shared Astro component,
`src/components/Landing.astro`, with English and Korean copy respectively.

## Capabilities and Constraints

The session surface judges one agent call before it runs through a host hook. The change-set surface
uses `pdks covenant check --diff` to judge a unified diff at commit time, in CI, or on demand.
Session calls and diffs supply different evidence.

A declared discipline is one configuration entry, expressible in YAML, using a closed grammar.
Extraction works with text, lines, JSON, and regular expressions. It has no syntax-tree extraction.

A broken discipline is recorded as `advised` by default and work proceeds. `enforce: block` is
opt-in per entry. Diff checks also need `--enforce block` to stop on a blocking entry. Built-in
covenants protecting configuration, protected paths, and transcripts can block session calls
independently of an entry's enforcement setting.

In a supported human session, a configured witness token can open a block. Codex carries no human
utterances. Disciplines that read human instructions record `skipped` there, and a blocked Codex
call cannot be witnessed open.

Telemetry uses `passed`, `blocked`, `witnessed`, `advised`, `skipped`, and `unattributed`.
`unattributed` is a baseline comparison finding, not a verdict emitted by the judge. `skipped` does
not establish that a discipline passed.

Adapters judge calls delivered by the host, not every write made by child processes. Calls can
proceed if the adapter or judge cannot start. Actual telemetry establishes whether a call reached
judgment; a hook's active status alone does not.

The documentation body remains plain Markdown usable through `pdks docs` in a terminal. Site tabs,
buttons, and badges are presentation layered over document sections and must never be the only
carrier of content. Reorganising the site means reorganising the Markdown documents under `docs/`
themselves and keeping the catalog consistent.

## Brand Commitments

Prefer concrete examples with tools developers recognize, such as Git and TypeScript. Describe the
practice directly when a niche product name would need its own explanation. Keep exact names in
supported integrations, commands, file paths and reproduced output.

Every verdict, number, and command output shown must be a real value the repository can reproduce.
Examples, testimonials, customer logos, and benchmarks must not be invented. Measurements retain
their source, date, scope, and conditions.

English and Korean are equal. Every screen must have the same structure and content in both
languages, and Korean typography receives the same care as English typography.

Keep the large Gemini star chart in the first viewport on desktop and mobile. The chart uses real
star positions and a shared projection for the Milky Way and surrounding catalogue stars. Lead with
a concrete mistake and let visitors select cases directly on the chart. Keep the 32 × 32 plate grid
faint and on by default. Reserve the single blue accent for installation. Distinguish verdicts with
text and exit codes. Shared tokens live in `src/styles/tokens.css`. Latin headings and the wordmark
use STIX Two Text 600, body text Atkinson Hyperlegible Next, code Atkinson Hyperlegible Mono, and
Korean Wanted Sans. Twin profiles appear only in headers and the favicon.

## Evidence on Hand

As checked on 2026-11-10, the repository's root configuration contains 27 discipline entries, each
with a stated reason. The project uses its own disciplines in daily development.

The local `.polydeukes/roi.log` contains real verdict rows. `conformance/` contains fixtures
exercised against the real judge by the repository's fixture runners and tests.

The landing page reads judgment cases from `conformance/covenant/recipes/` at build time, including
their expected output and exit codes.

The landing page reads installation commands from `docs/how-to/install.md` at build time. The
repository provides no testimonials, customer logos, or third-party Polydeukes benchmarks.

## Product Principles

- Start with the user's specific recurring mistake and support reaching one observed judgment.
- Make every claim traceable to reproducible evidence and state the limits of that evidence.
- Separate judgment from enforcement so developers can observe advice before choosing to block.
- Keep missing observations distinct from successful checks, including differences between hosts.
- Maintain one documentation source across the website and terminal, with equal English and Korean
  content.

## Accessibility & Inclusion

Copy controls must work from the keyboard. English and Korean are first-class languages with
equivalent content and functionality.

The owner has not set a product-specific accessibility standard. A formal standard is undecided.
