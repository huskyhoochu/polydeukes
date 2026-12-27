#![cfg(windows)]
//! `init` on Windows: the registration it writes starts the adapter the way the host starts it.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

const NAME: &str = "pdks-codex";

fn judge() -> PathBuf {
    let status = Command::new(env!("CARGO"))
        .args(["build", "-p", "pdks"])
        .status()
        .expect("cargo starts");
    assert!(status.success(), "building pdks failed");
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| repo.join("target"), |dir| repo.join(dir));
    output.join("debug/pdks.exe")
}

/// A sandbox whose names hold a space and a `&`, characters `cmd` splits a bare word at.
fn sandbox() -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("{NAME} init & {}", std::process::id()));
    fs::remove_dir_all(&dir).ok();
    let bin = dir.join("bin");
    let project = dir.join("project");
    fs::create_dir_all(&bin).expect("the bin directory is creatable");
    fs::create_dir_all(&project).expect("the project directory is creatable");
    fs::copy(judge(), bin.join("pdks.exe")).expect("the judge is copyable");
    fs::copy(
        env!("CARGO_BIN_EXE_pdks-codex"),
        bin.join(format!("{NAME}.exe")),
    )
    .expect("the adapter is copyable");
    (bin, project)
}

fn init(bin: &Path, project: &Path) -> String {
    let output = Command::new(r"C:\Windows\System32\cmd.exe")
        .args(["/c", NAME, "init"])
        .env("PATH", bin)
        .current_dir(project)
        .output()
        .expect("cmd starts");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn feed(command: &mut Command, project: &Path, payload: &Value) -> Output {
    let mut child = command
        .current_dir(project)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the registered command starts");
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(payload.to_string().as_bytes())
        .expect("stdin is writable");
    child.wait_with_output().expect("the hook finishes")
}

#[test]
fn the_registration_runs_through_cmd_and_powershell_and_blocks_a_protected_edit() {
    // Catches: quoting one of the shells does not read, which starts nothing and lets every call through, and
    // a second `init` that does not recognize its own registration and adds another.
    use std::os::windows::process::CommandExt;

    let (bin, project) = sandbox();
    init(&bin, &project);
    let again = init(&bin, &project);
    assert!(again.contains("unchanged .codex/hooks.json"), "{again}");
    let text = fs::read_to_string(project.join(".codex/hooks.json")).expect("init wrote it");
    let hooks: Value = serde_json::from_str(&text).expect("hooks are JSON");
    let command = hooks
        .pointer("/hooks/PreToolUse/0/hooks/0/command")
        .and_then(Value::as_str)
        .expect("one command is registered");
    let patch =
        "*** Begin Patch\n*** Add File: .codex/config.toml\n+model = \"x\"\n*** End Patch\n";
    let payload = json!({
        "hook_event_name": "PreToolUse", "tool_name": "apply_patch", "cwd": project,
        "session_id": "s-1", "turn_id": "t-1", "tool_use_id": "u-1",
        "tool_input": {"command": patch},
    });
    let mut cmd = Command::new("cmd");
    cmd.raw_arg(format!("/C \"{command}\""));
    // PowerShell reduces a failure to 1, so Codex appends the lines that restore the exit code.
    let mut powershell = Command::new("powershell");
    powershell.args(["-NoProfile", "-Command"]).arg(format!(
        "{command}\nif ($?) {{ exit 0 }}\nif ($LASTEXITCODE) {{ exit $LASTEXITCODE }}\nexit 1"
    ));
    for shell in [&mut cmd, &mut powershell] {
        let output = feed(shell, &project, &payload);
        assert_eq!(output.status.code(), Some(2), "{shell:?}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("protected path"),
            "{shell:?}: {output:?}"
        );
    }
}
