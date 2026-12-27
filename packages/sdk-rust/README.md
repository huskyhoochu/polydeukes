# `polydeukes-sdk`

**English** · [한국어](./README.ko.md)

Three blocking Rust verbs run a standalone `pdks` and return results as values. The CLI owns
judgment, configuration, telemetry, and memory search.

```sh
cargo add polydeukes-sdk
```

Install `pdks` for macOS arm64, Linux x64, Linux arm64, Windows x64, or Windows arm64 using the
[installation guide](../../docs/how-to/install.md#releases). For a Release download, extract the
`.tar.gz` archive first, then select the extracted executable through `executable` or an absolute
`PATH` directory. The crate runs that file directly and needs neither Node nor an npm installation.

<a id="overview"></a>
## Overview

- `check_covenant(CheckCovenantSpec)` sends generated `CovenantInput` as UTF-8 JSON.
- `check_change_set(CheckChangeSetSpec)` sends a unified diff verbatim.
- Both return `CheckCovenantVerdict`: `Upheld`, `Blocked`, or `Unjudged`.
- `memory_search(MemorySearchSpec)` returns `MemorySearchOutcome`: ranked `Found` hits, `Empty`, or
  `Unavailable`.
- All three accept `executable`, `timeout`, and `spawn`, using `SpawnSpec` and `SpawnOutcome` with
  `Vec<u8>` stdin, stdout, and stderr.

Roots and explicit executable paths resolve from the caller's cwd, preserving executable symlink
spelling. Otherwise the first executable file `pdks` (`pdks.exe` on Windows) in an absolute `PATH`
directory is selected; empty and relative entries are skipped. A selected file's failure never
retries another candidate. `timeout: Option<Duration>` covers communication after spawn, including
pipes retained by descendants after child exit. `None` means no deadline; zero expires after spawn.
Expiry kills and reaps the direct child and ends the caller's pipe collection. Descendants keep
their own lifetimes; detached readers finish when their pipes close.

<a id="examples"></a>
## Examples

Run the example from a configured project root. In a new example project, run `pdks init` first. For
memory queries, also prepare the extension and document collection using the
[memory walkthrough](../../docs/how-to/use-memory.md). Treat an unjudged operation or unavailable
search as a failure to establish a result, not as permission or an empty answer.

```rust
use polydeukes_sdk::{
    CheckCovenantSpec, CheckCovenantVerdict, CovenantInput, FileChange, ToolCall, Tools,
    check_covenant,
};
use std::{path::Path, time::Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let call: ToolCall = ToolCall::builder()
        .name("writeFile")
        .file_change(FileChange::Create {
            path: "src/index.ts".into(),
            post: "export const answer = 42;\n".into(),
        })
        .try_into()?;
    let tools: Tools = Tools::builder()
        .mutating(vec!["writeFile".into()])
        .shell(vec!["exec".into()])
        .command_args(vec!["command".into()])
        .try_into()?;
    let input: CovenantInput = CovenantInput::builder()
        .tool_calls(vec![call])
        .subagent_spawns(vec![])
        .user_messages(vec![])
        .tools(tools)
        .try_into()?;

    let verdict = check_covenant(CheckCovenantSpec {
        repo_root: Path::new("."),
        input: &input,
        enforce: None,
        config_layer: None,
        telemetry_path: None,
        executable: Some(Path::new("/opt/tools/pdks")),
        timeout: Some(Duration::from_secs(30)),
        spawn: None,
    });
    match verdict {
        CheckCovenantVerdict::Upheld { advisories } => println!("upheld: {advisories}"),
        CheckCovenantVerdict::Blocked { reason } => println!("blocked: {reason}"),
        CheckCovenantVerdict::Unjudged { reason } => println!("unjudged: {reason}"),
    }
    Ok(())
}
```

Schema-generated types are `#[non_exhaustive]`. Set every required field on the typify builder
before calling `try_into()?`, even when the value is `vec![]`. Include a `_` arm when matching
`FileChange`, `SessionToolCallAction`, `MemorySearchResultMatchPath`, or `MemorySearchResultTrust`.

Only `Upheld` authorizes the action. Status `0` is `Upheld`, `2` is `Blocked`, and every other
status, signal, or execution failure is `Unjudged`. Enforcement defaults to `Enforce::Block`.
`check_change_set` takes `diff` in place of `input`, with `a/` and `b/` paths relative to
`repo_root`. The API blocks; async hosts use a blocking task.

Memory search runs `pdks memory ...`, which invokes `pdks-memory` on the SDK process's `PATH`.
Follow the [installation guide](../../docs/how-to/install.md) to install the extension. For a local
npm installation, add the project's absolute `node_modules/.bin` directory to `PATH` before starting
the SDK host. If it is missing, search returns `Unavailable` with the reason `pdks` prints.

Memory specs use `root`; search adds `query` and optional `limit: NonZeroU32`. Only a valid empty
search response is `Empty`. Missing memory support, malformed responses, and execution failures are
`Unavailable`; found hits preserve CLI ranking.

For migration, replace reliance on npm discovery with a standalone executable. Custom spawns use
`Vec<u8>` instead of strings for all three streams, preserve stdout bytes for strict search
decoding, and enforce the supplied timeout with `io::ErrorKind::TimedOut` on expiry.

<a id="see-also"></a>
## See also

- [Complete API, evidence, and migration](../../docs/reference/packages/sdk-rust.md)
- [TypeScript SDK](../../docs/reference/packages/sdk-ts.md)

[Installation guide](../../docs/how-to/install.md) ·
[Memory
walkthrough](../../docs/how-to/use-memory.md)
· [Migration](../../docs/how-to/migrate-to-rust.md)
