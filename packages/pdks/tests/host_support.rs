//! Process-level tests for `pdks explain` host-support reporting.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn pdks_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_pdks"))
}

fn temp_root(name: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "pdks-host-support-{}-{n}-{name}",
        std::process::id()
    ));
    fs::remove_dir_all(&dir).ok();
    fs::create_dir_all(&dir).expect("create temp dir");
    fs::canonicalize(&dir).expect("canonicalize temp dir")
}

const HOST_MATRIX_CONFIG: &str = r"disciplines:
  - id: 'need-success-only'
    why: 'checks call success evidence'
    declare:
      mechanism: 'precedent'
      scope: { source: 'target.path', include: ['^src/'] }
      sources: { session: { transcript: true } }
      supply: { session: 'pass' }
      extract:
        calls:
          - { op: 'source', of: 'session' }
          - { op: 'toolUses', actions: ['shell'] }
          - { op: 'filter', when: [{ field: 'succeeded', eq: true }] }
      relate:
        - id: 'ok'
          relation: { op: 'nonEmpty', of: 'calls' }
          message: 'run shell first'
  - id: 'need-read-and-spawn'
    why: 'checks read and spawn evidence'
    declare:
      mechanism: 'precedent'
      scope: { source: 'target.path', include: ['^src/'] }
      sources: { session: { transcript: true } }
      supply: { session: 'pass' }
      extract:
        reads:
          - { op: 'source', of: 'session' }
          - { op: 'toolUses', actions: ['read'] }
        spawns:
          - { op: 'source', of: 'session' }
          - { op: 'toolUses' }
          - { op: 'filter', when: [{ field: 'role', eq: 'writer' }] }
        both:
          - { op: 'union', of: ['reads', 'spawns'] }
      relate:
        - id: 'ok'
          relation: { op: 'nonEmpty', of: 'both' }
          message: 'read or spawn first'
  - id: 'need-actor'
    why: 'checks actor evidence'
    declare:
      mechanism: 'actor-scope'
      scope: { source: 'command' }
      extract:
        sub:
          - { op: 'source', of: 'actor' }
          - { op: 'select', path: 'agentType' }
      relate:
        - id: 'main-only'
          relation: { op: 'empty', of: 'sub' }
          message: 'main session only'
";

#[test]
fn explain_compares_measured_three_hosts_across_supported_partial_and_unsupported() {
    let root = temp_root("matrix");
    fs::write(root.join("polydeukes.config.yaml"), HOST_MATRIX_CONFIG).expect("write config");

    let out = Command::new(pdks_bin())
        .arg("explain")
        .current_dir(&root)
        .output()
        .expect("run explain");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);

    // call_success only: claude-code supported, codex partial, antigravity supported
    assert!(
        stdout.contains("claude-code@2.1.325: supported · codex@0.172.0: partial (call-success: apply_patch only, Bash omits succeeded) · antigravity@1.6.2: supported"),
        "{stdout}"
    );
    // read + spawn: claude-code supported, codex unsupported (both reasons), antigravity supported
    assert!(
        stdout.contains(
            "codex@0.172.0: unsupported (action:read not supplied; action:spawn not supplied)"
        ),
        "{stdout}"
    );
    // actor: claude-code supported, codex unsupported, antigravity unsupported
    assert!(
        stdout.contains("claude-code@2.1.325: supported · codex@0.172.0: unsupported (actor not supplied) · antigravity@1.6.2: unsupported (actor not supplied)"),
        "{stdout}"
    );
    assert!(!root.join(".polydeukes").exists(), "explain wrote no files");

    fs::remove_dir_all(&root).ok();
}

#[test]
fn explain_host_flag_marks_unmeasured_version_and_bare_host_name_as_unverified() {
    let root = temp_root("unverified");
    fs::write(root.join("polydeukes.config.yaml"), HOST_MATRIX_CONFIG).expect("write config");

    let out = Command::new(pdks_bin())
        .args([
            "explain",
            "--host",
            "claude-code@2.9.0",
            "--host",
            "codex",
            "--host",
            "antigravity@1.6.2",
        ])
        .current_dir(&root)
        .output()
        .expect("run explain --host");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        stdout.contains("claude-code@2.9.0: unverified (no measurement for claude-code@2.9.0)"),
        "{stdout}"
    );
    assert!(
        stdout.contains("codex: unverified (no measurement for codex)"),
        "{stdout}"
    );
    assert!(stdout.contains("antigravity@1.6.2: supported"), "{stdout}");
    assert!(
        stdout.contains("antigravity@1.6.2: unsupported (actor not supplied)"),
        "{stdout}"
    );

    fs::remove_dir_all(&root).ok();
}

#[test]
fn explain_rejects_missing_or_invalid_host_flag_value() {
    let root = temp_root("bad-flag");
    fs::write(root.join("polydeukes.config.yaml"), HOST_MATRIX_CONFIG).expect("write config");

    for bad in [&["explain", "--host"][..], &["explain", "--unknown"][..]] {
        let out = Command::new(pdks_bin())
            .args(bad)
            .current_dir(&root)
            .output()
            .expect("run explain");
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(String::from_utf8_lossy(&out.stdout), "");
    }

    fs::remove_dir_all(&root).ok();
}

#[test]
fn explain_detects_keyby_succeeded_tool_names_and_read_shell_fallback() {
    let root = temp_root("edge-cases");
    fs::write(
        root.join("polydeukes.config.yaml"),
        r"disciplines:
  - id: 'keyby-succeeded'
    why: 'keys by succeeded field'
    declare:
      mechanism: 'precedent'
      scope: { source: 'target.path', include: ['^src/'] }
      sources: { session: { transcript: true } }
      supply: { session: 'pass' }
      extract:
        keys:
          - { op: 'source', of: 'session' }
          - { op: 'toolUses', actions: ['shell'] }
          - { op: 'keyBy', field: 'succeeded' }
      relate:
        - id: 'ok'
          relation: { op: 'nonEmpty', of: 'keys' }
          message: 'need succeeded shell'
  - id: 'host-specific-tool-name'
    why: 'names a Claude-only tool'
    declare:
      mechanism: 'precedent'
      scope: { source: 'target.path', include: ['^src/'] }
      sources: { session: { transcript: true } }
      supply: { session: 'pass' }
      extract:
        reads:
          - { op: 'source', of: 'session' }
          - { op: 'toolUses', names: ['Read'] }
      relate:
        - id: 'ok'
          relation: { op: 'nonEmpty', of: 'reads' }
          message: 'read first'
  - id: 'read-or-shell-fallback'
    why: 'allows read or shell'
    declare:
      mechanism: 'precedent'
      scope: { source: 'target.path', include: ['^src/'] }
      sources: { session: { transcript: true } }
      supply: { session: 'pass' }
      extract:
        reads:
          - { op: 'source', of: 'session' }
          - { op: 'toolUses', actions: ['read', 'shell'] }
      relate:
        - id: 'ok'
          relation: { op: 'nonEmpty', of: 'reads' }
          message: 'read or shell first'
",
    )
    .expect("write config");

    let out = Command::new(pdks_bin())
        .arg("explain")
        .current_dir(&root)
        .output()
        .expect("run explain");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        stdout.contains(
            "codex@0.172.0: partial (call-success: apply_patch only, Bash omits succeeded)"
        ),
        "keyBy(succeeded) must be partial on codex:\n{stdout}"
    );
    assert!(
        stdout.contains("antigravity@1.6.2: unsupported (tool names not supplied: Read)"),
        "names:['Read'] must be unsupported on antigravity:\n{stdout}"
    );
    assert!(
        stdout.contains(
            "codex@0.172.0: partial (action:read not supplied; shell fallback available)"
        ),
        "actions:['read','shell'] must be partial on codex:\n{stdout}"
    );

    fs::remove_dir_all(&root).ok();
}
