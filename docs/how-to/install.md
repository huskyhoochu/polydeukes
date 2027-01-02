# Install Polydeukes

**English** · [한국어](./install.ko.md)

For Git or CI, install only `pdks`. To search project decisions,
[install Polydeukes Memory separately](./use-memory.md#install).

For Claude Code, Codex CLI or Antigravity, also install the matching adapter. Each bundles the
[`discipline-draft` skill](./write-disciplines.md#discipline-draft) for writing disciplines. Run
[the adapter’s `init`](./connect-surfaces.md) at the project root to install the skill. Running
`pdks init` alone skips it.

[Choose an installer](#routes) · [Check an existing installation](#verify)

<a id="platforms"></a>
## Supported systems

- Prebuilt binaries support macOS arm64, Linux x64 and arm64, and Windows x64 and arm64.
- npm launchers require Node. The TypeScript SDK requires Node 24 or later. Native binaries run
  without Node.
- Building from source requires Rust 1.89 or later.

<a id="recommended"></a>
## Choose a package manager

On macOS arm64 or Linux, use Homebrew. On Windows, choose npm, PyPI, `cargo binstall` or a
[release archive](#releases).

<a id="routes"></a>
## Installation routes

Use one route for the judge and its extensions.

<a id="homebrew"></a>
### Homebrew

If you manage command-line tools with brew, this route installs prebuilt Rust executables.

```sh
brew install huskyhoochu/polydeukes/pdks
```

Install only the extensions you need:

```sh
brew install huskyhoochu/polydeukes/pdks-claude-code
brew install huskyhoochu/polydeukes/pdks-codex
brew install huskyhoochu/polydeukes/pdks-antigravity
brew install huskyhoochu/polydeukes/pdks-memory
```

The extension formulae depend on the judge. Installing a formula does not register project hooks.

<a id="cargo"></a>
### crates.io

If you have a Rust toolchain, this route builds Rust executables locally.

```sh
cargo install --locked pdks
```

Install only the extensions you need:

```sh
cargo install --locked pdks-claude-code
cargo install --locked pdks-codex
cargo install --locked pdks-antigravity
cargo install --locked pdks-memory
```

Put Cargo's bin directory on PATH. If you already use cargo-binstall, `cargo binstall pdks` fetches
the matching release archive; the same command accepts each extension name. On other targets it can
fall back to compiling source.

<a id="npm"></a>
### npm or pnpm

Use this route for project-local, versioned development dependencies; a Node launcher selects the
packaged Rust executable. Run the install commands from your project root.

```sh
npm install --save-dev polydeukes
```

Install only the extensions you need:

```sh
npm install --save-dev @polydeukes/adapter-claude-code
npm install --save-dev @polydeukes/adapter-codex
npm install --save-dev @polydeukes/adapter-antigravity
npm install --save-dev @polydeukes/memory
```

You can use `pnpm add -D` with the same package names. Keep the extensions you use and commit your
lockfile. Use `npx --no-install pdks` or `pnpm exec pdks` wherever this guide says `pdks`; use
`npx --no-install pdks-claude-code init` or `pnpm exec pdks-claude-code init` for host registration.
A local installation is available through these package-manager commands, not necessarily your
interactive shell's PATH.

Local npm/pnpm registration points at the installed platform executables. Rerun init if you move the
project or switch installation routes. Keep the development dependencies installed wherever those
registered hooks run.

<a id="pypi"></a>
### PyPI

If you manage tools with uv or Python environments, platform wheels install Rust executables.

```sh
uv tool install polydeukes
```

Install only the extensions you need:

```sh
uv tool install polydeukes-claude-code
uv tool install polydeukes-codex
uv tool install polydeukes-antigravity
uv tool install polydeukes-memory
```

Each extension is a separate tool installation. Run `uv tool update-shell` if the tool bin directory
is not on PATH, then start a new shell. Alternatively, install the same names with pip in an
activated virtual environment. Keep that environment available to the registered hook paths. The
Python SDK is a different package, `polydeukes-sdk`.

<a id="verify"></a>
## Verify before connecting an agent

```sh
pdks --version
pdks docs
```

Both commands work without project configuration. If your shell cannot find `pdks`, check the
installation route's bin directory or use `npx --no-install pdks` or `pnpm exec pdks`. If an
extension cannot be found, install that extension and check its directory is on PATH as well.

<a id="next"></a>
## Next steps

- [Your first judgment](../tutorials/first-judgment.md)
- [Connect your host or Git](./connect-surfaces.md)

<a id="releases"></a>
## Direct release archives and upgrades

[GitHub Releases](https://github.com/huskyhoochu/polydeukes/releases) also provide
`<executable>-<target>-v<version>.tar.gz`. Targets are `aarch64-apple-darwin`,
`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, `x86_64-pc-windows-msvc`, and
`aarch64-pc-windows-msvc`. Extract the archive and place its executable on PATH; retain its license
files. Each archive contains one executable, named `<executable>.exe` for the Windows targets.

Upgrade through the package manager you installed with. After upgrading, check `pdks --version`, run
`pdks explain` in the project, and verify a real host call in `.polydeukes/roi.log`. Installed
`pdks docs` describes its executable's build; the website may describe a newer release.

When upgrading from the Node judge or the earlier all-in-one executable, follow
[the migration guide](./migrate-to-rust.md) before replacing hook registrations. See the
[compatibility policy](../reference/compatibility.md) for what may change between versions.
