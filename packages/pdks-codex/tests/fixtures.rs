mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the crate sits two levels below the repository root")
        .to_path_buf()
}

#[test]
fn adapter_conformance_cases_pass() {
    let repo = repo_root();
    let command = serde_json::json!([
        env!("CARGO_BIN_EXE_pdks-codex"),
        "hook",
        "--project-root",
        "@@ROOT@@",
        "--pdks",
        common::judge().to_string_lossy(),
    ]);
    let output = Command::new("node")
        .arg(repo.join("scripts/verify-adapter-fixtures.mjs"))
        .args(["--command", &command.to_string()])
        .args(["--cases-dir", "conformance/adapter/codex"])
        .current_dir(&repo)
        .output()
        .expect("node starts the fixture runner");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("95 adapter fixture cases passed."),
        "expected `95 adapter fixture cases passed.`\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
}
