# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0](https://github.com/huskyhoochu/polydeukes/compare/v0.34.0...v1.0.0) (2027-01-02)

### First stable release

Polydeukes 1.0 keeps the behavior of 0.34.0 and establishes a stable public contract.
The [compatibility policy](https://github.com/huskyhoochu/polydeukes/blob/v1.0.0/docs/reference/compatibility.md)
covers configuration, declarations, CLI and process behavior, SDKs, and telemetry.

* Define disciplines in one project configuration for coding sessions, Git hooks, and CI. The [host support table](https://github.com/huskyhoochu/polydeukes/blob/v1.0.0/docs/reference/host-support.md) lists the evidence each adapter can supply.
* Search local Markdown records of project decisions with `pdks-memory`.
* Call the judge and search memory from TypeScript, Rust, or Python.

### Supported hosts and prebuilt binaries

| System | Architectures | Host adapters |
| --- | --- | --- |
| macOS | arm64 | Claude Code, Codex CLI, Antigravity |
| Linux | x64, arm64 | Claude Code, Codex CLI, Antigravity |
| Windows | x64, arm64 | Claude Code, Codex CLI, Antigravity |

## [0.34.0](https://github.com/huskyhoochu/polydeukes/compare/v0.33.0...v0.34.0) (2027-01-02)


### Features

* **memory:** incorporate inflections, filenames, and document context into English search and speed it up 4x (MEMORY-24) ([#524](https://github.com/huskyhoochu/polydeukes/issues/524)) ([aa7b2b9](https://github.com/huskyhoochu/polydeukes/commit/aa7b2b9f9fa47deb1ed873d463102cb9d94e271d))


### Bug Fixes

* **memory:** prevent repeated letters inside a word from outranking actual word matches (MEMORY-24) ([#526](https://github.com/huskyhoochu/polydeukes/issues/526)) ([356f5e5](https://github.com/huskyhoochu/polydeukes/commit/356f5e5eaaeb39730caf3c7db32e61dc0ad0bf5c))

## [0.33.0](https://github.com/huskyhoochu/polydeukes/compare/v0.32.6...v0.33.0) (2027-01-02)


### ⚠ BREAKING CHANGES

* **core:** unify the discipline list and call evidence (CORE-10) ([#521](https://github.com/huskyhoochu/polydeukes/issues/521))

### Features

* **core:** unify the discipline list and call evidence (CORE-10) ([#521](https://github.com/huskyhoochu/polydeukes/issues/521)) ([6d9a036](https://github.com/huskyhoochu/polydeukes/commit/6d9a036dab6f19777bcbc3a5e58c297eb461b4f1))
* **site:** animate cases and sky depth, add canonical metadata and Astro checks ([3c1dd95](https://github.com/huskyhoochu/polydeukes/commit/3c1dd953af89d0feddaa1564f1a807f1e638e356))
* **site:** pair both case pickers with a sliding pill and numbered star markers ([7c6540a](https://github.com/huskyhoochu/polydeukes/commit/7c6540a9091976653160a285257c126d10e9f0f5))
* **site:** shade the projected Milky Way and unify link feedback ([b19191d](https://github.com/huskyhoochu/polydeukes/commit/b19191d230ea577655200610606c3d2cadb56f94))


### Bug Fixes

* inherit landing navigation typography for the language switch ([77da94f](https://github.com/huskyhoochu/polydeukes/commit/77da94fe12e1241a0c6ae8f460cb484c6366fc4f))
* open external website links in a new tab while keeping local navigation in place ([e511f20](https://github.com/huskyhoochu/polydeukes/commit/e511f203891ded20e5d7c12be02d8f594b64f37f))
* **site:** flatten case selectors and keep host metadata out of the footer ([b4eb38e](https://github.com/huskyhoochu/polydeukes/commit/b4eb38e82addac7daf2d2f4b1b1ed84fbd7b77b5))
* **site:** include the documented Homebrew command in both Markdown landings ([9689016](https://github.com/huskyhoochu/polydeukes/commit/96890162088cd82d268d51efc68dd8810afcb7e3))
* **site:** link translations directly and localize social previews ([8726485](https://github.com/huskyhoochu/polydeukes/commit/87264855500f3c799e28f93115653d5e4dbdf85d))
* **site:** preserve the scroll timeline in compressed CSS and highlight edited lines ([2d1ada2](https://github.com/huskyhoochu/polydeukes/commit/2d1ada2db7e0544dd1d82f4495235a8a1e07759f))
* **site:** size stacked mobile examples to the selected discipline ([118ea18](https://github.com/huskyhoochu/polydeukes/commit/118ea18c6bd6faa86c5e37c81c613aea75390f3b))

## [0.32.6](https://github.com/huskyhoochu/polydeukes/compare/v0.32.5...v0.32.6) (2027-01-02)


### Bug Fixes

* **adapters:** keep the 10-second limit when the judge does not read its input ([#511](https://github.com/huskyhoochu/polydeukes/issues/511)) ([9dbce92](https://github.com/huskyhoochu/polydeukes/commit/9dbce92f7e6b45c7d6132c1d1e80eb4e69f738ee))
* **pdks:** compare a path glued to option letters with the protected paths ([#513](https://github.com/huskyhoochu/polydeukes/issues/513)) ([15b20e1](https://github.com/huskyhoochu/polydeukes/commit/15b20e1186ea2338d758fd3ba773fe535c3ba368))
* **pdks:** name the path outside the project that blocks a shell command ([#514](https://github.com/huskyhoochu/polydeukes/issues/514)) ([0f891e1](https://github.com/huskyhoochu/polydeukes/commit/0f891e16bfceb02b94256f88877a8de08571f9c1))
* **pdks:** record a command that names an unknown path beside a known write ([#512](https://github.com/huskyhoochu/polydeukes/issues/512)) ([45578f0](https://github.com/huskyhoochu/polydeukes/commit/45578f00aa2d1e1105be71245890604b925a138d))
* **pdks:** refuse a diff that names a changed file without a header ([#510](https://github.com/huskyhoochu/polydeukes/issues/510)) ([2834c8e](https://github.com/huskyhoochu/polydeukes/commit/2834c8e55f341ec59e0a4f9a89491c22070166a8))

## [0.32.5](https://github.com/huskyhoochu/polydeukes/compare/v0.32.4...v0.32.5) (2027-01-02)


### Bug Fixes

* **pdks:** judge a brace list as the words the shell makes of it ([#508](https://github.com/huskyhoochu/polydeukes/issues/508)) ([e70524b](https://github.com/huskyhoochu/polydeukes/commit/e70524b80ef98386d4ccb4435dc195f2c51d671b)), closes [#500](https://github.com/huskyhoochu/polydeukes/issues/500)
* **pdks:** pass an edit by the actor forbid.edit allows ([#506](https://github.com/huskyhoochu/polydeukes/issues/506)) ([23be8c4](https://github.com/huskyhoochu/polydeukes/commit/23be8c4c3a92f196103a98b7f4304fb6968c715a)), closes [#483](https://github.com/huskyhoochu/polydeukes/issues/483)

## [0.32.4](https://github.com/huskyhoochu/polydeukes/compare/v0.32.3...v0.32.4) (2026-12-28)


### Bug Fixes

* **pdks:** expect the session record by its real path on macOS too ([#502](https://github.com/huskyhoochu/polydeukes/issues/502)) ([80b59bc](https://github.com/huskyhoochu/polydeukes/commit/80b59bcab1b11671d8321c72c59b04a56f2e6877))

## [0.32.3](https://github.com/huskyhoochu/polydeukes/compare/v0.32.2...v0.32.3) (2026-12-28)


### Bug Fixes

* **pdks:** block shell commands that reach a protected path via a link ([#497](https://github.com/huskyhoochu/polydeukes/issues/497)) ([24afd27](https://github.com/huskyhoochu/polydeukes/commit/24afd279efc28d72c6611782434366dbbd839d2a))
* **pdks:** block shell globs that may expand to a protected path ([#501](https://github.com/huskyhoochu/polydeukes/issues/501)) ([623e7ac](https://github.com/huskyhoochu/polydeukes/commit/623e7ac9e232e8ebf590f4dfe21e2ec718b78535))

## [0.32.2](https://github.com/huskyhoochu/polydeukes/compare/v0.32.1...v0.32.2) (2026-12-28)


### Bug Fixes

* **codex:** declare the shared test module on macOS too ([#493](https://github.com/huskyhoochu/polydeukes/issues/493)) ([aa3951e](https://github.com/huskyhoochu/polydeukes/commit/aa3951ec91be55d7df1aaae1af259a5f2e81eeab))

## [0.32.1](https://github.com/huskyhoochu/polydeukes/compare/v0.32.0...v0.32.1) (2026-12-28)


### Bug Fixes

* **pdks:** block file tools that reach a protected path through a link (COVENANT-36) ([#491](https://github.com/huskyhoochu/polydeukes/issues/491)) ([32c9bbb](https://github.com/huskyhoochu/polydeukes/commit/32c9bbb0d3dcc3e864ef01987c08952b6aedbf91)), closes [#465](https://github.com/huskyhoochu/polydeukes/issues/465)

## [0.32.0](https://github.com/huskyhoochu/polydeukes/compare/v0.31.0...v0.32.0) (2026-12-27)


### Features

* **pdks:** document every discipline keyword and install the authoring skill on every host (DOCS-59) ([#482](https://github.com/huskyhoochu/polydeukes/issues/482)) ([800c8bb](https://github.com/huskyhoochu/polydeukes/commit/800c8bbd84e01fe2bb87e35e12f14ab90672bb21))


### Bug Fixes

* **pdks:** skip instead of pass when a rename hides the old text (COVENANT-38) ([#476](https://github.com/huskyhoochu/polydeukes/issues/476)) ([8b34175](https://github.com/huskyhoochu/polydeukes/commit/8b34175e9fc22185caa507ac3125dd803d0b9cd5))

## [0.31.0](https://github.com/huskyhoochu/polydeukes/compare/v0.30.0...v0.31.0) (2026-12-27)


### Features

* **pdks:** say when the run lowers enforce: block to advice (CLI-12) ([#473](https://github.com/huskyhoochu/polydeukes/issues/473)) ([c7802d7](https://github.com/huskyhoochu/polydeukes/commit/c7802d7d724710bf49301bfa3bc53770ae3941e5))
* **pdks:** suggest the other language on empty docs search and list topics by --lang ([#472](https://github.com/huskyhoochu/polydeukes/issues/472)) ([c4a5e0d](https://github.com/huskyhoochu/polydeukes/commit/c4a5e0dcad6a8f684788dc96952783309ff16543))


### Bug Fixes

* **conformance:** expect JSON-escaped Windows paths in adapter stdout ([#474](https://github.com/huskyhoochu/polydeukes/issues/474)) ([a3addae](https://github.com/huskyhoochu/polydeukes/commit/a3addae71a77dcdaf58721f9cba7fb3763fc157d))

## [0.30.0](https://github.com/huskyhoochu/polydeukes/compare/v0.29.0...v0.30.0) (2026-12-27)


### ⚠ BREAKING CHANGES

* **pdks:** lock single disciplines and policy blocks instead of the whole config ([#458](https://github.com/huskyhoochu/polydeukes/issues/458))

### Features

* **docs:** reorganize the documentation into five chapters and two tracks ([#454](https://github.com/huskyhoochu/polydeukes/issues/454)) ([cfe8cda](https://github.com/huskyhoochu/polydeukes/commit/cfe8cdae9b0d1d8a058f8ca98d896c3b5fd40d3d))
* **pdks:** compile five human surface keywords and route disciplines by evidence ([#456](https://github.com/huskyhoochu/polydeukes/issues/456)) ([2a1da61](https://github.com/huskyhoochu/polydeukes/commit/2a1da61c890075c22ee477daf90f968979259a0f))
* **pdks:** lock single disciplines and policy blocks instead of the whole config ([#458](https://github.com/huskyhoochu/polydeukes/issues/458)) ([68f1a53](https://github.com/huskyhoochu/polydeukes/commit/68f1a537ee1618be9890552eefd6caef5dbfb3d2))
* **pdks:** show lock status in init and explain and cover the surface in the schema ([#461](https://github.com/huskyhoochu/polydeukes/issues/461)) ([6feffa4](https://github.com/huskyhoochu/polydeukes/commit/6feffa45fd369cda7d18e4bb4536714fb6700ae6))


### Bug Fixes

* **docs:** mark the current track from the catalog and compact search ([#457](https://github.com/huskyhoochu/polydeukes/issues/457)) ([901fc36](https://github.com/huskyhoochu/polydeukes/commit/901fc361247dbe10c612958a8410cf29b12b6420))
* **pdks:** resolve cwd and links when self-mod judges an unproven call ([#462](https://github.com/huskyhoochu/polydeukes/issues/462)) ([8a83009](https://github.com/huskyhoochu/polydeukes/commit/8a8300971d00d444144eed274392c4ec926216ac))

## [0.29.0](https://github.com/huskyhoochu/polydeukes/compare/v0.28.2...v0.29.0) (2026-12-27)


### Features

* **antigravity:** add pdks-antigravity host adapter and conformance fixtures ([#440](https://github.com/huskyhoochu/polydeukes/issues/440)) ([3543917](https://github.com/huskyhoochu/polydeukes/commit/35439172c393fcffe010a949484eb6d00a1b30b9))
* **cli:** show advisory tracking coverage alongside follow-up pass rate in pdks gain ([#432](https://github.com/huskyhoochu/polydeukes/issues/432)) ([3224e84](https://github.com/huskyhoochu/polydeukes/commit/3224e849edd2a13b41f119450fa1eb37c85c5183))
* **cli:** show per-discipline host support and measured versions in pdks explain ([#441](https://github.com/huskyhoochu/polydeukes/issues/441)) ([c6bd838](https://github.com/huskyhoochu/polydeukes/commit/c6bd8382b52548e66d882d6cf8d1147397ca510b))
* **core:** freeze v1.0 public contract and add SemVer compatibility policy ([#442](https://github.com/huskyhoochu/polydeukes/issues/442)) ([9d2d4e6](https://github.com/huskyhoochu/polydeukes/commit/9d2d4e66a4c88dc9b7baa85f7abb86fcde72ede3))
* **covenant:** mark session breaks caused by a call with no success record ([#435](https://github.com/huskyhoochu/polydeukes/issues/435)) ([697c6ac](https://github.com/huskyhoochu/polydeukes/commit/697c6ac67a8bf7d39301be47835dd2e3a57d505c)), closes [#408](https://github.com/huskyhoochu/polydeukes/issues/408)
* **release:** register pdks-antigravity in publish pipeline (4 routes + crates.io) ([#445](https://github.com/huskyhoochu/polydeukes/issues/445)) ([1ec6b1d](https://github.com/huskyhoochu/polydeukes/commit/1ec6b1d694d78f2f02263c9137d789cb6a76b75c))
* **windows:** support Windows x64 and arm64 builds, tests, and packaging (RUST-07h) ([#446](https://github.com/huskyhoochu/polydeukes/issues/446)) ([5523a93](https://github.com/huskyhoochu/polydeukes/commit/5523a93343c7e70d3da2feda12fc2033a8d72753))

## [0.28.2](https://github.com/huskyhoochu/polydeukes/compare/v0.28.1...v0.28.2) (2026-12-15)


### Bug Fixes

* **codex:** skip non-UTF-8 filename creation on macOS APFS in hook test ([#430](https://github.com/huskyhoochu/polydeukes/issues/430)) ([cc17ff8](https://github.com/huskyhoochu/polydeukes/commit/cc17ff82d5d5041a028bf6dd34805d6278079d66))

## [0.28.1](https://github.com/huskyhoochu/polydeukes/compare/v0.28.0...v0.28.1) (2026-12-15)


### Bug Fixes

* **covenant:** resolve symlinked root ancestors when matching delegated paths ([#428](https://github.com/huskyhoochu/polydeukes/issues/428)) ([c49ea4e](https://github.com/huskyhoochu/polydeukes/commit/c49ea4e594c672e5ee1c3aa4828761e0a9a12ba4))

## [0.28.0](https://github.com/huskyhoochu/polydeukes/compare/v0.27.0...v0.28.0) (2026-12-15)


### Features

* **cli:** compare staged and working-tree disciplines with local cases ([#421](https://github.com/huskyhoochu/polydeukes/issues/421)) ([b70048c](https://github.com/huskyhoochu/polydeukes/commit/b70048cbd141ec5e3b0f61a13e9f92d384c6fa6a))
* **config:** load delegated disciplines under protected project policy ([#419](https://github.com/huskyhoochu/polydeukes/issues/419)) ([bac345b](https://github.com/huskyhoochu/polydeukes/commit/bac345be80437e8f9d9b6ad5c25aae48d9d108af))
* **config:** review delegated changes and validate staged policy ([#420](https://github.com/huskyhoochu/polydeukes/issues/420)) ([0dfb9bf](https://github.com/huskyhoochu/polydeukes/commit/0dfb9bfce9b054371708cee5c88cc3306b3f2ffe))
* **covenant:** normalize session tool calls into host-neutral action fields ([#401](https://github.com/huskyhoochu/polydeukes/issues/401)) ([57a4c9d](https://github.com/huskyhoochu/polydeukes/commit/57a4c9db6e49a3cd92e22726a3d34725f034b8e9))
* **covenant:** test a declaration against local edit cases ([#416](https://github.com/huskyhoochu/polydeukes/issues/416)) ([dbb8ba5](https://github.com/huskyhoochu/polydeukes/commit/dbb8ba5bbc8dcfdef1665e5e9469558ddab3dd5c))


### Bug Fixes

* **init:** align the TODO starter discipline with the quick start ([#417](https://github.com/huskyhoochu/polydeukes/issues/417)) ([f297620](https://github.com/huskyhoochu/polydeukes/commit/f297620b5ae401f9f50c02543eeef8efc5e9da05))

## [0.27.0](https://github.com/huskyhoochu/polydeukes/compare/v0.26.0...v0.27.0) (2026-12-01)


### Features

* **pdks-claude-code:** deliver advised reasons via PreToolUse additionalContext ([#396](https://github.com/huskyhoochu/polydeukes/issues/396)) ([2be35ac](https://github.com/huskyhoochu/polydeukes/commit/2be35acc377fca7fd685d2f1b74d2ed528d43a53))
* **pdks-codex:** record apply_patch call success from PostToolUse tool_response ([#391](https://github.com/huskyhoochu/polydeukes/issues/391)) ([9b90125](https://github.com/huskyhoochu/polydeukes/commit/9b90125b8c8a28e3f27b1131baf40c9c2f3cf146))
* **pdks:** add a recipes topic to pdks docs and group the docs by task ([#373](https://github.com/huskyhoochu/polydeukes/issues/373)) ([c2fad6f](https://github.com/huskyhoochu/polydeukes/commit/c2fad6f4e960a82581d45c29b4ea9e5e99e9b27b))
* **pdks:** add read-only pdks gain telemetry summary command ([#397](https://github.com/huskyhoochu/polydeukes/issues/397)) ([5179ea2](https://github.com/huskyhoochu/polydeukes/commit/5179ea2894d6746eaaab434b5242a8e4f4fdab0f))


### Bug Fixes

* **covenant:** drain adapter stderr before exit and use HashSet in subset ([#399](https://github.com/huskyhoochu/polydeukes/issues/399)) ([e163e66](https://github.com/huskyhoochu/polydeukes/commit/e163e661ea05a4ef5b7e8a55c1097bc146df416d))
* **pdks-codex:** remove subagent evidence files on SessionEnd ([#398](https://github.com/huskyhoochu/polydeukes/issues/398)) ([056b76e](https://github.com/huskyhoochu/polydeukes/commit/056b76eee7330977276ba94b1921abbc89338423))
* **pdks:** drop the commit wording from the advisory summary line ([#362](https://github.com/huskyhoochu/polydeukes/issues/362)) ([9ed7363](https://github.com/huskyhoochu/polydeukes/commit/9ed73638b4fd8f67f3de92f2e2a21124cc3f9646))

## [0.26.0](https://github.com/huskyhoochu/polydeukes/compare/v0.25.0...v0.26.0) (2026-11-10)


### ⚠ BREAKING CHANGES

* **config:** the `changeSetDisciplines` key is refused at load as an unknown key, in the config and in a config layer. Move its entries under `disciplines` unchanged.

### Features

* **config:** place every result-verifying discipline in disciplines ([#348](https://github.com/huskyhoochu/polydeukes/issues/348)) ([fa95ca0](https://github.com/huskyhoochu/polydeukes/commit/fa95ca0bbf37c078fb2dcd3710870cb743c6fdb8))
* **covenant:** judge SDK calls as unattended so caller text opens no witness valve ([#345](https://github.com/huskyhoochu/polydeukes/issues/345)) ([bed15cf](https://github.com/huskyhoochu/polydeukes/commit/bed15cf816cfa229002b6398a5aac1feb0f14da1))


### Bug Fixes

* **covenant:** match no protected entry for a proven tool target outside the repository root ([#347](https://github.com/huskyhoochu/polydeukes/issues/347)) ([3f68797](https://github.com/huskyhoochu/polydeukes/commit/3f6879712e1f635c1c77ea5e7e8cd115c3fff213))

## [0.25.0](https://github.com/huskyhoochu/polydeukes/compare/v0.24.0...v0.25.0) (2026-11-04)


### ⚠ BREAKING CHANGES

* @polydeukes/core gets no new versions. A config whose $schema line points into that package stays on its last published schema.
* GitHub Releases no longer carry pdks-linux-x64 and pdks-darwin-arm64. Download pdks-<target>-v<version>.tar.gz, or install through Homebrew, crates.io, npm or PyPI.

### Code Refactoring

* remove the TypeScript judge, core, adapters and memory packages ([#341](https://github.com/huskyhoochu/polydeukes/issues/341)) ([ec82476](https://github.com/huskyhoochu/polydeukes/commit/ec8247658ca37d3abd627892c4adf18bf17472af))


### Build System

* judge conformance, SDK e2e, CI and publishing with the Rust pdks only ([#339](https://github.com/huskyhoochu/polydeukes/issues/339)) ([3e3b812](https://github.com/huskyhoochu/polydeukes/commit/3e3b812343b9c45d985e01195878400f0cf6589d))

## [0.24.0](https://github.com/huskyhoochu/polydeukes/compare/v0.23.0...v0.24.0) (2026-11-03)


### Features

* **release:** publish pdks and its three extensions to PyPI as platform binary wheels ([#335](https://github.com/huskyhoochu/polydeukes/issues/335)) ([e36e6fa](https://github.com/huskyhoochu/polydeukes/commit/e36e6fad581c385e45cd17325bcaa33d182a37bd))

## [0.23.0](https://github.com/huskyhoochu/polydeukes/compare/v0.22.0...v0.23.0) (2026-11-03)


### ⚠ BREAKING CHANGES

* @polydeukes/sdk-ts, the polydeukes-sdk crate, and the polydeukes-sdk Python package no longer export memoryIngest / memory_ingest, MemoryIngestSpec, or MemoryIngestOutcome (Python also drops Ingested), and MemorySearchOutput no longer has ingestedAt. Remove ingest calls; memory search needs pdks-memory on PATH.

### Features

* **release:** publish pdks and its three extensions through a Homebrew tap ([#334](https://github.com/huskyhoochu/polydeukes/issues/334)) ([2a0b65f](https://github.com/huskyhoochu/polydeukes/commit/2a0b65fbda13acb9c6f587dd8f54504889e26033))


### Bug Fixes

* align the three SDKs' memory verbs with the Rust pdks-memory ([#330](https://github.com/huskyhoochu/polydeukes/issues/330)) ([3440e5d](https://github.com/huskyhoochu/polydeukes/commit/3440e5dfa5cbf750ee56c9432d60b8d76c3ffb6a))
* **release:** npm and pnpm installs register the platform executables, not the launchers ([#333](https://github.com/huskyhoochu/polydeukes/issues/333)) ([2fabe7d](https://github.com/huskyhoochu/polydeukes/commit/2fabe7d992ed2ae4b3c183f268992793c176c767))

## [0.22.0](https://github.com/huskyhoochu/polydeukes/compare/v0.21.1...v0.22.0) (2026-11-02)


### ⚠ BREAKING CHANGES

* npm polydeukes installs the Rust pdks only. It no longer installs the adapters, has no polydeukes bin alias and no `pdks adapter <host>` command. Install @polydeukes/adapter-claude-code or @polydeukes/adapter-codex and rerun `npx pdks-claude-code init` or `npx pdks-codex init`; a hook registered by 0.21.x (`node .../dist/bin.js adapter ... hook`) does not run after the upgrade.

### Features

* ship npm polydeukes and its three extensions as the Rust executables ([#326](https://github.com/huskyhoochu/polydeukes/issues/326)) ([264a892](https://github.com/huskyhoochu/polydeukes/commit/264a892c891ddbab8c59fa55e5459743264d9be9))

## [0.21.1](https://github.com/huskyhoochu/polydeukes/compare/v0.21.0...v0.21.1) (2026-11-02)


### Bug Fixes

* **release:** unblock the npm publish gate that stopped v0.21.0 ([#324](https://github.com/huskyhoochu/polydeukes/issues/324)) ([fb8a90e](https://github.com/huskyhoochu/polydeukes/commit/fb8a90e08f8fc2e63b27793e0aa54677f5455aaa))

## [0.21.0](https://github.com/huskyhoochu/polydeukes/compare/v0.20.1...v0.21.0) (2026-11-02)


### ⚠ BREAKING CHANGES

* `pdks adapter grok` and @polydeukes/adapter-grok are gone. A project registered with `pdks adapter grok init` refuses every Grok tool call after upgrading; delete .grok/hooks/covenant-pretooluse.json from your terminal.
* every package requires Node.js 26 or later.

### Features

* drop Grok support and judge this repository's sessions with the Rust pdks ([#303](https://github.com/huskyhoochu/polydeukes/issues/303)) ([178fc00](https://github.com/huskyhoochu/polydeukes/commit/178fc00629f39fa068de42dc68f327406b234cbb))
* **release:** attach the four Rust executables for macOS arm64 and Linux x64 to each Release ([#321](https://github.com/huskyhoochu/polydeukes/issues/321)) ([1fe1ffe](https://github.com/huskyhoochu/polydeukes/commit/1fe1ffe78b37baf22df8968e968732b406166c7e))
* **release:** publish pdks and its three extension crates to crates.io for cargo install ([#322](https://github.com/huskyhoochu/polydeukes/issues/322)) ([3074d8e](https://github.com/huskyhoochu/polydeukes/commit/3074d8e612156ae9d4d0ad9c7bb36a0ce42240c1))


### Build System

* require node 26, the active LTS ([c0d901b](https://github.com/huskyhoochu/polydeukes/commit/c0d901bd5696571f2b8f3d350609c33c76960d69))

## [0.20.1](https://github.com/huskyhoochu/polydeukes/compare/v0.20.0...v0.20.1) (2026-10-22)


### Bug Fixes

* **adapter:** block only PreToolUse when a hook cannot start; judge worktrees and outside files ([35c8e31](https://github.com/huskyhoochu/polydeukes/commit/35c8e314a229e16f8bafa3b032de294bcf74b734))

## [0.20.0](https://github.com/huskyhoochu/polydeukes/compare/v0.19.1...v0.20.0) (2026-10-21)


### ⚠ BREAKING CHANGES

* **adapter:** adapter-specific installers and runHook are replaced by pdks adapter init and hook commands. SDKs use the standalone executable protocol. Resolves ISSUE-84c; source report huskyhoochu/polydeukes#84.
* **sdk:** TS and Rust use an explicit executable or pdks on PATH instead of discovering npm installations. Injected process seams carry bytes. TS CheckCovenantSpawnSpec becomes SpawnSpec.

### Features

* **adapter:** unify host hooks in the standalone pdks executable ([dee9cfd](https://github.com/huskyhoochu/polydeukes/commit/dee9cfdd893a65fd70b51af3da582b93c559ff1f))
* **sdk-python:** add standalone pdks process client ([edfa095](https://github.com/huskyhoochu/polydeukes/commit/edfa0955251e80a9191253aa91cb466e8d0fc151))
* **sdk:** align TypeScript and Rust with the standalone process contract ([4fa026b](https://github.com/huskyhoochu/polydeukes/commit/4fa026b5a13c7b9ac7d65fafd9336bd39d94d625))

## [0.19.1](https://github.com/huskyhoochu/polydeukes/compare/v0.19.0...v0.19.1) (2026-10-13)


### Bug Fixes

* **adapter-claude-code:** judge a subagent call by that subagent's own tool calls ([#241](https://github.com/huskyhoochu/polydeukes/issues/241)) ([332504b](https://github.com/huskyhoochu/polydeukes/commit/332504bd143af2068e17c29248dfb30421093b10))
* **adapter-codex:** describe measured Code Mode coverage by version ([f1de7e6](https://github.com/huskyhoochu/polydeukes/commit/f1de7e6e213580787a0e174fbe9e9ef27df54fca))
* **adapter-codex:** report translation refusals once ([843ebff](https://github.com/huskyhoochu/polydeukes/commit/843ebff329d1c8da5c874e18f2bd3c659b017d2a))

## [0.19.0](https://github.com/huskyhoochu/polydeukes/compare/v0.18.0...v0.19.0) (2026-10-12)


### Features

* **polydeukes:** bound an extraction's size with a drop extract step ([#236](https://github.com/huskyhoochu/polydeukes/issues/236)) ([bd3b981](https://github.com/huskyhoochu/polydeukes/commit/bd3b981c08b5eb6eed5843248f4ad4f6c07f6ae7))
* **polydeukes:** keep the items after the last admitted one with an afterLast extract step ([#234](https://github.com/huskyhoochu/polydeukes/issues/234)) ([0a58ef3](https://github.com/huskyhoochu/polydeukes/commit/0a58ef3ff83fc0f97d6ba07e9f6830b8814874e4))

## [0.18.0](https://github.com/huskyhoochu/polydeukes/compare/v0.17.0...v0.18.0) (2026-10-11)


### ⚠ BREAKING CHANGES

* **sdk-rust:** CheckCovenantSpec, CheckChangeSetSpec, MemoryIngestSpec, MemorySearchSpec and SpawnSpec gain a timeout field; struct literals must add `timeout: None` to keep the current behavior.
* **polydeukes:** an input pdks covenant check cannot read exits 3, not 2. A host that reads only status 2 as a block must treat every status other than 0 as a refusal.

### Features

* **polydeukes:** exit 3 with the reason when covenant check cannot read its input ([#230](https://github.com/huskyhoochu/polydeukes/issues/230)) ([0a8bff7](https://github.com/huskyhoochu/polydeukes/commit/0a8bff7b9f2bbe2fdeceb452bb5b8f73ff691f77))
* **polydeukes:** let onlyIn count occurrences of a key with count: true ([9fcd283](https://github.com/huskyhoochu/polydeukes/commit/9fcd283fbd5eb35d87c657a6a143046acf69d7fb))
* **polydeukes:** let onlyIn count occurrences of a key with count: true ([#228](https://github.com/huskyhoochu/polydeukes/issues/228)) ([9fcd283](https://github.com/huskyhoochu/polydeukes/commit/9fcd283fbd5eb35d87c657a6a143046acf69d7fb))
* **sdk-rust:** give each verb a timeout that kills a child past it ([#231](https://github.com/huskyhoochu/polydeukes/issues/231)) ([92a86b2](https://github.com/huskyhoochu/polydeukes/commit/92a86b2441da3e94437f6eb33dbd57703cb0e93d))

## [0.17.0](https://github.com/huskyhoochu/polydeukes/compare/v0.16.0...v0.17.0) (2026-10-10)


### ⚠ BREAKING CHANGES

* **sdk-rust:** CheckCovenantSpec, CheckChangeSetSpec, MemoryIngestSpec and MemorySearchSpec gain a public `executable` field. A caller that builds a spec with a struct literal adds `executable: None` (or the path).

### Features

* **sdk-rust:** let a caller name the pdks executable each verb runs ([#223](https://github.com/huskyhoochu/polydeukes/issues/223)) ([00932cb](https://github.com/huskyhoochu/polydeukes/commit/00932cb4018eea89419394cbf1da4a88334e3bbe))

## [0.16.0](https://github.com/huskyhoochu/polydeukes/compare/v0.15.0...v0.16.0) (2026-10-10)


### Features

* **polydeukes:** add allMatches, an extract step keying every regex match ([#219](https://github.com/huskyhoochu/polydeukes/issues/219)) ([4919312](https://github.com/huskyhoochu/polydeukes/commit/4919312a29e53edc1959de8960371a0b866bed39))


### Bug Fixes

* **polydeukes:** name the witness valve's state when it refuses a block ([#221](https://github.com/huskyhoochu/polydeukes/issues/221)) ([15016e3](https://github.com/huskyhoochu/polydeukes/commit/15016e3bd0997e66ee7ec39548f1c8b94b1fdd44))

## [0.15.0](https://github.com/huskyhoochu/polydeukes/compare/v0.14.0...v0.15.0) (2026-10-10)


### ⚠ BREAKING CHANGES

* **sdk-rust:** SpawnOutcome gains a public `stdout` field. A spawn seam that builds SpawnOutcome with a struct literal adds `stdout: String::new()` (or the child's stdout).

### Features

* **polydeukes:** ship pdks as a single executable and let sdk-rust run it from PATH ([#216](https://github.com/huskyhoochu/polydeukes/issues/216)) ([ee7039b](https://github.com/huskyhoochu/polydeukes/commit/ee7039bb622b8a78d0f008c3e6e9027a93fce1aa))
* **sdk-rust:** add memory_ingest and memory_search beside the covenant verbs ([#215](https://github.com/huskyhoochu/polydeukes/issues/215)) ([8cf8c17](https://github.com/huskyhoochu/polydeukes/commit/8cf8c17157c755c6d424689f46c1da58c786539b))


### Bug Fixes

* **memory:** fill literal searches with partial matches, most words first ([#213](https://github.com/huskyhoochu/polydeukes/issues/213)) ([1c8002d](https://github.com/huskyhoochu/polydeukes/commit/1c8002d92601b78745f3fe0e736ba83db8638982))

## [0.14.0](https://github.com/huskyhoochu/polydeukes/compare/v0.13.0...v0.14.0) (2026-10-06)


### Features

* **polydeukes:** add --limit to pdks memory search ([#160](https://github.com/huskyhoochu/polydeukes/issues/160)) ([e1936cb](https://github.com/huskyhoochu/polydeukes/commit/e1936cb5b335f4fed03fbd2be83da7aa71847dc5))
* **sdk-rust:** add check_change_set and document reading one run's rows ([#158](https://github.com/huskyhoochu/polydeukes/issues/158)) ([2142b8d](https://github.com/huskyhoochu/polydeukes/commit/2142b8d8e95b719b83d82491bfc65d4b71515674))

## [0.13.0](https://github.com/huskyhoochu/polydeukes/compare/v0.12.0...v0.13.0) (2026-10-05)


### Features

* **core:** export the input IR as a JSON Schema ([#155](https://github.com/huskyhoochu/polydeukes/issues/155)) ([8cf0839](https://github.com/huskyhoochu/polydeukes/commit/8cf08397becc5d2c5751fd2979599b80694afd25))
* **sdk-rust:** add polydeukes-sdk, check_covenant for a Rust host ([#157](https://github.com/huskyhoochu/polydeukes/issues/157)) ([4f3dcdc](https://github.com/huskyhoochu/polydeukes/commit/4f3dcdcbd71ba8f807638f3f0f82085edb50d6d2))

## [0.12.0](https://github.com/huskyhoochu/polydeukes/compare/v0.11.1...v0.12.0) (2026-09-29)


### Features

* merge a config layer from outside the judged tree ([#154](https://github.com/huskyhoochu/polydeukes/issues/154)) ([73d1ff7](https://github.com/huskyhoochu/polydeukes/commit/73d1ff7a187804eb763c2cb574d9299e88104afe))
* **sdk-ts:** add checkChangeSet for change-set judgments ([#152](https://github.com/huskyhoochu/polydeukes/issues/152)) ([846591b](https://github.com/huskyhoochu/polydeukes/commit/846591b227914875cf801336f0f6a3f16601afa1))

## [0.11.1](https://github.com/huskyhoochu/polydeukes/compare/v0.11.0...v0.11.1) (2026-09-28)


### Miscellaneous Chores

* judge truncated output and unread workflow dispatches ([94f9eda](https://github.com/huskyhoochu/polydeukes/commit/94f9eda3d414f0d0f254c538d29a45966dfef64d))

## [0.11.0](https://github.com/huskyhoochu/polydeukes/compare/v0.10.1...v0.11.0) (2026-09-28)


### Features

* **memory:** let a ticket rule read the document id (MEMORY-03b) ([#145](https://github.com/huskyhoochu/polydeukes/issues/145)) ([60fc1fd](https://github.com/huskyhoochu/polydeukes/commit/60fc1fdd4bb013f3e2d438937a71c9f8f2f1a006))
* **memory:** let memory.exclude choose the files ingest leaves out (MEMORY-04b) ([#143](https://github.com/huskyhoochu/polydeukes/issues/143)) ([306d868](https://github.com/huskyhoochu/polydeukes/commit/306d868e8b8d1ff6b092ff2f9147f4e1df808af3))
* **memory:** list the obligations the config's rules extract for a key (MEMORY-14) ([#146](https://github.com/huskyhoochu/polydeukes/issues/146)) ([1f1a61c](https://github.com/huskyhoochu/polydeukes/commit/1f1a61c905e29c24e359ea3d8927da381069a4ee))
* **memory:** log what memory queries return and summarize it with pdks memory usage (MEMORY-10) ([#149](https://github.com/huskyhoochu/polydeukes/issues/149)) ([e29044f](https://github.com/huskyhoochu/polydeukes/commit/e29044fce9c64e2a1973ce3f02ce2be164a18d88))
* **memory:** normalize natural-language search queries (MEMORY-17) ([#147](https://github.com/huskyhoochu/polydeukes/issues/147)) ([f539d31](https://github.com/huskyhoochu/polydeukes/commit/f539d313cf6805e9422838b891969e234cc884fc))
* **memory:** publish the memory index and add pdks memory ingest, search, show (MEMORY-15) ([#136](https://github.com/huskyhoochu/polydeukes/issues/136)) ([45a77af](https://github.com/huskyhoochu/polydeukes/commit/45a77afaf966ab6fc689596fbc0757eb05da8cc2))
* **memory:** record which document replaces which and rank replaced ones last (MEMORY-08) ([#150](https://github.com/huskyhoochu/polydeukes/issues/150)) ([4eeb685](https://github.com/huskyhoochu/polydeukes/commit/4eeb685640b02bad5ebb070e5472fcdcc4077546))
* **memory:** relate documents that share a ticket in show and stats (MEMORY-06) ([#140](https://github.com/huskyhoochu/polydeukes/issues/140)) ([ff3340d](https://github.com/huskyhoochu/polydeukes/commit/ff3340dec36e8a4842f64d4d3c4fa56891c6c451))
* **memory:** store links as edges and add pdks memory lint and stats (MEMORY-05) ([#139](https://github.com/huskyhoochu/polydeukes/issues/139)) ([3da43c0](https://github.com/huskyhoochu/polydeukes/commit/3da43c014aea7213d8e14c1c7c48523f8c0d883a))


### Bug Fixes

* **memory:** accept a memory-only config and tab-separate search columns (MEMORY-15b) ([#142](https://github.com/huskyhoochu/polydeukes/issues/142)) ([69540bc](https://github.com/huskyhoochu/polydeukes/commit/69540bcc169db3ddc3d1ceb1398992c7a5478eef))
* **memory:** rank a long section by its best-matching passage (MEMORY-16) ([#148](https://github.com/huskyhoochu/polydeukes/issues/148)) ([0321501](https://github.com/huskyhoochu/polydeukes/commit/032150125b50154935a01c8dca90aa4144270889))
* **memory:** rank short-term search hits by the FTS5 bm25 formula (MEMORY-02b) ([#138](https://github.com/huskyhoochu/polydeukes/issues/138)) ([37f91ec](https://github.com/huskyhoochu/polydeukes/commit/37f91ec5f700ba192142fb440c1844c900c8b457))
* **memory:** resolve wikilink aliases, fragments, and attachments the Obsidian way (MEMORY-05b) ([#144](https://github.com/huskyhoochu/polydeukes/issues/144)) ([299f373](https://github.com/huskyhoochu/polydeukes/commit/299f373b328a5d9e9a720e9e0c5d18973861970c))

## [0.10.1](https://github.com/huskyhoochu/polydeukes/compare/v0.10.0...v0.10.1) (2026-09-25)


### Bug Fixes

* **polydeukes:** refuse a config whose declaration cannot compile (ISSUE-61) ([#133](https://github.com/huskyhoochu/polydeukes/issues/133)) ([6f6abc8](https://github.com/huskyhoochu/polydeukes/commit/6f6abc8940762543873c3c6a379789df07ac0c75))

## [0.10.0](https://github.com/huskyhoochu/polydeukes/compare/v0.9.0...v0.10.0) (2026-09-24)


### Features

* **core:** pairing admits subset for n-bundle key parity (ALGEBRA-10) ([#127](https://github.com/huskyhoochu/polydeukes/issues/127)) ([472baed](https://github.com/huskyhoochu/polydeukes/commit/472baed491d1dff31fe1e513fef291bf73cddb4d))

## [0.9.0](https://github.com/huskyhoochu/polydeukes/compare/v0.8.0...v0.9.0) (2026-09-23)


### Features

* **adapter-codex:** add lifecycle witness evidence ([#125](https://github.com/huskyhoochu/polydeukes/issues/125)) ([23b6ce4](https://github.com/huskyhoochu/polydeukes/commit/23b6ce4b6568dd4d4ca129b3a47a25302cf6ac6e))


### Bug Fixes

* **adapter-codex:** refuse roster-outside names, state the unobserved Code Mode surface (ISSUE-64) ([#123](https://github.com/huskyhoochu/polydeukes/issues/123)) ([1285597](https://github.com/huskyhoochu/polydeukes/commit/1285597f79e3981f3f8b984095016f8b0dea4c38))
* **polydeukes:** prove argument-sensitive shell reads ([d1275a3](https://github.com/huskyhoochu/polydeukes/commit/d1275a375c0c1f4dd317971e4fd36534e8ada3d4))
* repair discipline draft skill metadata ([e1a7254](https://github.com/huskyhoochu/polydeukes/commit/e1a725433498aee000c6b5a2055d7e4e1074ca4e))
* resolve Codex hook from session subdirectories ([dff1583](https://github.com/huskyhoochu/polydeukes/commit/dff1583f1a334f85a083b36d485a43c38773ac0f))

## [0.8.0](https://github.com/huskyhoochu/polydeukes/compare/v0.7.1...v0.8.0) (2026-09-16)


### Features

* **adapter-codex:** translate Codex PreToolUse payloads into the input IR (ISSUE-63) ([#122](https://github.com/huskyhoochu/polydeukes/issues/122)) ([ddd9b80](https://github.com/huskyhoochu/polydeukes/commit/ddd9b800a350a68c7f549ec92ad177f159416e2e))
* **documentation:** publish the docs and landing site ([#119](https://github.com/huskyhoochu/polydeukes/issues/119)) ([683e932](https://github.com/huskyhoochu/polydeukes/commit/683e932de53e461b9a1827515191e145f7e791aa))
* **polydeukes:** let one call repair a config that does not load (ISSUE-59) ([#121](https://github.com/huskyhoochu/polydeukes/issues/121)) ([fb49277](https://github.com/huskyhoochu/polydeukes/commit/fb4927710035ac17c3b3c620ff5cab0f359fb330))


### Bug Fixes

* **documentation:** route every page at the path the sidebar links ([66da012](https://github.com/huskyhoochu/polydeukes/commit/66da012d508a7558252d011b38f3e2b717aed1db))
* **polydeukes:** let the repository oracles see past a generated documentation copy ([e9ee149](https://github.com/huskyhoochu/polydeukes/commit/e9ee14940fd15f1c7a9975927fb273df5b8d7bdb))

## [0.7.1](https://github.com/huskyhoochu/polydeukes/compare/v0.7.0...v0.7.1) (2026-09-15)


### Bug Fixes

* **polydeukes:** the clean-install e2e resolves core from its tarball, not the registry ([#114](https://github.com/huskyhoochu/polydeukes/issues/114)) ([7a0dd8f](https://github.com/huskyhoochu/polydeukes/commit/7a0dd8fd7dab9cb235e291be23e078f0f97b1211))

## [0.7.0](https://github.com/huskyhoochu/polydeukes/compare/v0.6.1...v0.7.0) (2026-09-15)


### ⚠ BREAKING CHANGES

* **polydeukes:** disciplines live in the list of the surface that observes them (SURFACE-05) ([#110](https://github.com/huskyhoochu/polydeukes/issues/110))
* **polydeukes:** this repository is judged by the install units it ships (SURFACE-04) ([#108](https://github.com/huskyhoochu/polydeukes/issues/108))
* **adapter-grok:** add Grok session-surface install unit (SURFACE-03c) ([#107](https://github.com/huskyhoochu/polydeukes/issues/107))
* **adapter-claude-code:** install unit — pdks-claude-code init and runHook spawn (SURFACE-03b) ([#106](https://github.com/huskyhoochu/polydeukes/issues/106))
* **polydeukes:** fold covenant into the umbrella, drop the barrel, static judge (SURFACE-02) ([#104](https://github.com/huskyhoochu/polydeukes/issues/104))

### Features

* **adapter-claude-code:** install unit — pdks-claude-code init and runHook spawn (SURFACE-03b) ([#106](https://github.com/huskyhoochu/polydeukes/issues/106)) ([6e6e897](https://github.com/huskyhoochu/polydeukes/commit/6e6e89708f0f08e65fde13056151d249722398c7))
* **adapter-grok:** add Grok session-surface install unit (SURFACE-03c) ([#107](https://github.com/huskyhoochu/polydeukes/issues/107)) ([4d0370a](https://github.com/huskyhoochu/polydeukes/commit/4d0370aaa6b3354ed4f23634f24c50a81ad5efac))
* **config:** a PRD edit needs its writing method read first ([a52605d](https://github.com/huskyhoochu/polydeukes/commit/a52605d01b2f0f7dc3b19083fedc47b31347c348))
* **polydeukes:** a banned token quoted in stdin data is not a command line (COVENANT-22) ([#109](https://github.com/huskyhoochu/polydeukes/issues/109)) ([a1410a5](https://github.com/huskyhoochu/polydeukes/commit/a1410a5e9ba4cb345c51a1d630bbb4d05c827bff))
* **polydeukes:** disciplines live in the list of the surface that observes them (SURFACE-05) ([#110](https://github.com/huskyhoochu/polydeukes/issues/110)) ([7d3438e](https://github.com/huskyhoochu/polydeukes/commit/7d3438e6773dc452422fb9f862c496b68716c737))
* **polydeukes:** fold covenant into the umbrella, drop the barrel, static judge (SURFACE-02) ([#104](https://github.com/huskyhoochu/polydeukes/issues/104)) ([4188ca3](https://github.com/huskyhoochu/polydeukes/commit/4188ca369a029a9bb0af374754152b9efa858bf1))
* **polydeukes:** IR session evidence contract — tools and session keys, CLI session assembly (SURFACE-03a) ([#105](https://github.com/huskyhoochu/polydeukes/issues/105)) ([7022ff3](https://github.com/huskyhoochu/polydeukes/commit/7022ff31ae09de85c20fb8647a613a432bb2be23))
* **polydeukes:** stdin IR and --diff input contract, adapter-git deleted (SURFACE-01) ([#102](https://github.com/huskyhoochu/polydeukes/issues/102)) ([0fd5fdf](https://github.com/huskyhoochu/polydeukes/commit/0fd5fdfc024c99f0bcc4bce975da43a2a7eed7b7))
* **polydeukes:** this repository is judged by the install units it ships (SURFACE-04) ([#108](https://github.com/huskyhoochu/polydeukes/issues/108)) ([012e92c](https://github.com/huskyhoochu/polydeukes/commit/012e92c15a405ebf5b04c4b3c45b46bddcbfb9f1))

## [0.6.1](https://github.com/huskyhoochu/polydeukes/compare/v0.6.0...v0.6.1) (2026-09-05)


### Documentation

* v0.6.1 documentation catalog and offline search ([#100](https://github.com/huskyhoochu/polydeukes/issues/100)) ([e24f07c](https://github.com/huskyhoochu/polydeukes/commit/e24f07c342ce15a6e5596831e5b6d57c7f51ca7b))

## [0.6.0](https://github.com/huskyhoochu/polydeukes/compare/v0.5.0...v0.6.0) (2026-09-05)


### ⚠ BREAKING CHANGES

* **core:** the actor is a fixed source and an IR field, authority mechanisms go live (ALGEBRA-05) ([#93](https://github.com/huskyhoochu/polydeukes/issues/93))
* **covenant:** the command-line and history families are declarations (ALGEBRA-04b) ([#92](https://github.com/huskyhoochu/polydeukes/issues/92))
* **covenant:** the change-axis families are declarations (ALGEBRA-04a) ([#91](https://github.com/huskyhoochu/polydeukes/issues/91))
* **covenant:** the session history is a declaration source (ALGEBRA-07) ([#90](https://github.com/huskyhoochu/polydeukes/issues/90))
* **core:** mechanism catalogue locks the name to the shape (ALGEBRA-06) ([#89](https://github.com/huskyhoochu/polydeukes/issues/89))
* **polydeukes:** every executor verb takes one spec and returns a named result (CONTRACT-05) ([#88](https://github.com/huskyhoochu/polydeukes/issues/88))
* **polydeukes:** judgment dependency turns peer, covenant stops opening files (ALGEBRA-03c) ([#84](https://github.com/huskyhoochu/polydeukes/issues/84))
* **polydeukes:** narrow the adapter and umbrella to their consumers (CONTRACT-04)
* **covenant:** narrow the barrel to its consumers and name the verbs' shapes (CONTRACT-03) ([#79](https://github.com/huskyhoochu/polydeukes/issues/79))

### Features

* **config:** live-register sqlite-only-under-knowledge as declare (ALGEBRA-02c) ([#74](https://github.com/huskyhoochu/polydeukes/issues/74)) ([09cbba1](https://github.com/huskyhoochu/polydeukes/commit/09cbba1fd7b9297bd00ee2eb5254b03291c6e89e))
* **core:** algebra declaration schema — 7 relations, 3 combinators, 5 blocks (ALGEBRA-01) ([#70](https://github.com/huskyhoochu/polydeukes/issues/70)) ([241b8de](https://github.com/huskyhoochu/polydeukes/commit/241b8de90f2487bc164adb33b4881265936568cc))
* **core:** mechanism catalogue locks the name to the shape (ALGEBRA-06) ([#89](https://github.com/huskyhoochu/polydeukes/issues/89)) ([7130de3](https://github.com/huskyhoochu/polydeukes/commit/7130de33aa35b7bff6f23b3871c4e8e3fa3b1c02))
* **core:** move protocol out of the barrel and land DispatchOutcome (CONTRACT-02) ([#78](https://github.com/huskyhoochu/polydeukes/issues/78)) ([d936602](https://github.com/huskyhoochu/polydeukes/commit/d936602c0baadacca47cf07afa14734a6699ea95))
* **core:** the actor is a fixed source and an IR field, authority mechanisms go live (ALGEBRA-05) ([#93](https://github.com/huskyhoochu/polydeukes/issues/93)) ([07d9069](https://github.com/huskyhoochu/polydeukes/commit/07d906980ab4633c23a6b42eba37b2a5b16817a3))
* **covenant:** change-set declaration lands live, skipped on the one-call surface (COVENANT-20) ([#87](https://github.com/huskyhoochu/polydeukes/issues/87)) ([140002c](https://github.com/huskyhoochu/polydeukes/commit/140002c31714b93d5a770663acf80cbf94e3ad02))
* **covenant:** declaration engine — extract registry, seven relations, witness lists (ALGEBRA-02) ([#71](https://github.com/huskyhoochu/polydeukes/issues/71)) ([e41a8db](https://github.com/huskyhoochu/polydeukes/commit/e41a8db16fe1fbc9a46d45f8f4b34de8f1de4d33))
* **covenant:** declaration surface — declare: key, worlds, witness column, explain (ALGEBRA-02b) ([#72](https://github.com/huskyhoochu/polydeukes/issues/72)) ([6dff0f2](https://github.com/huskyhoochu/polydeukes/commit/6dff0f201add9329fe754aa16fc660b1c00ccf19))
* **covenant:** keyByPattern step re-keys an item by a capture over its value (ALGEBRA-09) ([#86](https://github.com/huskyhoochu/polydeukes/issues/86)) ([8603428](https://github.com/huskyhoochu/polydeukes/commit/8603428d682fda6d3f565f324754545287c99c0f))
* **covenant:** list itemization step unfolds an array into one item per element (ALGEBRA-08) ([#85](https://github.com/huskyhoochu/polydeukes/issues/85)) ([5f0f617](https://github.com/huskyhoochu/polydeukes/commit/5f0f6174dddb38f9f649a5a19ae6cda745820637))
* **covenant:** narrow the barrel to its consumers and name the verbs' shapes (CONTRACT-03) ([#79](https://github.com/huskyhoochu/polydeukes/issues/79)) ([908c473](https://github.com/huskyhoochu/polydeukes/commit/908c473bc9de35fbb47a48f6c1a175f8b24ba2ec))
* **covenant:** supply layer I — sources block, world axis, plan → supply → dispatch (ALGEBRA-03a) ([#81](https://github.com/huskyhoochu/polydeukes/issues/81)) ([1e1ae70](https://github.com/huskyhoochu/polydeukes/commit/1e1ae70aa79e2955e9639674d272e0d833aed30d))
* **covenant:** supply layer II — bodies, sidecar source, reader relocation (ALGEBRA-03b) ([#82](https://github.com/huskyhoochu/polydeukes/issues/82)) ([4ec6512](https://github.com/huskyhoochu/polydeukes/commit/4ec6512a83d3ca3cb87042bc28f344015fdf5f37))
* **covenant:** the change-axis families are declarations (ALGEBRA-04a) ([#91](https://github.com/huskyhoochu/polydeukes/issues/91)) ([8974717](https://github.com/huskyhoochu/polydeukes/commit/8974717abe8ec11aeb43efee031762db2d91cdf0))
* **covenant:** the command-line and history families are declarations (ALGEBRA-04b) ([#92](https://github.com/huskyhoochu/polydeukes/issues/92)) ([d3b5b90](https://github.com/huskyhoochu/polydeukes/commit/d3b5b908d0d297bbc2de3fa502a8044cd0270b86))
* **covenant:** the session history is a declaration source (ALGEBRA-07) ([#90](https://github.com/huskyhoochu/polydeukes/issues/90)) ([1965d39](https://github.com/huskyhoochu/polydeukes/commit/1965d3909ceb906e98f8db66e7af76eef1ff54ea))
* **covenant:** unknown-predicate fallback answers unjudgeable, never upheld (ALGEBRA-02d) ([#75](https://github.com/huskyhoochu/polydeukes/issues/75)) ([18c49e9](https://github.com/huskyhoochu/polydeukes/commit/18c49e913344f269f6ed8b4fc0f5bf722244ea95))
* **polydeukes:** every executor verb takes one spec and returns a named result (CONTRACT-05) ([#88](https://github.com/huskyhoochu/polydeukes/issues/88)) ([5426c8d](https://github.com/huskyhoochu/polydeukes/commit/5426c8dbe85c85a471e7f955365c37b00dfef078))
* **polydeukes:** grok JSON matcher follows the Claude settings entry (DIST-06b) ([#77](https://github.com/huskyhoochu/polydeukes/issues/77)) ([4e4b2ff](https://github.com/huskyhoochu/polydeukes/commit/4e4b2ff779e2a9638fe6c40d78df1fc8f3a08099))
* **polydeukes:** judgment dependency turns peer, covenant stops opening files (ALGEBRA-03c) ([#84](https://github.com/huskyhoochu/polydeukes/issues/84)) ([332082f](https://github.com/huskyhoochu/polydeukes/commit/332082f61329748297ad03f73b139789adf819bb))
* **polydeukes:** narrow the adapter and umbrella to their consumers (CONTRACT-04) ([0f1d3ca](https://github.com/huskyhoochu/polydeukes/commit/0f1d3ca1b697f552a68e752e288f768cc7ade8c0))
* **polydeukes:** package contract skeleton — entry points, barrels, ratchet test (CONTRACT-01) ([#73](https://github.com/huskyhoochu/polydeukes/issues/73)) ([794dce2](https://github.com/huskyhoochu/polydeukes/commit/794dce23d365190e963f7039a4d2b9acf089b5d2))
* **polydeukes:** wire Grok PreToolUse through the existing session hook (DIST-06) ([#76](https://github.com/huskyhoochu/polydeukes/issues/76)) ([40ac15f](https://github.com/huskyhoochu/polydeukes/commit/40ac15f18929e66d4cf2ccafdcee8c201e42ad5b))

## [0.5.0](https://github.com/huskyhoochu/polydeukes/compare/v0.4.0...v0.5.0) (2026-08-27)


### Features

* **adapter-git:** generalise covenant check over staged, worktree, and ref-range domains (DIAG-01) ([#67](https://github.com/huskyhoochu/polydeukes/issues/67)) ([99ecfee](https://github.com/huskyhoochu/polydeukes/commit/99ecfee7bcb67c3dd368e9d3f876549364083a41))
* **config:** judge published comments for citations nobody can follow ([62cc2f7](https://github.com/huskyhoochu/polydeukes/commit/62cc2f76fd80d5557a79ca02e4e8b4e45d984782))
* **core:** default posture advise — disciplines land advised, block is the promotion (POSTURE-01) ([#66](https://github.com/huskyhoochu/polydeukes/issues/66)) ([b3cc0d8](https://github.com/huskyhoochu/polydeukes/commit/b3cc0d8ed24bcd99cd6f8c4ee78f35ca06f0cf96))
* **core:** draft disciplines — unpromoted id+why entries (CONFIG-10) ([#64](https://github.com/huskyhoochu/polydeukes/issues/64)) ([a330d3b](https://github.com/huskyhoochu/polydeukes/commit/a330d3b28002309923310455f7ea92ed8bf7e547))
* **core:** per-entry enforce — session surface honours advise (CONFIG-11) ([#65](https://github.com/huskyhoochu/polydeukes/issues/65)) ([4098c4d](https://github.com/huskyhoochu/polydeukes/commit/4098c4dadca9a17f5261da8d42b204f8ba80172c))
* **covenant:** carry each discipline's why into its break message (COVENANT-19) ([#61](https://github.com/huskyhoochu/polydeukes/issues/61)) ([1bdfe98](https://github.com/huskyhoochu/polydeukes/commit/1bdfe98b2cfffa20245778ff9affb1faffb7936d))
* **covenant:** consolidated dispatch — in-process judge thunks (DISPATCH-01) ([#68](https://github.com/huskyhoochu/polydeukes/issues/68)) ([01466e2](https://github.com/huskyhoochu/polydeukes/commit/01466e2a0b0d8c8f7c8f03d26b13dafc55475392))
* **polydeukes:** discipline-draft skill — the sixth init artifact (DIAG-02) ([#69](https://github.com/huskyhoochu/polydeukes/issues/69)) ([e3a9d6e](https://github.com/huskyhoochu/polydeukes/commit/e3a9d6ed9e916d4bf41f5b0c5e0f899714134afd))
* **polydeukes:** render both surfaces' assembly with pdks explain (CLI-01) ([#63](https://github.com/huskyhoochu/polydeukes/issues/63)) ([76457e8](https://github.com/huskyhoochu/polydeukes/commit/76457e808128a94a528fdd8c38bf132f9c20b946))


### Bug Fixes

* **config:** answer the bare defect labels, and AC written with a space ([5050801](https://github.com/huskyhoochu/polydeukes/commit/505080108fdd2f503cc0ff5d7376c98066e7a029))

## [0.4.0](https://github.com/huskyhoochu/polydeukes/compare/v0.3.0...v0.4.0) (2026-08-18)


### Features

* **core:** tighten config validation and judgment regexes (CONFIG-09) ([#53](https://github.com/huskyhoochu/polydeukes/issues/53)) ([23b85c2](https://github.com/huskyhoochu/polydeukes/commit/23b85c20c6a58e306be829face6868d782b88731))
* **covenant:** record unattributed state changes on the session surface (COVENANT-14) ([#56](https://github.com/huskyhoochu/polydeukes/issues/56)) ([c63e22d](https://github.com/huskyhoochu/polydeukes/commit/c63e22d269c437d87bed73cf405529fd7c2e8b8a))
* **polydeukes:** bundle the config schema in the umbrella distribution (DIST-05) ([#58](https://github.com/huskyhoochu/polydeukes/issues/58)) ([279dcb2](https://github.com/huskyhoochu/polydeukes/commit/279dcb2df8c5bc4b5d2802bdf804c6d3bb6b6061))


### Bug Fixes

* **polydeukes:** drop node_modules from the default protection list ([546adf0](https://github.com/huskyhoochu/polydeukes/commit/546adf03694d11836b1c430c9f49ccbed17f166c))
* **polydeukes:** record the commit surface's fail-closed exits (ADAPTER-git-b) ([#57](https://github.com/huskyhoochu/polydeukes/issues/57)) ([819cf3d](https://github.com/huskyhoochu/polydeukes/commit/819cf3d2e054618d2c625df037d35ec9352fa9e1))

## [0.3.0](https://github.com/huskyhoochu/polydeukes/compare/v0.2.0...v0.3.0) (2026-08-10)


### Features

* **polydeukes:** add pdks init claude-code (DIST-02) ([#48](https://github.com/huskyhoochu/polydeukes/issues/48)) ([91f1fbf](https://github.com/huskyhoochu/polydeukes/commit/91f1fbf95f54dafcbb4f6a337b73929dd3c459fd))
* **polydeukes:** add the npm publishing pipeline (DIST-03) ([#49](https://github.com/huskyhoochu/polydeukes/issues/49)) ([5742e18](https://github.com/huskyhoochu/polydeukes/commit/5742e1824e5e87928a576482eead171ae8ca33b1))
* **polydeukes:** bundle the docs and answer them offline (DOCS-02) ([#52](https://github.com/huskyhoochu/polydeukes/issues/52)) ([e5b2229](https://github.com/huskyhoochu/polydeukes/commit/e5b2229db443c93cbdba44e30c8800e2e39eb979))
* **polydeukes:** move the session assembly into a packaged entry point (DIST-01) ([#46](https://github.com/huskyhoochu/polydeukes/issues/46)) ([9e85504](https://github.com/huskyhoochu/polydeukes/commit/9e85504a3d729ceebe5af19652b50e9e97c2b2ac))

## [0.2.0](https://github.com/huskyhoochu/polydeukes/compare/v0.1.0...v0.2.0) (2026-07-29)


### Features

* **adapter-claude-code:** jsonl transcript provider as the ttl waiver data source (ADAPTER-04) ([#25](https://github.com/huskyhoochu/polydeukes/issues/25)) ([a84c3b1](https://github.com/huskyhoochu/polydeukes/commit/a84c3b179fe60602448a42ebbc372666ae5a3bef))
* **adapter-git:** adapters.git.enforce level + advised telemetry event (CONFIG-06) ([#31](https://github.com/huskyhoochu/polydeukes/issues/31)) ([441ccce](https://github.com/huskyhoochu/polydeukes/commit/441ccceca3a62c2ec4071205d8eefc1df80390e2))
* **adapter-git:** git pre-commit adapter + pdks covenant check entry point (ADAPTER-git) ([#28](https://github.com/huskyhoochu/polydeukes/issues/28)) ([06b984b](https://github.com/huskyhoochu/polydeukes/commit/06b984b78780e568d020a296c4f8c66489ca4dcf))
* **assembly:** replace the session-global env valve with the TTL waiver ([7c5ee18](https://github.com/huskyhoochu/polydeukes/commit/7c5ee1868b738870e5d26178da13c85ce105e0a9))
* **config:** adopt native deny rules and implicit conventions as disciplines ([582f25c](https://github.com/huskyhoochu/polydeukes/commit/582f25cd2705527fb49cad288697046e0884e8d6))
* **config:** give the commit surface its own additive scope and restore block (CONFIG-08) ([#38](https://github.com/huskyhoochu/polydeukes/issues/38)) ([f4094b1](https://github.com/huskyhoochu/polydeukes/commit/f4094b1040e1fa73bc92b758f7fb6ff1daeae5e7))
* **core:** add CanonicalTranscript behavioral seam with noop default (CORE-04) ([#18](https://github.com/huskyhoochu/polydeukes/issues/18)) ([328efba](https://github.com/huskyhoochu/polydeukes/commit/328efbae7e0f00bd632d4fdd8d99a3eb62d0dbb6))
* **core:** config schema v2 — data config with {scope} templates + published JSON Schema (CONFIG-04) ([#20](https://github.com/huskyhoochu/polydeukes/issues/20)) ([e12cd22](https://github.com/huskyhoochu/polydeukes/commit/e12cd2288123d3099f2bc009c8db95a05b8eeae8))
* **core:** make FileChange a discriminated union with call-nested evidence (CORE-06) ([#33](https://github.com/huskyhoochu/polydeukes/issues/33)) ([c1747e6](https://github.com/huskyhoochu/polydeukes/commit/c1747e63642331d5e3b14d24dece012a75a5b9da))
* **core:** promote isPlainObject + fail-open telemetry helper to core exports (CORE-05) ([#29](https://github.com/huskyhoochu/polydeukes/issues/29)) ([b3c034c](https://github.com/huskyhoochu/polydeukes/commit/b3c034cc8d285ed0dd9721a9d703870a4a405698))
* **core:** redefine adapters as adapter namespace map (CONFIG-07) ([#30](https://github.com/huskyhoochu/polydeukes/issues/30)) ([c17dd5d](https://github.com/huskyhoochu/polydeukes/commit/c17dd5dee115d7b38e07c687d3e12886737f2a4f))
* **core:** waiver settings surface — token + ttlMinutes as config data (CONFIG-05) ([#26](https://github.com/huskyhoochu/polydeukes/issues/26)) ([0458196](https://github.com/huskyhoochu/polydeukes/commit/045819657dcbe5e125211403bcda7e42d506caef))
* **covenant:** add TTL waiver hatch predicate (COVENANT-06) ([#19](https://github.com/huskyhoochu/polydeukes/issues/19)) ([4bdf7c4](https://github.com/huskyhoochu/polydeukes/commit/4bdf7c46b7a4f26d2134bc266776f6301194c630))
* **covenant:** judge context evidence by execution, not by request (COVENANT-13b) ([#40](https://github.com/huskyhoochu/polydeukes/issues/40)) ([0098981](https://github.com/huskyhoochu/polydeukes/commit/00989814d609414d295a5d47c0dfbc3814bdd088))
* **covenant:** judge metachar-glued paths in the untokenizable fallback (COVENANT-07d) ([#43](https://github.com/huskyhoochu/polydeukes/issues/43)) ([3fd7804](https://github.com/huskyhoochu/polydeukes/commit/3fd78041b2f54c2259eba661e2b8e20c5cfce845))
* **covenant:** judge the proven mutation target, not an args mention (COVENANT-09) ([#32](https://github.com/huskyhoochu/polydeukes/issues/32)) ([70a1431](https://github.com/huskyhoochu/polydeukes/commit/70a1431fdd1b1d618588e0d63ee44d5ab3920873))
* **covenant:** judge the shell axis where computable, record skipped where not (COVENANT-10b) ([#36](https://github.com/huskyhoochu/polydeukes/issues/36)) ([2aa445b](https://github.com/huskyhoochu/polydeukes/commit/2aa445b7dfc358b0016fe6bab3e5b2af4f53cd88))
* **covenant:** judge the transcript by equality, not ancestry (COVENANT-07c) ([#37](https://github.com/huskyhoochu/polydeukes/issues/37)) ([ef7a672](https://github.com/huskyhoochu/polydeukes/commit/ef7a67247837d7e5d34e186c3297c0c27c9680bc))
* **covenant:** move the valve behind the verdict and rename it witness (COVENANT-17) ([#41](https://github.com/huskyhoochu/polydeukes/issues/41)) ([a624b3a](https://github.com/huskyhoochu/polydeukes/commit/a624b3a4a946fbaf4cbca702eba2779629f2cdfc))
* **covenant:** new-violation-only delta layer (COVENANT-05) ([#22](https://github.com/huskyhoochu/polydeukes/issues/22)) ([de62b8b](https://github.com/huskyhoochu/polydeukes/commit/de62b8badad40bba4e0c3242e2039a3a481be3f5))
* **covenant:** require session precedent before a matched edit (COVENANT-13) ([d77e3f6](https://github.com/huskyhoochu/polydeukes/commit/d77e3f69fc1a8e4b88d55c7a37251b9139ac075e))
* **covenant:** standard discipline library — data entries become enforcement (COVENANT-10) ([#23](https://github.com/huskyhoochu/polydeukes/issues/23)) ([a0258c4](https://github.com/huskyhoochu/polydeukes/commit/a0258c4611645d1fda8a4cf2fded6d9f5af099e9))
* **covenant:** the waiver token invokes only on a message's first line (COVENANT-15) ([#27](https://github.com/huskyhoochu/polydeukes/issues/27)) ([95b4874](https://github.com/huskyhoochu/polydeukes/commit/95b48743b8cb750c9924b699ef5fa08415188568))
* **polydeukes:** config discovery loader + dogfooding migration (CONFIG-03) ([#24](https://github.com/huskyhoochu/polydeukes/issues/24)) ([5a5b741](https://github.com/huskyhoochu/polydeukes/commit/5a5b741dade80e95c0daafa9189d1a7bced49263))


### Bug Fixes

* **config:** separate an unbuilt judge from a verdict at assembly (CONFIG-06b) ([#39](https://github.com/huskyhoochu/polydeukes/issues/39)) ([dbcc3ce](https://github.com/huskyhoochu/polydeukes/commit/dbcc3cefdfd5723194bcd52b5404151fb362c02a))
* **covenant:** a surface without an adapter evaluator is not a misconfiguration ([0566730](https://github.com/huskyhoochu/polydeukes/commit/056673031e3c476c4bcb209781a8d287df40919d))

## [Unreleased]

### v0.1 MVP — covenant core + measurement (complete)

The project's own covenant substrate is deterministically protected from self-modification
on both the tool axis (Edit/Write/MultiEdit) and the Bash axis (`sed -i` / heredoc / tee /
redirect, parent-directory operations, and quote/escape-split paths), and every covenant
call is recorded in ROI telemetry. Self-dogfooding is on: the project builds itself through
its own covenants.

### Added

- **`@polydeukes/core`** — the thin, domain- and agent-agnostic core:
  - Covenant protocol contract: stdin-JSON ↔ `CovenantVerdict` with exit-code semantics
    (0 uphold / 1 break / 2 blocking); malformed input fails closed.
  - ROI telemetry: an append-only, single-collector logger shared by every package, plus
    a `gain` aggregation CLI. Concurrent appends never interleave.
  - `polydeukes.config.ts` schema with a `defineConfig()` loader (language as a first-class
    axis); no test-runner literals in core.
  - Fail-open / fail-closed policy table keyed by failure kind.
  - Protected-path normalization with automatic adapter-directory inclusion.
- **`@polydeukes/covenant`** — the covenant execution and judging layer:
  - `run_covenant` wrapper translating a break into the blocking exit code, with per-call
    ROI logging.
  - Heredoc-aware multi-line Bash command analysis with write-detection rules
    (redirect / tee / `printf` redirect / `sed -i` in-place / heredoc).
  - Path-routing dispatcher registering protected paths across a three-layer model.
  - Self-mod meta-covenant (tool axis) with an escape-hatch seam.
  - Shell-mod meta-covenant (Bash axis) assembling the detection rules into a judge with a
    read-only allowlist.
  - Path-segment matching primitive (ancestor / descendant / equal on normalized segments)
    shared by the dispatcher and both judges.
- **`@polydeukes/adapter-claude-code`** — the first agent adapter:
  - Claude Code PreToolUse payload → agent-neutral covenant-input IR up-translation.
  - Adapter-path ROI telemetry wiring with an injected dispatch seam.
  - Virtual-post-state parser computing Edit/Write/MultiEdit apply-results without touching
    disk (feeds the v0.2 new-violation-only trigger).
- **Self-dogfooding assembly** — a PreToolUse hook running every Edit/Write/MultiEdit/Bash
  call through the project's own covenants; every call is measured, and the escape hatch is
  recorded as `bypassed` rather than passing silently.
- **`@polydeukes/polydeukes`** — the unscoped name-reservation stub.

### Fixed

- Path matching judged on raw substrings let parent-directory operations
  (`rm -rf packages/core`) and quote/escape/line-continuation-split paths bypass the
  dispatcher and both judges; replaced with segment-aware matching that also handles the
  absolute `file_path` values Claude Code actually sends, without over-blocking unrelated
  paths whose names merely share a prefix.
- The self-dogfooding hook's fail-closed catch-all blocked without recording a telemetry
  row once the core module was available; it now records one `blocked` row per blocked call.
- `virtualPostState` expanded `$`-replacement patterns (`$&`, `$$`, `$'`) in `new_string`,
  diverging from the real Edit tool's literal substitution; substitutions are now literal.
