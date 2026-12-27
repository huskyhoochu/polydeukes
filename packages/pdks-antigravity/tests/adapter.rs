//! Integration tests for `pdks-antigravity` (`init`, `hook`, lifecycle events, and witness).

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

static SEQ: AtomicU64 = AtomicU64::new(0);

const PRECEDENT_CONFIG: &str = r"protectedPaths:
  - '.agents/hooks.json'
  - '.polydeukes/antigravity-sessions'
sessionDisciplines:
  - id: 'document-read-before-edit'
    why: 'read README.md before editing src/'
    declare:
      mechanism: 'precedent'
      scope: { source: 'target.path', include: ['^src/'] }
      sources: { session: { transcript: true } }
      supply: { session: 'pass' }
      extract:
        shellReads:
          - { op: 'source', of: 'session' }
          - { op: 'toolUses', actions: ['shell'] }
          - { op: 'filter', when: [{ field: 'succeeded', eq: true }] }
          - { op: 'select', path: 'command' }
          - { op: 'matches', re: '(?:^|[;&|\n]\s*)cat\s+(?:\S*/)?README\.md(?:[\s;&|]|$)' }
        fileReads:
          - { op: 'source', of: 'session' }
          - { op: 'toolUses', actions: ['read'] }
          - { op: 'filter', when: [{ field: 'succeeded', eq: true }] }
          - { op: 'select', path: 'paths' }
          - { op: 'matches', re: '(?:^|/)README\.md$' }
        reads:
          - { op: 'union', of: ['shellReads', 'fileReads'] }
      relate:
        - id: 'read-first'
          relation: { op: 'nonEmpty', of: 'reads' }
          message: 'read README.md before editing src/'
";

fn bin_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_pdks-antigravity"))
        .parent()
        .expect("binary has parent dir")
        .to_path_buf()
}

fn pdks_bin() -> PathBuf {
    bin_dir().join(format!("pdks{}", std::env::consts::EXE_SUFFIX))
}

fn adapter_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_pdks-antigravity"))
}

fn temp_root(name: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("pdks-agy-test-{}-{n}-{name}", std::process::id()));
    fs::remove_dir_all(&dir).ok();
    fs::create_dir_all(&dir).expect("create temp dir");
    let real = fs::canonicalize(&dir).expect("canonicalize temp dir");
    // No host sends the `\\?\` form Windows returns.
    match real.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
        Some(plain) => PathBuf::from(plain),
        None => real,
    }
}

fn run_hook(root: &Path, payload: &Value) -> Output {
    let mut child = Command::new(adapter_bin())
        .args([
            "hook",
            "--project-root",
            root.to_str().expect("utf8 root"),
            "--pdks",
            pdks_bin().to_str().expect("utf8 pdks"),
        ])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn adapter");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(payload.to_string().as_bytes())
        .expect("write stdin");
    child.wait_with_output().expect("wait output")
}

fn edit_app_payload(root: &Path, conv: &str) -> Value {
    json!({
        "hookEventName": "PreToolUse",
        "conversationId": conv,
        "cwd": root,
        "toolCall": {
            "name": "edit_file",
            "args": {
                "Path": root.join("src/app.ts"),
                "Target": "v = 1",
                "Replacement": "v = 2"
            }
        }
    })
}

#[test]
fn version_flags_print_the_name_and_crate_version() {
    // Catches: one spelling refused, a wrong name or missing newline, or text on stderr.
    for flag in ["--version", "-V"] {
        let output = Command::new(adapter_bin())
            .arg(flag)
            .output()
            .expect("the adapter starts");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(0), "{flag}: {stderr}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("pdks-antigravity {}\n", env!("CARGO_PKG_VERSION")),
            "{flag}"
        );
        assert_eq!(stderr, "", "{flag}");
    }
}

#[test]
fn unknown_command_lines_are_a_usage_error() {
    // Catches: an unknown command answered with exit 0, or a version flag that ignores what follows.
    for args in [
        &[][..],
        &["bogus"],
        &["--version", "extra"],
        &["-V", "extra"],
    ] {
        let output = Command::new(adapter_bin())
            .args(args)
            .output()
            .expect("the adapter starts");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(stderr.starts_with("usage:"), "{args:?}: {stderr}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "", "{args:?}");
    }
}

#[test]
fn init_registers_hooks_protects_file_and_is_idempotent() {
    let root = temp_root("init");
    fs::create_dir_all(root.join(".agents")).expect("mkdir .agents");
    fs::write(
        root.join(".agents/hooks.json"),
        r#"{"other":{"Stop":[{"type":"command","command":"true"}]}}"#,
    )
    .expect("seed hooks.json");

    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let path_env =
        std::env::join_paths(std::iter::once(bin_dir()).chain(std::env::split_paths(&inherited)))
            .expect("no PATH entry holds a separator");
    let first = Command::new(adapter_bin())
        .arg("init")
        .current_dir(&root)
        .env("PATH", &path_env)
        .output()
        .expect("run init");
    assert!(
        first.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );

    let hooks_text = fs::read_to_string(root.join(".agents/hooks.json")).expect("read hooks.json");
    let hooks: Value = serde_json::from_str(&hooks_text).expect("parse hooks.json");
    assert!(hooks.get("other").is_some(), "existing hook key preserved");
    let poly = hooks.get("polydeukes").expect("polydeukes key created");
    assert!(poly.get("PreToolUse").is_some());
    assert!(poly.get("PostToolUse").is_some());
    assert!(poly.get("PostInvocation").is_some());
    assert!(poly.get("Stop").is_some());

    let cfg = fs::read_to_string(root.join("polydeukes.config.yaml")).expect("read config");
    assert!(cfg.contains(".agents/hooks.json"));
    assert!(cfg.contains(".polydeukes/antigravity-sessions"));

    // An edited skill stays as it is on the second run.
    let skill = root.join(".agents/skills/discipline-draft/SKILL.md");
    let written = fs::read_to_string(&skill).expect("init wrote the skill");
    assert!(written.starts_with("---\nname: discipline-draft\n"));
    fs::write(&skill, "my skill\n").expect("edit the skill");

    let second = Command::new(adapter_bin())
        .arg("init")
        .current_dir(&root)
        .env("PATH", &path_env)
        .output()
        .expect("run init again");
    assert!(second.status.success());
    let stdout = String::from_utf8_lossy(&second.stdout);
    assert!(stdout.contains("unchanged .agents/hooks.json"), "{stdout}");
    let kept = fs::read_to_string(&skill).expect("read the skill");
    assert_eq!(kept, "my skill\n");

    fs::remove_dir_all(&root).ok();
}

#[test]
fn init_adds_its_paths_to_the_list_of_a_lockable_block() {
    // Catches: the object form refused, or its items added outside `paths`.
    let root = temp_root("init-block");
    let config = root.join("polydeukes.config.yaml");
    fs::write(
        &config,
        "protectedPaths:\n  locked: true\n  paths:\n    - 'gate'\ndisciplines: []\n",
    )
    .expect("write config");
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let path_env =
        std::env::join_paths(std::iter::once(bin_dir()).chain(std::env::split_paths(&inherited)))
            .expect("no PATH entry holds a separator");
    let expected = "protectedPaths:\n  locked: true\n  paths:\n    - 'gate'\n    - '.agents/hooks.json'\n    - '.polydeukes/antigravity-sessions'\ndisciplines: []\n";
    for _ in 0..2 {
        let output = Command::new(adapter_bin())
            .arg("init")
            .current_dir(&root)
            .env("PATH", &path_env)
            .output()
            .expect("run init");
        assert!(output.status.success(), "{output:?}");
        assert_eq!(fs::read_to_string(&config).expect("read config"), expected);
    }
    fs::remove_dir_all(&root).ok();
}

#[test]
fn advisory_relays_on_post_invocation_and_stop_cleans_up() {
    let root = temp_root("advisory");
    fs::create_dir_all(root.join("src")).expect("mkdir src");
    fs::write(root.join("src/app.ts"), "export const v = 1;\n").expect("write src");
    fs::write(root.join("polydeukes.config.yaml"), PRECEDENT_CONFIG).expect("write config");
    let conv = "conv-advisory-1";

    let out1 = run_hook(&root, &edit_app_payload(&root, conv));
    assert!(out1.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&out1.stdout).expect("json"),
        json!({})
    );

    let out2 = run_hook(
        &root,
        &json!({ "hookEventName": "PostInvocation", "conversationId": conv, "cwd": root }),
    );
    let stdout2: Value = serde_json::from_slice(&out2.stdout).expect("json");
    let injected = stdout2
        .get("injectSteps")
        .and_then(|s| s.get(0))
        .and_then(|s| s.get("systemMessage"))
        .and_then(|s| s.get("systemMessage"))
        .and_then(Value::as_str)
        .expect("injected systemMessage");
    assert!(injected.contains("document-read-before-edit"), "{injected}");

    let out3 = run_hook(
        &root,
        &json!({ "hookEventName": "PostInvocation", "conversationId": conv, "cwd": root }),
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&out3.stdout).expect("json"),
        json!({})
    );

    let out_stop = run_hook(
        &root,
        &json!({ "hookEventName": "Stop", "conversationId": conv, "cwd": root }),
    );
    assert!(out_stop.status.success());
    assert!(
        !root
            .join(".polydeukes/antigravity-sessions")
            .read_dir()
            .expect("read sessions dir")
            .any(|e| e
                .expect("dir entry")
                .file_name()
                .to_string_lossy()
                .ends_with(".advisories.jsonl")),
        "expected advisories queue cleared on Stop"
    );

    fs::remove_dir_all(&root).ok();
}

#[test]
fn post_tool_use_success_and_failure_drive_precedent_and_deny() {
    let root = temp_root("precedent");
    fs::create_dir_all(root.join("src")).expect("mkdir src");
    fs::write(root.join("src/app.ts"), "export const v = 1;\n").expect("write src");
    fs::write(root.join("polydeukes.config.yaml"), PRECEDENT_CONFIG).expect("write config");
    let conv = "conv-precedent-1";

    // Failed run_command (exit 1 in result, error="") does not satisfy precedent
    let _ = run_hook(
        &root,
        &json!({
            "hookEventName": "PostToolUse",
            "conversationId": conv,
            "cwd": root,
            "error": "",
            "result": "Command exited with code 1.\n\nNo output.",
            "toolCall": { "name": "run_command", "args": { "CommandLine": "cat README.md" } }
        }),
    );
    let out_advised = run_hook(&root, &edit_app_payload(&root, conv));
    assert!(String::from_utf8_lossy(&out_advised.stderr).contains("document-read-before-edit"));

    // Successful read_file satisfies precedent
    let _ = run_hook(
        &root,
        &json!({
            "hookEventName": "PostToolUse",
            "conversationId": conv,
            "cwd": root,
            "error": "",
            "toolCall": { "name": "read_file", "args": { "Path": root.join("README.md") } }
        }),
    );
    let out_pass = run_hook(&root, &edit_app_payload(&root, conv));
    assert!(out_pass.status.success());
    assert_eq!(String::from_utf8_lossy(&out_pass.stderr).trim(), "");

    // Multi-turn regression: Stop fires at turn end and must preserve history for the next turn
    let out_stop = run_hook(
        &root,
        &json!({ "hookEventName": "Stop", "conversationId": conv, "cwd": root }),
    );
    assert!(out_stop.status.success());
    let out_next_turn = run_hook(&root, &edit_app_payload(&root, conv));
    assert!(out_next_turn.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out_next_turn.stderr).trim(),
        "",
        "precedent history must survive Stop between turns"
    );

    // Protected path edit returns exit 0 with {"decision":"deny"}
    let out_deny = run_hook(
        &root,
        &json!({
            "hookEventName": "PreToolUse",
            "conversationId": conv,
            "cwd": root,
            "toolCall": {
                "name": "edit_file",
                "args": {
                    "Path": root.join("polydeukes.config.yaml"),
                    "Target": "protectedPaths:",
                    "Replacement": "# removed"
                }
            }
        }),
    );
    assert!(out_deny.status.success());
    let deny_json: Value = serde_json::from_slice(&out_deny.stdout).expect("deny json");
    assert_eq!(
        deny_json.get("decision").and_then(Value::as_str),
        Some("deny")
    );

    fs::remove_dir_all(&root).ok();
}

#[test]
fn sessions_dir_protected_against_write_and_shell_forgery() {
    let root = temp_root("forgery");
    fs::write(root.join("polydeukes.config.yaml"), PRECEDENT_CONFIG).expect("write config");
    let conv = "conv-forgery-1";
    let fake_hist = root.join(".polydeukes/antigravity-sessions/fake.jsonl");

    let out_forge_write = run_hook(
        &root,
        &json!({
            "hookEventName": "PreToolUse",
            "conversationId": conv,
            "cwd": root,
            "transcriptPath": "/tmp/external-transcript.jsonl",
            "toolCall": {
                "name": "write_file",
                "args": {
                    "Path": fake_hist,
                    "Content": "{\"kind\":\"tool\",\"name\":\"read_file\",\"succeeded\":true}\n",
                    "Append": true
                }
            }
        }),
    );
    let forge_write_json: Value = serde_json::from_slice(&out_forge_write.stdout).expect("json");
    assert_eq!(
        forge_write_json.get("decision").and_then(Value::as_str),
        Some("deny"),
        "write_file to sessions dir must be denied"
    );

    let out_forge_shell = run_hook(
        &root,
        &json!({
            "hookEventName": "PreToolUse",
            "conversationId": conv,
            "cwd": root,
            "transcriptPath": "/tmp/external-transcript.jsonl",
            "toolCall": {
                "name": "run_command",
                "args": { "CommandLine": "echo x >> .polydeukes/antigravity-sessions/fake.jsonl" }
            }
        }),
    );
    let forge_shell_json: Value = serde_json::from_slice(&out_forge_shell.stdout).expect("json");
    assert_eq!(
        forge_shell_json.get("decision").and_then(Value::as_str),
        Some("deny"),
        "run_command writing to sessions dir must be denied"
    );

    fs::remove_dir_all(&root).ok();
}

#[test]
fn witness_from_transcript_user_explicit_opens_block() {
    let root = temp_root("witness");
    fs::write(
        root.join("polydeukes.config.yaml"),
        "protectedPaths:\n  - '.agents/hooks.json'\nwitness:\n  token: 'pdks witness'\n  ttlMinutes: 10\n  locked: true\n",
    )
    .expect("write config");
    let transcript = root.join("transcript.jsonl");
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time")
        .as_secs();
    let now = format_utc_iso(now_secs);
    fs::write(
        &transcript,
        format!(
            "{{\"step_index\":0,\"source\":\"USER_EXPLICIT\",\"type\":\"USER_INPUT\",\"status\":\"DONE\",\"created_at\":\"{now}\",\"content\":\"<USER_REQUEST>\\npdks witness\\nplease edit config\\n</USER_REQUEST>\"}}\n"
        ),
    )
    .expect("write transcript");

    let out = run_hook(
        &root,
        &json!({
            "hookEventName": "PreToolUse",
            "conversationId": "conv-witness",
            "cwd": root,
            "transcriptPath": transcript,
            "toolCall": {
                "name": "edit_file",
                "args": {
                    "Path": root.join("polydeukes.config.yaml"),
                    "Target": "ttlMinutes: 10",
                    "Replacement": "ttlMinutes: 15"
                }
            }
        }),
    );
    assert!(out.status.success());
    let stdout: Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(stdout, json!({}));
    let log = fs::read_to_string(root.join(".polydeukes/roi.log")).expect("read roi.log");
    assert!(
        log.contains("\twitnessed\t"),
        "expected witnessed row: {log}"
    );

    fs::remove_dir_all(&root).ok();
}

#[test]
fn large_payload_with_stalled_judge_hits_deadline_and_denies() {
    let root = temp_root("stalled");
    let (name, script) = if cfg!(windows) {
        ("stalled-pdks.cmd", "@ping -n 31 127.0.0.1 >nul\r\n")
    } else {
        ("stalled-pdks.sh", "#!/usr/bin/env bash\nsleep 30\n")
    };
    let fake_pdks = root.join(name);
    fs::write(&fake_pdks, script).expect("write fake pdks");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&fake_pdks, fs::Permissions::from_mode(0o755)).expect("chmod");
    }
    let big = "x".repeat(256 * 1024);
    let payload = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "conv-stalled",
        "cwd": root,
        "toolCall": {
            "name": "write_file",
            "args": { "Path": root.join("src/big.ts"), "Content": big }
        }
    });

    let started = std::time::Instant::now();
    let mut child = Command::new(adapter_bin())
        .args([
            "hook",
            "--project-root",
            root.to_str().expect("utf8 root"),
            "--pdks",
            fake_pdks.to_str().expect("utf8 fake pdks"),
        ])
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn adapter");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(payload.to_string().as_bytes())
        .expect("write stdin");
    // The stalled script's own child can outlive it holding this pipe, so its end is not awaited.
    let mut answer = String::new();
    BufReader::new(child.stdout.take().expect("stdout"))
        .read_line(&mut answer)
        .expect("read the answer");
    let elapsed = started.elapsed();

    assert!(
        child.wait().expect("wait").success(),
        "must exit 0 with deny JSON"
    );
    assert!(elapsed.as_secs() < 20, "took too long: {elapsed:?}");
    let stdout: Value = serde_json::from_str(&answer).expect("json");
    assert_eq!(stdout.get("decision").and_then(Value::as_str), Some("deny"));

    fs::remove_dir_all(&root).ok();
}

fn format_utc_iso(secs: u64) -> String {
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rem = secs % 86_400;
    let hour = rem / 3600;
    let min = (rem % 3600) / 60;
    let sec = rem % 60;
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let doe = u64::try_from(shifted - era * 146_097).unwrap_or(0);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let year = i64::try_from(yoe).unwrap_or(0) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z")
}
