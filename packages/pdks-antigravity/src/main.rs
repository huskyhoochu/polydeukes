//! The Antigravity adapter: `init` registers `.agents/hooks.json` hooks, `hook` judges
//! `PreToolUse` calls, records `PostToolUse` history, relays advisories on `PostInvocation`,
//! and cleans up on `Stop`.

mod evidence;
mod file_change;
mod hook;
mod init;
mod paths;
mod translate;

use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: pdks-antigravity init | pdks-antigravity hook --project-root <absolute-path> --pdks <absolute-path> | pdks-antigravity --version";

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().collect();
    let rest: Vec<&OsStr> = args.iter().skip(1).map(OsString::as_os_str).collect();
    match rest.as_slice() {
        [flag] if *flag == "--version" || *flag == "-V" => {
            let mut stdout = std::io::stdout().lock();
            #[expect(
                clippy::let_underscore_must_use,
                reason = "stdout delivery is best-effort"
            )]
            let _ = writeln!(stdout, "pdks-antigravity {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        [command] if *command == "init" => init::run(args.first().map(OsString::as_os_str)),
        [command, root_flag, root, pdks_flag, pdks]
            if *command == "hook"
                && *root_flag == "--project-root"
                && *pdks_flag == "--pdks"
                && Path::new(root).is_absolute()
                && Path::new(pdks).is_absolute() =>
        {
            hook::run(Path::new(root), Path::new(pdks))
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
