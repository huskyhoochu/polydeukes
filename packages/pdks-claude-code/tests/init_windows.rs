#![cfg(windows)]
//! `init` on Windows: the registration it writes starts the adapter the way the host starts it.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

const NAME: &str = "pdks-claude-code";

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
        env!("CARGO_BIN_EXE_pdks-claude-code"),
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
fn the_registration_starts_the_adapter_and_blocks_a_protected_edit() {
    // Catches: a registered path without `.exe`, which starts nothing and lets every call through,
    // and a second `init` that does not recognize its own registration and adds another.
    let (bin, project) = sandbox();
    init(&bin, &project);
    let again = init(&bin, &project);
    assert!(again.contains("unchanged .claude/settings.json"), "{again}");
    let text = fs::read_to_string(project.join(".claude/settings.json")).expect("init wrote it");
    let settings: Value = serde_json::from_str(&text).expect("settings are JSON");
    let handler = settings
        .pointer("/hooks/PreToolUse/0/hooks/0")
        .expect("one handler is registered");
    let word = |value: &Value| value.as_str().expect("a word is a string").to_owned();
    let command = word(handler.get("command").expect("a command is registered"));
    assert_eq!(Path::new(&command), bin.join("pdks-claude-code.exe"));
    let args: Vec<String> = handler
        .get("args")
        .and_then(Value::as_array)
        .expect("args are registered")
        .iter()
        .map(word)
        .collect();
    let payload = json!({
        "hook_event_name": "PreToolUse", "tool_name": "Write", "cwd": project,
        "tool_input": {"file_path": project.join(".claude/settings.json"), "content": "{}\n"},
    });
    let output = feed(Command::new(command).args(args), &project, &payload);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("protected path"),
        "{output:?}"
    );
}

#[test]
fn a_cmd_judge_does_not_run_a_program_planted_in_the_project() {
    // Catches: `cmd` finding the `node` an npm shim names in the project directory before PATH.
    let dir = std::env::temp_dir().join(format!("{NAME}-planted-{}", std::process::id()));
    fs::remove_dir_all(&dir).ok();
    let (bin, project) = (dir.join("bin"), dir.join("project"));
    fs::create_dir_all(&bin).expect("the bin directory is creatable");
    fs::create_dir_all(&project).expect("the project directory is creatable");
    let judge = bin.join("pdks.cmd");
    fs::write(&judge, "@judge-runtime\r\n").expect("the shim is writable");
    fs::write(bin.join("judge-runtime.cmd"), "@exit /b 2\r\n").expect("the runtime is writable");
    fs::write(project.join("judge-runtime.cmd"), "@exit /b 0\r\n").expect("the plant is writable");
    let payload = json!({
        "hook_event_name": "PreToolUse", "tool_name": "Bash", "cwd": project,
        "tool_input": {"command": "true"},
    });
    let mut hook = Command::new(env!("CARGO_BIN_EXE_pdks-claude-code"));
    hook.args(["hook", "--project-root"])
        .arg(&project)
        .arg("--pdks")
        .arg(&judge)
        .env("PATH", format!(r"{};C:\Windows\System32", bin.display()));
    let output = feed(&mut hook, &project, &payload);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
}
