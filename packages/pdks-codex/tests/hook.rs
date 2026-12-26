#![cfg(unix)]
#![expect(
    clippy::indexing_slicing,
    reason = "serde_json::Value indexing yields Null for a missing key and the assertions fail loudly"
)]
// Process-level tests of `pdks-codex hook`. The judge is a shell script passed as `--pdks`; it
// records its argv, working directory and stdin in a directory outside the project root, so a
// file left inside the root is always something the adapter wrote.

#[cfg(not(target_os = "macos"))]
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
#[cfg(not(target_os = "macos"))]
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const ADAPTER: &str = env!("CARGO_BIN_EXE_pdks-codex");
const SHELL_TOOL: &str = "Bash";
const PATCH_TOOL: &str = "apply_patch";
const BASE_ARGV: &str = "covenant\ncheck\n--enforce\nblock\n";
const SESSION: &str = "s1";

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn digest(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 15])
        .map(|nibble| char::from_digit(u32::from(nibble), 16).expect("a nibble is a hex digit"))
        .collect()
}

fn write_evidence(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().expect("an evidence file has a parent"))
        .expect("the sessions directory is creatable");
    fs::write(path, contents).expect("the evidence file is writable");
}

struct Sandbox {
    dir: PathBuf,
    root: PathBuf,
    record: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let raw = std::env::temp_dir().join(format!(
            "pdks-codex-hook-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(raw.join("project")).expect("the project directory is creatable");
        fs::create_dir_all(raw.join("record")).expect("the record directory is creatable");
        // The adapter and the fake judge both see the physical path, so compare against it.
        let dir = fs::canonicalize(&raw).expect("the sandbox is canonicalizable");
        Self {
            root: dir.join("project"),
            record: dir.join("record"),
            dir,
        }
    }

    fn script(&self, name: &str, body: &str) -> PathBuf {
        let path = self.dir.join(name);
        // A concurrent fork could inherit a writable descriptor until exec, making
        // Linux reject the script with ETXTBSY. Only the writer child opens it.
        let status = Command::new("/bin/sh")
            .args(["-c", "printf '%s\\n' \"$2\" > \"$1\"", "sh"])
            .arg(&path)
            .arg(format!("#!/bin/sh\n{body}"))
            .status()
            .expect("the script writer starts");
        assert!(
            status.success(),
            "writing {} failed: {status}",
            path.display()
        );
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
            .expect("the script is chmod-able");
        path
    }

    // A judge that records what it was given, then runs `tail`.
    fn judge(&self, tail: &str) -> PathBuf {
        let record = self.record.display();
        self.script(
            "judge",
            &format!(
                "printf '%s\\n' \"$@\" > '{record}/argv'\npwd > '{record}/cwd'\ncat > '{record}/stdin'\n{tail}"
            ),
        )
    }

    fn run(&self, args: &[&str], stdin: &str) -> Output {
        let mut child = Command::new(ADAPTER)
            .args(args)
            .current_dir(&self.root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the adapter starts");
        // An adapter that exits before reading closes the pipe; that is not a test error.
        child
            .stdin
            .take()
            .expect("stdin is piped")
            .write_all(stdin.as_bytes())
            .ok();
        child.wait_with_output().expect("the adapter finishes")
    }

    fn hook(&self, pdks: &Path, stdin: &str) -> Output {
        let root = self.root.to_string_lossy().into_owned();
        let pdks = pdks.to_string_lossy().into_owned();
        self.run(&["hook", "--project-root", &root, "--pdks", &pdks], stdin)
    }

    fn recorded(&self, file: &str) -> String {
        fs::read_to_string(self.record.join(file)).expect("the judge recorded this file")
    }

    fn judge_ran(&self) -> bool {
        self.record.join("argv").exists()
    }

    fn ir(&self) -> Value {
        serde_json::from_str(&self.recorded("stdin")).expect("stdin is one JSON document")
    }

    fn evidence_for(&self, id_text: &str) -> PathBuf {
        self.root
            .join(".polydeukes/codex-sessions")
            .join(format!("{}.jsonl", digest(id_text)))
    }

    fn agent_evidence_for(&self, session: &str, agent: &str) -> PathBuf {
        self.root.join(".polydeukes/codex-sessions").join(format!(
            "{}-{}.jsonl",
            digest(session),
            digest(agent)
        ))
    }

    fn evidence(&self) -> PathBuf {
        self.evidence_for(SESSION)
    }

    fn seed(&self, id_text: &str, contents: &str) {
        write_evidence(&self.evidence_for(id_text), contents);
    }

    fn seed_agent(&self, session: &str, agent: &str, contents: &str) {
        write_evidence(&self.agent_evidence_for(session, agent), contents);
    }

    fn base(&self, event: &str) -> Value {
        json!({"hook_event_name": event, "session_id": SESSION, "cwd": self.root})
    }

    fn post(&self, tool: &str, input: Value) -> Value {
        let mut payload = self.base("PostToolUse");
        payload["tool_name"] = json!(tool);
        payload["tool_input"] = input;
        payload
    }

    fn pre_bash(&self, command: &str) -> Value {
        let mut payload = self.base("PreToolUse");
        payload["tool_name"] = json!(SHELL_TOOL);
        payload["tool_input"] = json!({"command": command});
        payload
    }

    fn pre(&self) -> String {
        self.pre_bash("ls").to_string()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        // Cleanup failure leaves a temp directory behind and nothing else.
        #[expect(
            clippy::let_underscore_must_use,
            reason = "temp-dir removal is best effort"
        )]
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn out(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn err(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("the directory is readable")
        .map(|entry| {
            entry
                .expect("an entry is readable")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

fn tool_line(command: &str, suffix: &str) -> String {
    format!(r#"{{"kind":"tool","name":"{SHELL_TOOL}","args":{{"command":"{command}"}}{suffix}}}"#)
}

fn patch_line(command: &str, suffix: &str) -> String {
    format!(r#"{{"kind":"tool","name":"{PATCH_TOOL}","args":{{"command":"{command}"}}{suffix}}}"#)
}

// A judge that exits 2 after recording; a call that wrongly reaches it fails the exit-0 check.
fn assert_recorded_silently(sandbox: &Sandbox, output: &Output) {
    assert_eq!(output.status.code(), Some(0), "stderr: {}", err(output));
    assert_eq!(out(output), "");
    assert_eq!(err(output), "");
    assert!(!sandbox.judge_ran());
}

fn assert_input_failure(sandbox: &Sandbox, output: &Output, status: i32, label: &str) {
    assert_eq!(
        output.status.code(),
        Some(status),
        "{label}: {}",
        err(output)
    );
    assert_eq!(
        sandbox.recorded("argv"),
        format!("{BASE_ARGV}--input-failure\n"),
        "{label}"
    );
    let failure = sandbox.ir();
    assert!(
        failure["reason"].as_str().is_some_and(|r| !r.is_empty()),
        "{label}: stdin {failure}"
    );
}

mod post_tool_use {
    use super::*;

    #[test]
    fn appends_one_tool_line_under_the_hashed_session_name_and_stays_silent() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 2");
        let id = "../../host/session:one";
        let mut payload = sandbox.post(SHELL_TOOL, json!({"command": "pwd"}));
        payload["session_id"] = json!(id);
        payload["tool_response"] = json!({"output": "not recorded"});
        let output = sandbox.hook(&judge, &payload.to_string());
        // Catches: a raw session id as the file name (path traversal out of the sessions
        // directory), a stray key such as the tool response in the line, a judge spawned for an
        // observe-only event, output the host would read as a response, or any other file under
        // `.polydeukes`.
        assert_recorded_silently(&sandbox, &output);
        assert_eq!(
            fs::read_to_string(sandbox.evidence_for(id)).expect("the evidence file exists"),
            format!("{}\n", tool_line("pwd", ""))
        );
        assert_eq!(
            names(&sandbox.root.join(".polydeukes")),
            vec!["codex-sessions".to_owned()]
        );
        assert_eq!(
            names(&sandbox.root.join(".polydeukes/codex-sessions")),
            vec![format!("{}.jsonl", digest(id))]
        );
    }

    #[test]
    fn succeeded_is_recorded_only_when_success_is_a_boolean() {
        let cases = [
            (Some(json!(true)), r#","succeeded":true"#),
            (Some(json!(false)), r#","succeeded":false"#),
            (Some(json!("yes")), ""),
            (Some(json!(1)), ""),
            (Some(json!(null)), ""),
            (None, ""),
        ];
        for (success, suffix) in cases {
            let sandbox = Sandbox::new();
            let judge = sandbox.judge("exit 2");
            let mut payload = sandbox.post(SHELL_TOOL, json!({"command": "pwd"}));
            if let Some(value) = &success {
                payload["success"] = value.clone();
            }
            let output = sandbox.hook(&judge, &payload.to_string());
            // Catches: inventing success for an absent flag, coercing a truthy non-boolean into
            // `true`, or dropping a real `false` (a failed call recorded as a clean precedent).
            assert_eq!(output.status.code(), Some(0), "success: {success:?}");
            assert_eq!(
                fs::read_to_string(sandbox.evidence()).expect("the evidence file exists"),
                format!("{}\n", tool_line("pwd", suffix)),
                "success: {success:?}"
            );
        }
    }

    #[test]
    fn two_events_append_in_order_without_touching_the_first_line() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 2");
        sandbox.hook(
            &judge,
            &sandbox
                .post(SHELL_TOOL, json!({"command": "pwd"}))
                .to_string(),
        );
        sandbox.hook(
            &judge,
            &sandbox
                .post(PATCH_TOOL, json!({"command": "patch"}))
                .to_string(),
        );
        // Catches: truncating the file on each event (history lost), or prepending.
        let second =
            format!(r#"{{"kind":"tool","name":"{PATCH_TOOL}","args":{{"command":"patch"}}}}"#);
        assert_eq!(
            fs::read_to_string(sandbox.evidence()).expect("the evidence file exists"),
            format!("{}\n{second}\n", tool_line("pwd", ""))
        );
    }

    #[test]
    fn an_agent_event_writes_under_the_session_and_agent_hashes() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 2");
        let session = "../../host/s:1";
        let agent = "../agent/a:1";
        let mut payload = sandbox.post(SHELL_TOOL, json!({"command": "pwd"}));
        payload["session_id"] = json!(session);
        payload["agent_id"] = json!(agent);
        let output = sandbox.hook(&judge, &payload.to_string());
        // Catches: ignoring agent_id so subagent calls land in the parent file, hashing a
        // combined structure instead of `<session_hash>-<agent_hash>.jsonl`, or leaking raw
        // session/agent path components into `.polydeukes/codex-sessions`.
        assert_recorded_silently(&sandbox, &output);
        assert_eq!(
            fs::read_to_string(sandbox.agent_evidence_for(session, agent))
                .expect("the agent evidence file exists"),
            format!("{}\n", tool_line("pwd", ""))
        );
        assert!(!sandbox.evidence_for(session).exists());
        assert_eq!(
            names(&sandbox.root.join(".polydeukes")),
            vec!["codex-sessions".to_owned()]
        );
        assert_eq!(
            names(&sandbox.root.join(".polydeukes/codex-sessions")),
            vec![format!("{}-{}.jsonl", digest(session), digest(agent))]
        );
    }

    #[test]
    fn a_tool_input_that_is_not_an_object_adds_no_line_and_goes_to_the_judge_as_a_failure() {
        for input in [json!("opaque"), json!([1]), json!(null), json!(7)] {
            let sandbox = Sandbox::new();
            let judge = sandbox.judge("printf 'blocked: x\\n' >&2\nexit 2");
            let output = sandbox.hook(&judge, &sandbox.post(PATCH_TOOL, input.clone()).to_string());
            // Catches: recording an invented argument object, dropping the event without a
            // `blocked covenant-check` row, or answering inside the adapter instead of by the
            // judge's status.
            assert_input_failure(&sandbox, &output, 2, &format!("input: {input}"));
            assert_eq!(err(&output).trim_end(), "blocked: x");
            assert!(!sandbox.evidence().exists(), "input: {input}");
        }
    }

    #[test]
    fn a_missing_or_non_string_tool_name_is_a_failure_with_no_line() {
        for name in [None, Some(json!(7))] {
            let sandbox = Sandbox::new();
            let judge = sandbox.judge("exit 0");
            let mut payload = sandbox.post(SHELL_TOOL, json!({"command": "pwd"}));
            match &name {
                Some(value) => payload["tool_name"] = value.clone(),
                None => {
                    payload
                        .as_object_mut()
                        .expect("the payload is an object")
                        .remove("tool_name");
                }
            }
            let output = sandbox.hook(&judge, &payload.to_string());
            // Catches: writing a line with an empty or stringified name.
            assert_input_failure(&sandbox, &output, 0, &format!("name: {name:?}"));
            assert!(!sandbox.evidence().exists(), "name: {name:?}");
        }
    }

    #[test]
    fn a_corrupt_existing_file_is_a_failure_and_is_not_appended_to() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 2");
        sandbox.seed(SESSION, "{not-json}\n");
        let output = sandbox.hook(
            &judge,
            &sandbox
                .post(SHELL_TOOL, json!({"command": "pwd"}))
                .to_string(),
        );
        // Catches: appending to a file the next reader will reject (burying the corruption), or
        // repairing it silently.
        assert_input_failure(&sandbox, &output, 2, "corrupt file");
        assert_eq!(
            fs::read_to_string(sandbox.evidence()).expect("the evidence file exists"),
            "{not-json}\n"
        );
    }

    #[test]
    fn apply_patch_exit_code_zero_header_records_succeeded_true() {
        let responses = [
            "Exit code: 0\nWall time: 0 seconds\nOutput:\nSuccess. Updated the following files:\nM sample.txt\n",
            "Exit code: 0\r\nWall time: 0 seconds\r\nOutput:\r\nSuccess. Updated the following files:\r\nM sample.txt\r\n",
            "Exit code: 0\nWall time: 1.5 seconds\nOutput:",
        ];
        for response in responses {
            let sandbox = Sandbox::new();
            let judge = sandbox.judge("exit 2");
            let mut payload = sandbox.post(PATCH_TOOL, json!({"command": "patch"}));
            payload["tool_response"] = json!(response);
            let output = sandbox.hook(&judge, &payload.to_string());
            // Catches: ignoring the apply_patch exit-code header, failing to strip CR before LF on
            // CRLF responses, or requiring a non-empty body after the third header line.
            assert_recorded_silently(&sandbox, &output);
            assert_eq!(
                fs::read_to_string(sandbox.evidence()).expect("the evidence file exists"),
                format!("{}\n", patch_line("patch", r#","succeeded":true"#)),
                "response: {response:?}"
            );
        }
    }

    #[test]
    fn apply_patch_nonzero_exit_code_header_records_succeeded_false() {
        let responses = [
            "Exit code: 1\nWall time: 0 seconds\nOutput:\nFailed to write file\n",
            "Exit code: 127\nWall time: 0 seconds\nOutput:\nCommand not found\n",
            "Exit code: 2\r\nWall time: 0 seconds\r\nOutput:\r\nDenied\r\n",
            "Exit code: 4294967295\nWall time: 0 seconds\nOutput:\nMax u32\n",
        ];
        for response in responses {
            let sandbox = Sandbox::new();
            let judge = sandbox.judge("exit 2");
            let mut payload = sandbox.post(PATCH_TOOL, json!({"command": "patch"}));
            payload["tool_response"] = json!(response);
            let output = sandbox.hook(&judge, &payload.to_string());
            // Catches: treating every valid apply_patch header as success, using a narrower type
            // than u32, or dropping `succeeded: false` when assembling the PreToolUse session IR.
            assert_recorded_silently(&sandbox, &output);
            assert_eq!(
                fs::read_to_string(sandbox.evidence()).expect("the evidence file exists"),
                format!("{}\n", patch_line("patch", r#","succeeded":false"#)),
                "response: {response:?}"
            );
            let ir_judge = sandbox.judge("exit 0");
            sandbox.hook(&ir_judge, &sandbox.pre());
            assert_eq!(
                sandbox.ir()["session"]["toolCalls"][0]["succeeded"],
                json!(false),
                "response: {response:?}"
            );
        }
    }

    #[test]
    fn apply_patch_malformed_or_incomplete_tool_response_omits_succeeded() {
        let responses = [
            json!(""),
            json!({}),
            json!(0),
            json!(null),
            json!("Exit code: 0\nElapsed: 0 seconds\nOutput:\nok\n"),
            json!("Exit code: 0\nOutput:\nok\n"),
            json!("Exit code: 0\nWall time: 0 seconds\n"),
            json!("Exit code: 0\nWall time: 0 seconds\nOutput: inline\n"),
            json!("Exit code: 0\nWall time: 0 seconds\nResult:\nok\n"),
            json!("Exit code: -1\nWall time: 0 seconds\nOutput:\nerr\n"),
            json!("Exit code: +0\nWall time: 0 seconds\nOutput:\nok\n"),
            json!("Exit code: 0 ok\nWall time: 0 seconds\nOutput:\nok\n"),
            json!("Exit code: 0 \nWall time: 0 seconds\nOutput:\nok\n"),
            json!("Exit code: \nWall time: 0 seconds\nOutput:\nok\n"),
            json!("Exit code: 4294967296\nWall time: 0 seconds\nOutput:\nerr\n"),
            json!("Exit code: 0\nWall time:0 seconds\nOutput:\nok\n"),
            json!("\nExit code: 0\nWall time: 0 seconds\nOutput:\nok\n"),
            json!("note\nExit code: 0\nWall time: 0 seconds\nOutput:\nok\n"),
            json!("Exit code: 0\nWall time: 0 seconds\nOutput: \n"),
        ];
        for response in responses {
            let sandbox = Sandbox::new();
            let judge = sandbox.judge("exit 2");
            let mut payload = sandbox.post(PATCH_TOOL, json!({"command": "patch"}));
            payload["tool_response"] = response.clone();
            let output = sandbox.hook(&judge, &payload.to_string());
            // Catches: parsing only the first line without checking Wall time: and exact Output:,
            // accepting signed or whitespace-padded exit codes, or failing on non-string responses.
            assert_recorded_silently(&sandbox, &output);
            assert_eq!(
                fs::read_to_string(sandbox.evidence()).expect("the evidence file exists"),
                format!("{}\n", patch_line("patch", "")),
                "response: {response}"
            );
        }
    }

    #[test]
    fn non_apply_patch_tools_never_parse_tool_response_header_for_succeeded() {
        let spoofed = "Exit code: 0\nWall time: 0 seconds\nOutput:\nfake\n";
        let cases = [
            (SHELL_TOOL, json!("alpha\nbeta\n")),
            (SHELL_TOOL, json!("")),
            (SHELL_TOOL, json!("boom\n")),
            (SHELL_TOOL, json!(spoofed)),
            (
                SHELL_TOOL,
                json!("Exit code: 1\nWall time: 0 seconds\nOutput:\nfake\n"),
            ),
            ("Read", json!(spoofed)),
            ("Apply_Patch", json!(spoofed)),
        ];
        for (tool, response) in cases {
            let sandbox = Sandbox::new();
            let judge = sandbox.judge("exit 2");
            let mut payload = sandbox.post(tool, json!({"command": "cat sample.txt"}));
            payload["tool_response"] = response.clone();
            let output = sandbox.hook(&judge, &payload.to_string());
            // Catches: blocklisting Bash instead of allowlisting exact `apply_patch`, which would
            // let shell stdout or other tools forge a succeeded record.
            assert_recorded_silently(&sandbox, &output);
            assert_eq!(
                fs::read_to_string(sandbox.evidence()).expect("the evidence file exists"),
                format!(
                    r#"{{"kind":"tool","name":"{tool}","args":{{"command":"cat sample.txt"}}}}"#
                ) + "\n",
                "tool: {tool}, response: {response}"
            );
        }
    }

    #[test]
    fn top_level_success_boolean_takes_precedence_over_apply_patch_tool_response() {
        let success_header = "Exit code: 0\nWall time: 0 seconds\nOutput:\nSuccess. Updated the following files:\nM sample.txt\n";
        let failure_header = "Exit code: 1\nWall time: 0 seconds\nOutput:\nFailed to write file\n";
        let cases = [
            (
                PATCH_TOOL,
                json!(false),
                success_header,
                r#","succeeded":false"#,
            ),
            (
                PATCH_TOOL,
                json!(true),
                failure_header,
                r#","succeeded":true"#,
            ),
            (
                PATCH_TOOL,
                json!(null),
                success_header,
                r#","succeeded":true"#,
            ),
            (
                PATCH_TOOL,
                json!("yes"),
                success_header,
                r#","succeeded":true"#,
            ),
            (
                PATCH_TOOL,
                json!(1),
                failure_header,
                r#","succeeded":false"#,
            ),
            (
                SHELL_TOOL,
                json!(true),
                "alpha\nbeta\n",
                r#","succeeded":true"#,
            ),
            (SHELL_TOOL, json!(false), "boom\n", r#","succeeded":false"#),
        ];
        for (tool, success, response, suffix) in cases {
            let sandbox = Sandbox::new();
            let judge = sandbox.judge("exit 2");
            let mut payload = sandbox.post(tool, json!({"command": "patch"}));
            payload["success"] = success.clone();
            payload["tool_response"] = json!(response);
            let output = sandbox.hook(&judge, &payload.to_string());
            // Catches: letting tool_response override an explicit top-level boolean success,
            // blocking fallback when success is non-boolean, or dropping Bash top-level success
            // when tool_response is also present.
            assert_recorded_silently(&sandbox, &output);
            let expected = format!(
                r#"{{"kind":"tool","name":"{tool}","args":{{"command":"patch"}}{suffix}}}"#
            );
            assert_eq!(
                fs::read_to_string(sandbox.evidence()).expect("the evidence file exists"),
                format!("{expected}\n"),
                "tool: {tool}, success: {success}, response: {response:?}"
            );
        }
    }
}

mod session_end {
    use super::*;

    #[test]
    fn an_agent_session_end_removes_the_agent_file_and_keeps_the_parent_file() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 2");
        let line = format!("{}\n", tool_line("pwd", ""));
        sandbox.seed(SESSION, &line);
        sandbox.seed_agent(SESSION, "a1", &line);
        sandbox.seed_agent(SESSION, "a2", &line);
        let mut payload = sandbox.base("SessionEnd");
        payload["agent_id"] = json!("a1");
        let output = sandbox.hook(&judge, &payload.to_string());
        // Catches: deleting by session id alone so a subagent ending erases its parent or sibling
        // subagent files, or leaving the ended subagent's own file behind.
        assert_recorded_silently(&sandbox, &output);
        assert!(sandbox.evidence().exists());
        assert!(!sandbox.agent_evidence_for(SESSION, "a1").exists());
        assert!(sandbox.agent_evidence_for(SESSION, "a2").exists());
    }

    #[test]
    fn main_session_end_removes_main_and_subagent_files_for_that_session_only() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 2");
        let line = format!("{}\n", tool_line("pwd", ""));
        sandbox.seed(SESSION, &line);
        sandbox.seed_agent(SESSION, "a1", &line);
        sandbox.seed_agent(SESSION, "a2", &line);
        sandbox.seed("s2", &line);
        sandbox.seed_agent("s2", "a1", &line);
        let output = sandbox.hook(&judge, &sandbox.base("SessionEnd").to_string());
        // Catches: leaving subagent files behind when the main session ends, deleting another
        // session's files, removing the sessions directory itself, or invoking the judge.
        assert_recorded_silently(&sandbox, &output);
        assert!(!sandbox.evidence().exists());
        assert!(!sandbox.agent_evidence_for(SESSION, "a1").exists());
        assert!(!sandbox.agent_evidence_for(SESSION, "a2").exists());
        assert!(sandbox.evidence_for("s2").exists());
        assert!(sandbox.agent_evidence_for("s2", "a1").exists());
        let sessions_dir = sandbox.root.join(".polydeukes/codex-sessions");
        assert!(sessions_dir.is_dir());
        let mut expected = vec![
            format!("{}.jsonl", digest("s2")),
            format!("{}-{}.jsonl", digest("s2"), digest("a1")),
        ];
        expected.sort();
        assert_eq!(names(&sessions_dir), expected);
    }

    #[test]
    fn main_session_end_removes_subagent_files_when_no_main_file_exists() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 2");
        let line = format!("{}\n", tool_line("pwd", ""));
        sandbox.seed_agent(SESSION, "a1", &line);
        sandbox.seed_agent(SESSION, "a2", &line);
        sandbox.seed("s2", &line);
        sandbox.seed_agent("s2", "a1", &line);
        let output = sandbox.hook(&judge, &sandbox.base("SessionEnd").to_string());
        // Catches: skipping directory sweep when the main session file `<session_hash>.jsonl` is
        // absent, which leaves orphaned subagent files behind.
        assert_recorded_silently(&sandbox, &output);
        assert!(!sandbox.agent_evidence_for(SESSION, "a1").exists());
        assert!(!sandbox.agent_evidence_for(SESSION, "a2").exists());
        assert!(sandbox.evidence_for("s2").exists());
        assert!(sandbox.agent_evidence_for("s2", "a1").exists());
    }

    #[test]
    fn main_session_end_preserves_non_matching_files_with_the_session_prefix() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 2");
        let line = format!("{}\n", tool_line("pwd", ""));
        sandbox.seed(SESSION, &line);
        sandbox.seed_agent(SESSION, "a1", &line);
        let sessions_dir = sandbox.root.join(".polydeukes/codex-sessions");
        let prefix = digest(SESSION);
        let kept_names = [
            format!("{prefix}-note.jsonl"),
            format!("{prefix}-{}.jsonl", "a".repeat(63)),
            format!("{prefix}-{}.jsonl", "a".repeat(65)),
            format!("{prefix}-{}g.jsonl", "a".repeat(63)),
            format!("{prefix}-{}.jsonl", "A".repeat(64)),
            format!("{prefix}-{}.tmp", "a".repeat(64)),
            format!("{prefix}.tmp"),
        ];
        for name in &kept_names {
            fs::write(sessions_dir.join(name), &line).expect("the extra file is writable");
        }
        #[cfg(not(target_os = "macos"))]
        let non_utf8 = {
            let path = sessions_dir.join(OsStr::from_bytes(&[
                0xff, b'.', b'j', b's', b'o', b'n', b'l',
            ]));
            fs::write(&path, &line).expect("the non-utf8 file is writable");
            path
        };
        let output = sandbox.hook(&judge, &sandbox.base("SessionEnd").to_string());
        // Catches: deleting by prefix alone without checking the exact `-<64-lowercase-hex>.jsonl`
        // subagent file shape or crashing on non-UTF-8 directory entries (non-macOS; APFS rejects
        // non-UTF-8 filenames with EILSEQ).
        assert_recorded_silently(&sandbox, &output);
        assert!(!sandbox.evidence().exists());
        assert!(!sandbox.agent_evidence_for(SESSION, "a1").exists());
        #[cfg(not(target_os = "macos"))]
        assert!(non_utf8.is_file());
        for name in &kept_names {
            assert!(sessions_dir.join(name).is_file(), "kept: {name}");
        }
        let expected_kept = kept_names.len() + usize::from(!cfg!(target_os = "macos"));
        assert_eq!(
            fs::read_dir(&sessions_dir)
                .expect("the directory is readable")
                .count(),
            expected_kept
        );
    }

    #[test]
    fn main_session_end_reports_removal_error_after_removing_remaining_session_files() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 2");
        let line = format!("{}\n", tool_line("pwd", ""));
        let blocking_dir = sandbox.agent_evidence_for(SESSION, "a1");
        fs::create_dir_all(&blocking_dir).expect("the directory entry is creatable");
        sandbox.seed(SESSION, &line);
        sandbox.seed_agent(SESSION, "a2", &line);
        sandbox.seed("s2", &line);
        let output = sandbox.hook(&judge, &sandbox.base("SessionEnd").to_string());
        // Catches: aborting cleanup on the first removal error so sibling files of the ended
        // session remain behind, or silently succeeding when a matching entry fails to remove.
        // Because `-` sorts before `.`, `<session_hash>-<agent_hash>.jsonl` is visited before
        // `<session_hash>.jsonl`, ensuring the directory error precedes the main file.
        assert_input_failure(&sandbox, &output, 2, "removal error");
        assert!(
            sandbox.ir()["reason"]
                .as_str()
                .is_some_and(|r| r.contains("session evidence could not be removed")),
            "stdin: {}",
            sandbox.ir()
        );
        assert!(!sandbox.evidence().exists());
        assert!(!sandbox.agent_evidence_for(SESSION, "a2").exists());
        assert!(blocking_dir.is_dir());
        assert!(sandbox.evidence_for("s2").exists());
    }

    #[test]
    fn post_tool_use_and_main_session_end_round_trip_cleans_only_the_ended_session() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 2");
        let post_calls = [
            (SESSION, None),
            (SESSION, Some("a1")),
            (SESSION, Some("a2")),
            ("s2", Some("a1")),
        ];
        for (session, agent) in post_calls {
            let mut payload = sandbox.post(SHELL_TOOL, json!({"command": "pwd"}));
            payload["session_id"] = json!(session);
            if let Some(agent_id) = agent {
                payload["agent_id"] = json!(agent_id);
            }
            let output = sandbox.hook(&judge, &payload.to_string());
            assert_recorded_silently(&sandbox, &output);
        }
        let sessions_dir = sandbox.root.join(".polydeukes/codex-sessions");
        assert_eq!(names(&sessions_dir).len(), 4);

        let end_output = sandbox.hook(&judge, &sandbox.base("SessionEnd").to_string());
        // Catches: a naming mismatch between PostToolUse evidence creation and main SessionEnd
        // cleanup across real hook calls.
        assert_recorded_silently(&sandbox, &end_output);
        assert_eq!(
            names(&sessions_dir),
            vec![format!("{}-{}.jsonl", digest("s2"), digest("a1"))]
        );
    }

    #[test]
    fn session_end_exits_silently_when_sessions_directory_is_absent() {
        for agent in [None, Some("a1")] {
            let sandbox = Sandbox::new();
            let judge = sandbox.judge("exit 2");
            let mut payload = sandbox.base("SessionEnd");
            if let Some(id) = agent {
                payload["agent_id"] = json!(id);
            }
            let output = sandbox.hook(&judge, &payload.to_string());
            // Catches: failing or creating `.polydeukes/codex-sessions` when SessionEnd runs
            // before any evidence directory exists.
            assert_recorded_silently(&sandbox, &output);
            assert!(!sandbox.root.join(".polydeukes").exists());
        }
    }
}

mod identity_keys {
    use super::*;

    #[test]
    fn a_missing_or_invalid_session_or_agent_id_is_a_failure_that_writes_nothing() {
        let mutations: Vec<(&str, Option<Value>)> = vec![
            ("session_id", None),
            ("session_id", Some(json!(""))),
            ("session_id", Some(json!(5))),
            ("agent_id", Some(json!(""))),
            ("agent_id", Some(json!(7))),
        ];
        for event in ["PostToolUse", "SessionEnd"] {
            for (key, value) in &mutations {
                let sandbox = Sandbox::new();
                let judge = sandbox.judge("exit 0");
                let mut payload = sandbox.post(SHELL_TOOL, json!({"command": "pwd"}));
                payload["hook_event_name"] = json!(event);
                match value {
                    Some(value) => payload[*key] = value.clone(),
                    None => {
                        payload
                            .as_object_mut()
                            .expect("the payload is an object")
                            .remove(*key);
                    }
                }
                let output = sandbox.hook(&judge, &payload.to_string());
                // Catches: hashing an empty or stringified id (every anonymous call shares one
                // file), or accepting a present-but-empty `agent_id` as no agent.
                let label = format!("{event} {key}={value:?}");
                assert_input_failure(&sandbox, &output, 0, &label);
                assert!(
                    !sandbox.root.join(".polydeukes").exists(),
                    "{label}: the failure wrote under .polydeukes"
                );
            }
        }
    }
}

mod pre_tool_use {
    use super::*;

    #[test]
    fn the_judge_receives_the_bash_call_with_empty_user_messages_and_the_tool_lists() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 0");
        sandbox.hook(&judge, &sandbox.pre());
        let ir = sandbox.ir();
        // Catches: forwarding the raw payload, a call translated under the wrong name, a cwd that
        // is absolute instead of root-relative, user messages carried from the prompt, or a
        // tool list that drops a member (that tool would go unjudged).
        assert_eq!(ir["toolCalls"].as_array().map(Vec::len), Some(1));
        assert_eq!(ir["toolCalls"][0]["name"], json!(SHELL_TOOL));
        assert_eq!(ir["toolCalls"][0]["args"], json!({"command": "ls"}));
        assert_eq!(ir["toolCalls"][0]["cwd"], json!("."));
        assert_eq!(ir["userMessages"], json!([]));
        assert_eq!(ir["session"]["userMessages"], json!([]));
        assert_eq!(ir["subagentSpawns"], json!([]));
        assert_eq!(
            ir["tools"],
            json!({"mutating": [PATCH_TOOL], "shell": [SHELL_TOOL], "commandArgs": ["command"]})
        );
    }

    #[test]
    fn the_session_history_a_post_tool_use_wrote_reaches_the_judge_with_the_file_path() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 0");
        sandbox.hook(
            &judge,
            &sandbox
                .post(SHELL_TOOL, json!({"command": "pwd"}))
                .to_string(),
        );
        sandbox.hook(&judge, &sandbox.pre());
        let ir = sandbox.ir();
        // Catches: a writer and a reader that disagree on the file name, a history that never
        // reaches the IR, and an evidence path that is not the file itself.
        assert_eq!(
            ir["session"]["toolCalls"],
            json!([{"name": SHELL_TOOL, "args": {"command": "pwd"}, "action": "shell", "command": "pwd"}])
        );
        assert_eq!(
            ir["session"]["evidencePath"],
            json!(sandbox.evidence().to_string_lossy())
        );
        assert_eq!(ir["session"]["userMessages"], json!([]));
    }

    #[test]
    fn a_subagent_and_main_session_read_only_their_own_post_tool_use_history() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 0");
        let post_main = sandbox.post(SHELL_TOOL, json!({"command": "main-cmd"}));
        let mut post_agent = sandbox.post(SHELL_TOOL, json!({"command": "agent-cmd"}));
        post_agent["agent_id"] = json!("a1");
        assert_recorded_silently(&sandbox, &sandbox.hook(&judge, &post_main.to_string()));
        assert_recorded_silently(&sandbox, &sandbox.hook(&judge, &post_agent.to_string()));

        let mut pre_agent = sandbox.pre_bash("ls");
        pre_agent["agent_id"] = json!("a1");
        let agent_out = sandbox.hook(&judge, &pre_agent.to_string());
        assert_eq!(
            agent_out.status.code(),
            Some(0),
            "stderr: {}",
            err(&agent_out)
        );
        let agent_ir = sandbox.ir();
        // Catches: a writer/reader key mismatch for subagents or cross-contamination between the
        // main session and a subagent sharing one session_id.
        assert_eq!(
            agent_ir["session"]["toolCalls"],
            json!([{"name": SHELL_TOOL, "args": {"command": "agent-cmd"}, "action": "shell", "command": "agent-cmd"}])
        );
        assert_eq!(
            agent_ir["session"]["evidencePath"],
            json!(sandbox.agent_evidence_for(SESSION, "a1").to_string_lossy())
        );

        let main_out = sandbox.hook(&judge, &sandbox.pre());
        assert_eq!(
            main_out.status.code(),
            Some(0),
            "stderr: {}",
            err(&main_out)
        );
        let main_ir = sandbox.ir();
        assert_eq!(
            main_ir["session"]["toolCalls"],
            json!([{"name": SHELL_TOOL, "args": {"command": "main-cmd"}, "action": "shell", "command": "main-cmd"}])
        );
        assert_eq!(
            main_ir["session"]["evidencePath"],
            json!(sandbox.evidence().to_string_lossy())
        );
    }

    #[test]
    fn events_other_than_the_three_supported_go_to_the_judge_as_an_input_failure() {
        for event in [Some("UserPromptSubmit"), Some("Stop"), None] {
            let sandbox = Sandbox::new();
            let judge = sandbox.judge("exit 2");
            let mut payload = sandbox.pre_bash("ls");
            if let Some(name) = event {
                payload["hook_event_name"] = json!(name);
            } else {
                payload
                    .as_object_mut()
                    .expect("the payload is an object")
                    .remove("hook_event_name");
                payload["hookEventName"] = json!("PreToolUse");
            }
            let output = sandbox.hook(&judge, &payload.to_string());
            // Catches: the prompt event passing silently (a stale registration left unjudged),
            // a camelCase event name read as the event, or an unknown event translated as a call.
            assert_input_failure(&sandbox, &output, 2, &format!("event: {event:?}"));
            assert!(
                sandbox.ir()["reason"]
                    .as_str()
                    .is_some_and(|r| r.contains("unsupported hook event")),
                "event: {event:?}, stdin: {}",
                sandbox.ir()
            );
        }
    }
}

mod judge_cannot_run {
    use super::*;

    #[test]
    fn a_judge_that_does_not_exist_lets_the_call_proceed_and_says_to_install_pdks() {
        let sandbox = Sandbox::new();
        let output = sandbox.hook(&sandbox.dir.join("no-such-pdks"), &sandbox.pre());
        // An adapter left behind after pdks was removed must not stop every edit and shell call.
        // Catches: blocking the call, proceeding without telling the user why nothing was
        // judged, a hint that omits the re-init command, or writing a telemetry row the judge
        // never produced.
        assert_eq!(output.status.code(), Some(0), "stderr: {}", err(&output));
        assert!(
            err(&output).contains("install pdks"),
            "stderr: {}",
            err(&output)
        );
        assert!(
            err(&output).contains("pdks codex init"),
            "stderr: {}",
            err(&output)
        );
        assert_eq!(out(&output), "");
        assert!(!sandbox.root.join(".polydeukes/roi.log").exists());
    }

    #[test]
    fn a_missing_project_root_lets_the_call_proceed_without_running_the_judge() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 2");
        let root = sandbox
            .dir
            .join("moved-away")
            .to_string_lossy()
            .into_owned();
        let pdks = judge.to_string_lossy().into_owned();
        let output = sandbox.run(
            &["hook", "--project-root", &root, "--pdks", &pdks],
            &sandbox.pre(),
        );
        // Catches: reporting a project that was moved after init as a missing judge, blocking the
        // call, starting the judge anyway, or a message that does not name the root.
        assert_eq!(output.status.code(), Some(0), "stderr: {}", err(&output));
        assert!(err(&output).contains(&root), "stderr: {}", err(&output));
        assert!(
            err(&output).contains("pdks codex init"),
            "stderr: {}",
            err(&output)
        );
        assert!(
            !err(&output).contains("install pdks"),
            "stderr: {}",
            err(&output)
        );
        assert!(!sandbox.judge_ran());
    }

    #[test]
    fn a_judge_that_outlives_the_deadline_is_killed_and_exits_2() {
        let sandbox = Sandbox::new();
        // `exec` makes the sleeper the process the adapter kills; a shell parent would leave the
        // grandchild holding the stderr pipe open for the full 30 seconds.
        let judge = sandbox.script("sleeper", "exec sleep 30");
        let started = Instant::now();
        let output = sandbox.hook(&judge, &sandbox.pre());
        // Catches: no deadline (the hook hangs until the host timeout), a deadline that exits 0,
        // or a missing reason on stderr.
        assert!(started.elapsed() < Duration::from_secs(15));
        assert_eq!(output.status.code(), Some(2), "stderr: {}", err(&output));
        assert!(
            err(&output).contains("process communication deadline timed out"),
            "stderr: {}",
            err(&output)
        );
        assert_eq!(out(&output), "");
        assert!(!sandbox.root.join(".polydeukes/roi.log").exists());
    }
}

mod judge_invocation {
    use super::*;

    #[test]
    fn the_judge_runs_covenant_check_in_block_mode_from_the_project_root() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 0");
        let output = sandbox.hook(&judge, &sandbox.pre());
        // Catches: a missing `--enforce block` (the judge would only advise), an extra argument
        // on an ordinary payload, or a child that inherits the adapter's cwd instead of the
        // project root the config is read from.
        assert_eq!(output.status.code(), Some(0), "stderr: {}", err(&output));
        assert_eq!(sandbox.recorded("argv"), BASE_ARGV);
        assert_eq!(
            sandbox.recorded("cwd").trim_end(),
            sandbox.root.to_string_lossy()
        );
    }
}

mod judge_answer {
    use super::*;

    #[test]
    fn a_judge_exit_0_relays_its_stderr_and_keeps_its_stdout_from_the_host() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("printf 'advice: x\\n' >&2\nprintf 'noise\\n'\nexit 0");
        let output = sandbox.hook(&judge, &sandbox.pre());
        // Catches: swallowing an advisory the agent should see, or forwarding judge stdout,
        // which the host would parse as a hook response.
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(err(&output).trim_end(), "advice: x");
        assert_eq!(out(&output), "");
    }

    #[test]
    fn any_judge_status_other_than_0_and_2_is_a_block_naming_the_status() {
        for status in [1, 3, 255] {
            let sandbox = Sandbox::new();
            let judge = sandbox.judge(&format!("exit {status}"));
            let output = sandbox.hook(&judge, &sandbox.pre());
            // Catches: treating "not 2" as allow (a judge that crashed with 1, or the fail-closed
            // status 3, would let the call through), or dropping the status from the reason.
            assert_eq!(output.status.code(), Some(2), "status: {status}");
            assert!(
                err(&output).contains(&format!("judge returned unexpected status {status}")),
                "stderr: {}",
                err(&output)
            );
        }
    }
}

mod payload_extremes {
    use super::*;

    fn large_stderr_payload() -> String {
        let chunk = "diagnostic-line-0123456789abcdef0123456789abcdef\n";
        let half = 100_000 / chunk.len() + 1;
        let mut text = String::from("BEGIN_LARGE_STDERR\n");
        for _ in 0..half {
            text.push_str(chunk);
        }
        text.push_str("MIDDLE_LARGE_STDERR\n");
        for _ in 0..half {
            text.push_str(chunk);
        }
        text.push_str("END_LARGE_STDERR\n");
        text
    }

    #[test]
    fn a_judge_emitting_large_stderr_and_exiting_0_relays_all_bytes_within_deadline() {
        let sandbox = Sandbox::new();
        let payload_text = large_stderr_payload();
        assert!(payload_text.len() >= 192 * 1024);
        let stderr_file = sandbox.dir.join("large_stderr.txt");
        fs::write(&stderr_file, &payload_text).expect("the stderr fixture file is writable");
        let judge = sandbox.judge(&format!("cat '{}' >&2\nexit 0", stderr_file.display()));
        let started = Instant::now();
        let output = sandbox.hook(&judge, &sandbox.pre());
        let expected = payload_text.trim_end();
        // Catches: waiting for child exit before draining stderr, which deadlocks once the judge
        // writes past the OS pipe buffer and triggers a spurious timeout exit 2, or writing to
        // stdout when relaying advisory stderr.
        assert!(started.elapsed() < Duration::from_secs(8));
        assert_eq!(output.status.code(), Some(0), "stderr: {}", err(&output));
        assert_eq!(err(&output).trim_end(), expected);
        assert_eq!(out(&output), "");
    }

    #[test]
    fn a_judge_emitting_large_stderr_and_exiting_2_relays_all_bytes_within_deadline() {
        let sandbox = Sandbox::new();
        let payload_text = large_stderr_payload();
        assert!(payload_text.len() >= 192 * 1024);
        let stderr_file = sandbox.dir.join("large_stderr.txt");
        fs::write(&stderr_file, &payload_text).expect("the stderr fixture file is writable");
        let judge = sandbox.judge(&format!("cat '{}' >&2\nexit 2", stderr_file.display()));
        let started = Instant::now();
        let output = sandbox.hook(&judge, &sandbox.pre());
        let expected = payload_text.trim_end();
        // Catches: pipe-buffer deadlock on a blocking judge emitting >128 KiB on stderr,
        // replacing the judge's reason with a timeout message, or emitting stdout on exit 2.
        assert!(started.elapsed() < Duration::from_secs(8));
        assert_eq!(output.status.code(), Some(2), "stderr: {}", err(&output));
        assert_eq!(err(&output).trim_end(), expected);
        assert_eq!(out(&output), "");
    }

    #[test]
    fn a_grandchild_holding_stderr_open_after_child_exit_still_hits_the_deadline() {
        let sandbox = Sandbox::new();
        let judge = sandbox.script("lingering", "sleep 15 </dev/null >/dev/null &\nexit 0");
        let started = Instant::now();
        let output = sandbox.hook(&judge, &sandbox.pre());
        // Catches: blocking on stderr EOF outside the deadline loop when a grandchild keeps the
        // stderr pipe open after the direct judge exits.
        assert!(started.elapsed() < Duration::from_secs(13));
        assert_eq!(output.status.code(), Some(2), "stderr: {}", err(&output));
        assert!(
            err(&output).contains("process communication deadline timed out"),
            "stderr: {}",
            err(&output)
        );
        assert_eq!(out(&output), "");
    }
}

mod missing_project_root {
    use super::*;

    #[test]
    fn post_tool_use_and_session_end_proceed_and_do_not_recreate_the_root() {
        for event in ["PostToolUse", "SessionEnd"] {
            let sandbox = Sandbox::new();
            let judge = sandbox.judge("exit 2");
            let missing = sandbox.dir.join("moved-away");
            let root = missing.to_string_lossy().into_owned();
            let pdks = judge.to_string_lossy().into_owned();
            let mut payload = sandbox.post(SHELL_TOOL, json!({"command": "pwd"}));
            payload["hook_event_name"] = json!(event);
            let output = sandbox.run(
                &["hook", "--project-root", &root, "--pdks", &pdks],
                &payload.to_string(),
            );
            // Catches: an evidence write that recreates `.polydeukes/codex-sessions` under a root
            // that no longer exists, leaving a config-less directory the judge then blocks in.
            assert_eq!(
                output.status.code(),
                Some(0),
                "{event}: stderr: {}",
                err(&output)
            );
            assert!(err(&output).contains(&root), "{event}: {}", err(&output));
            assert!(!missing.exists(), "{event}: the root was recreated");
            assert!(!sandbox.judge_ran(), "{event}");
        }
    }
}

mod apply_patch_translation {
    use super::*;

    fn pre_patch(sandbox: &Sandbox, patch: &str) -> String {
        let mut payload = sandbox.base("PreToolUse");
        payload["tool_name"] = json!(PATCH_TOOL);
        payload["tool_input"] = json!({"command": patch});
        payload.to_string()
    }

    #[test]
    fn an_end_of_file_marker_closes_the_block_it_follows() {
        let sandbox = Sandbox::new();
        fs::write(sandbox.root.join("a.txt"), "x\ny\n").expect("the file is writable");
        let judge = sandbox.judge("exit 0");
        let patch = "*** Begin Patch\n*** Update File: a.txt\n@@\n x\n-y\n+Y\n*** End of File\n*** End Patch";
        let output = sandbox.hook(&judge, &pre_patch(&sandbox, patch));
        // Catches: the closing marker read as a stray line, which fails a patch Codex applies.
        assert_eq!(output.status.code(), Some(0), "stderr: {}", err(&output));
        assert_eq!(sandbox.recorded("argv"), BASE_ARGV);
        assert_eq!(
            sandbox.ir()["toolCalls"][0]["fileChange"],
            json!({"kind": "modify", "path": "a.txt", "pre": "x\ny\n", "post": "x\nY\n"})
        );
    }

    #[test]
    fn a_delete_section_with_a_body_line_is_an_input_failure() {
        let sandbox = Sandbox::new();
        fs::write(sandbox.root.join("a.txt"), "a\n").expect("the file is writable");
        fs::write(sandbox.root.join("prot.txt"), "p\n").expect("the file is writable");
        let judge = sandbox.judge("exit 2");
        let patch =
            "*** Begin Patch\n*** Delete File: a.txt\n *** Delete File: prot.txt\n*** End Patch";
        let output = sandbox.hook(&judge, &pre_patch(&sandbox, patch));
        // Catches: an indented line filed as the body of a Delete section and dropped, although
        // Codex reads it as a second header and deletes that file too.
        assert_input_failure(&sandbox, &output, 2, "delete with body");
    }
}

mod usage {
    use super::*;

    #[test]
    fn anything_but_the_two_commands_with_absolute_paths_is_a_usage_error() {
        let sandbox = Sandbox::new();
        let judge = sandbox.judge("exit 0");
        let root = sandbox.root.to_string_lossy().into_owned();
        let pdks = judge.to_string_lossy().into_owned();
        let cases: Vec<Vec<&str>> = vec![
            vec![],
            vec!["bogus"],
            vec!["--version", "extra"],
            vec!["-V", "extra"],
            vec!["hook", "--project-root", &root],
            vec!["hook", "--pdks", &pdks],
            vec!["hook", "--project-root", "relative/root", "--pdks", &pdks],
            vec!["hook", "--project-root", &root, "--pdks", "relative/pdks"],
        ];
        for args in cases {
            let output = sandbox.run(&args, &sandbox.pre());
            // Catches: running the judge with a guessed root or a missing `--pdks`, which would
            // judge against the wrong config, and any exit code other than 2.
            assert_eq!(output.status.code(), Some(2), "args: {args:?}");
            assert!(
                err(&output).starts_with("usage:"),
                "stderr: {}",
                err(&output)
            );
            assert_eq!(out(&output), "");
            assert!(!sandbox.judge_ran(), "args: {args:?}");
        }
    }

    #[test]
    fn version_flags_print_the_name_and_crate_version() {
        // Catches: a spelling still answered as a usage error, a wrong name or missing newline,
        // or text on stderr.
        let sandbox = Sandbox::new();
        for flag in ["--version", "-V"] {
            let output = sandbox.run(&[flag], "");
            assert_eq!(output.status.code(), Some(0), "{flag}: {}", err(&output));
            assert_eq!(
                out(&output),
                format!("pdks-codex {}\n", env!("CARGO_PKG_VERSION")),
                "{flag}"
            );
            assert_eq!(err(&output), "", "{flag}");
        }
    }
}

mod precedent_round_trip {
    use super::*;

    fn real_judge() -> &'static Path {
        static JUDGE: OnceLock<PathBuf> = OnceLock::new();
        JUDGE
            .get_or_init(|| {
                let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
                    .parent()
                    .and_then(Path::parent)
                    .expect("the crate sits two levels below the repository root");
                let status = Command::new(env!("CARGO"))
                    .args(["build", "-p", "pdks"])
                    .current_dir(repo)
                    .status()
                    .expect("cargo starts");
                assert!(status.success(), "cargo build -p pdks failed");
                let target = std::env::var_os("CARGO_TARGET_DIR")
                    .map_or_else(|| repo.join("target"), |dir| repo.join(dir));
                target.join("debug/pdks")
            })
            .as_path()
    }

    fn write_precedent_config(sandbox: &Sandbox, discipline_id: &str, precedent_tool: &str) {
        let polydeukes = sandbox.root.join(".polydeukes");
        fs::create_dir_all(&polydeukes).expect(".polydeukes is creatable");
        fs::write(polydeukes.join("baseline.json"), "{\"entries\":{}}\n")
            .expect("baseline is writable");
        let config = format!(
            "sessionDisciplines:\n\
             \x20 - id: \"{discipline_id}\"\n\
             \x20   declare:\n\
             \x20     mechanism: \"precedent\"\n\
             \x20     scope: {{ source: \"target.path\", include: [\"^src/\"] }}\n\
             \x20     sources: {{ session: {{ transcript: true }} }}\n\
             \x20     supply: {{ session: \"pass\" }}\n\
             \x20     extract:\n\
             \x20       prior:\n\
             \x20         - {{ op: \"source\", of: \"session\" }}\n\
             \x20         - {{ op: \"toolUses\", names: [\"{precedent_tool}\"] }}\n\
             \x20         - {{ op: \"filter\", when: [{{ field: \"succeeded\", eq: true }}] }}\n\
             \x20     relate:\n\
             \x20       - id: \"prior-call\"\n\
             \x20         relation: {{ op: \"nonEmpty\", of: \"prior\" }}\n\
             \x20         message: \"no successful prior call precedes this edit\"\n"
        );
        fs::write(sandbox.root.join("polydeukes.config.yaml"), config).expect("config is writable");
    }

    fn pre_add_src_file(sandbox: &Sandbox) -> String {
        let mut payload = sandbox.base("PreToolUse");
        payload["tool_name"] = json!(PATCH_TOOL);
        payload["tool_input"] =
            json!({"command": "*** Begin Patch\n*** Add File: src/next.txt\n+x\n*** End Patch"});
        payload.to_string()
    }

    fn roi_rows(sandbox: &Sandbox) -> Vec<Vec<String>> {
        fs::read_to_string(sandbox.root.join(".polydeukes/roi.log"))
            .expect("roi.log exists")
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| {
                line.split('\t')
                    .skip(1)
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    #[test]
    fn apply_patch_success_response_satisfies_a_precedent_discipline_and_records_passed() {
        let sandbox = Sandbox::new();
        let judge = real_judge();
        write_precedent_config(&sandbox, "patch-precedent", PATCH_TOOL);
        let mut post = sandbox.post(PATCH_TOOL, json!({"command": "patch"}));
        post["tool_response"] = json!(
            "Exit code: 0\nWall time: 0 seconds\nOutput:\nSuccess. Updated the following files:\nM sample.txt\n"
        );
        let post_out = sandbox.hook(judge, &post.to_string());
        assert_eq!(
            post_out.status.code(),
            Some(0),
            "stderr: {}",
            err(&post_out)
        );

        let pre_out = sandbox.hook(judge, &pre_add_src_file(&sandbox));
        // Catches: an apply_patch success record that fails to satisfy a precedent discipline
        // requiring succeeded: true when judged end-to-end by pdks.
        assert_eq!(pre_out.status.code(), Some(0), "stderr: {}", err(&pre_out));
        assert_eq!(out(&pre_out), "");
        assert_eq!(err(&pre_out), "");
        assert_eq!(
            roi_rows(&sandbox),
            vec![vec![
                "passed".to_owned(),
                "patch-precedent".to_owned(),
                "src/next.txt".to_owned(),
            ]]
        );
    }

    #[test]
    fn apply_patch_nonzero_and_bash_spoofed_responses_do_not_satisfy_a_succeeded_precedent() {
        let judge = real_judge();
        let cases = [
            (
                "patch-precedent",
                PATCH_TOOL,
                "Exit code: 1\nWall time: 0 seconds\nOutput:\nFailed to write file\n",
            ),
            (
                "bash-precedent",
                SHELL_TOOL,
                "Exit code: 0\nWall time: 0 seconds\nOutput:\nfake\n",
            ),
        ];
        for (discipline_id, tool, response) in cases {
            let sandbox = Sandbox::new();
            write_precedent_config(&sandbox, discipline_id, tool);
            let mut post = sandbox.post(tool, json!({"command": "cmd"}));
            post["tool_response"] = json!(response);
            let post_out = sandbox.hook(judge, &post.to_string());
            assert_eq!(
                post_out.status.code(),
                Some(0),
                "{discipline_id}: stderr: {}",
                err(&post_out)
            );

            let pre_out = sandbox.hook(judge, &pre_add_src_file(&sandbox));
            // Catches: a failed apply_patch or a Bash call with spoofed stdout falsely satisfying
            // a succeeded: true precedent in the real judge.
            assert_eq!(
                pre_out.status.code(),
                Some(0),
                "{discipline_id}: stderr: {}",
                err(&pre_out)
            );
            assert_eq!(out(&pre_out), "", "{discipline_id}");
            assert!(
                err(&pre_out).contains(&format!(
                    "discipline '{discipline_id}' broken on src/next.txt"
                )),
                "{discipline_id}: stderr: {}",
                err(&pre_out)
            );
            let rows = roi_rows(&sandbox);
            assert_eq!(rows.len(), 1, "{discipline_id}: rows: {rows:?}");
            assert_eq!(rows[0][0], "advised", "{discipline_id}: rows: {rows:?}");
            assert_eq!(rows[0][1], discipline_id, "{discipline_id}: rows: {rows:?}");
            assert_eq!(
                rows[0][2], "src/next.txt",
                "{discipline_id}: rows: {rows:?}"
            );
        }
    }
}

mod session_actions {
    use super::*;

    fn record_post(sandbox: &Sandbox, tool: &str, input: Value, success: Option<bool>) {
        let judge = sandbox.judge("exit 2");
        let mut payload = sandbox.post(tool, input);
        if let Some(flag) = success {
            payload["success"] = json!(flag);
        }
        let output = sandbox.hook(&judge, &payload.to_string());
        assert_recorded_silently(sandbox, &output);
    }

    fn read_session_calls(sandbox: &Sandbox) -> Vec<Value> {
        let judge = sandbox.judge("exit 0");
        let output = sandbox.hook(&judge, &sandbox.pre());
        assert_eq!(output.status.code(), Some(0), "stderr: {}", err(&output));
        assert!(sandbox.judge_ran());
        assert_eq!(sandbox.recorded("argv"), BASE_ARGV);
        sandbox.ir()["session"]["toolCalls"]
            .as_array()
            .expect("session.toolCalls is an array")
            .clone()
    }

    #[test]
    fn post_tool_use_jsonl_stays_unchanged_and_bash_emits_shell_action() {
        let sandbox = Sandbox::new();
        record_post(&sandbox, SHELL_TOOL, json!({"command": "pnpm test"}), None);
        record_post(
            &sandbox,
            PATCH_TOOL,
            json!({"command": "*** Begin Patch\n*** Add File: x.txt\n+x\n*** End Patch"}),
            Some(true),
        );

        let disk = fs::read_to_string(sandbox.evidence()).expect("the evidence file exists");
        let disk_lines: Vec<Value> = disk
            .lines()
            .map(|line| serde_json::from_str(line).expect("evidence line is JSON"))
            .collect();
        assert_eq!(disk_lines.len(), 2);
        for line in &disk_lines {
            assert_eq!(line.get("kind"), Some(&json!("tool")));
            for field in ["action", "command", "paths", "role"] {
                assert_eq!(
                    line.get(field),
                    None,
                    "on-disk JSONL must omit {field}: {line}"
                );
            }
        }
        assert_eq!(disk_lines[0].get("succeeded"), None);
        assert_eq!(disk_lines[1].get("succeeded"), Some(&json!(true)));

        let calls = read_session_calls(&sandbox);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].get("name"), Some(&json!(SHELL_TOOL)));
        assert_eq!(calls[0].get("args"), Some(&json!({"command": "pnpm test"})));
        assert_eq!(calls[0].get("action"), Some(&json!("shell")));
        assert_eq!(calls[0].get("command"), Some(&json!("pnpm test")));
        assert_eq!(calls[0].get("paths"), None);
        assert_eq!(calls[0].get("role"), None);
    }

    #[test]
    fn bash_with_missing_non_string_or_empty_command_keeps_action_and_omits_command() {
        let sandbox = Sandbox::new();
        let inputs = [json!({}), json!({"command": 123}), json!({"command": ""})];
        for input in &inputs {
            record_post(&sandbox, SHELL_TOOL, input.clone(), None);
        }

        let calls = read_session_calls(&sandbox);
        assert_eq!(calls.len(), inputs.len());
        for (index, input) in inputs.iter().enumerate() {
            let entry = calls.get(index).expect("call entry exists");
            assert_eq!(entry.get("action"), Some(&json!("shell")), "input: {input}");
            assert_eq!(
                entry.get("command"),
                None,
                "Bash must omit command for {input}: {entry}"
            );
        }
    }

    #[test]
    fn apply_patch_extracts_unique_paths_in_appearance_order_without_touching_disk() {
        let sandbox = Sandbox::new();
        let patch = concat!(
            "*** Begin Patch\n",
            "*** Environment ID: env-1\n",
            "*** Add File: a/new.txt\n",
            "+*** Add File: fake.txt\n",
            "+*** Move to: fake2.txt\n",
            "*** Update File: b/mod.rs\n",
            "*** Move to: b/renamed.rs\n",
            "@@\n",
            "-old\n",
            "+new\n",
            "*** Delete File: c/old.txt\n",
            "*** Update File: a/new.txt\n",
            "@@\n",
            "*** Move to: ignored-late.txt\n",
            "+tail\n",
            "*** End Patch",
        );
        for missing in [
            "a/new.txt",
            "b/mod.rs",
            "b/renamed.rs",
            "c/old.txt",
            "fake.txt",
            "fake2.txt",
            "ignored-late.txt",
        ] {
            assert!(!sandbox.root.join(missing).exists());
        }

        record_post(&sandbox, PATCH_TOOL, json!({"command": patch}), Some(true));

        let calls = read_session_calls(&sandbox);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].get("name"), Some(&json!(PATCH_TOOL)));
        assert_eq!(calls[0].get("action"), Some(&json!("edit")));
        assert_eq!(
            calls[0].get("paths"),
            Some(&json!([
                "a/new.txt",
                "b/mod.rs",
                "b/renamed.rs",
                "c/old.txt"
            ]))
        );
        assert_eq!(calls[0].get("command"), None);
        assert_eq!(calls[0].get("role"), None);
    }

    #[test]
    fn apply_patch_with_missing_invalid_or_malformed_command_keeps_action_and_omits_paths() {
        let sandbox = Sandbox::new();
        let inputs = [
            json!({}),
            json!({"command": 123}),
            json!({"command": ""}),
            json!({"command": "x"}),
            json!({"command": "*** Begin Patch\n*** Update File: a.txt\n"}),
            json!({"command": "*** Begin Patch\n*** End Patch"}),
            json!({"command": "*** Begin Patch\n*** Update File: a.txt\n*** Move to:   \n@@\n+x\n*** End Patch"}),
            json!({"command": "*** Begin Patch\n*** Add File: config/schema.json\nno-plus-prefix\n*** End Patch"}),
            json!({"command": "*** Begin Patch\n*** Delete File: c/old.txt\n*** Move to: ignored-delete.txt\n*** End Patch"}),
            json!({"command": "*** Begin Patch\n*** Update File: a.txt\n*** End of File\n*** End Patch"}),
        ];
        for input in &inputs {
            record_post(&sandbox, PATCH_TOOL, input.clone(), None);
        }

        let calls = read_session_calls(&sandbox);
        assert_eq!(calls.len(), inputs.len());
        for (index, input) in inputs.iter().enumerate() {
            let entry = calls.get(index).expect("call entry exists");
            assert_eq!(entry.get("action"), Some(&json!("edit")), "input: {input}");
            assert_eq!(
                entry.get("paths"),
                None,
                "apply_patch must omit paths for {input}: {entry}"
            );
        }
    }

    #[test]
    fn unknown_tool_omits_all_normalized_action_fields() {
        let sandbox = Sandbox::new();
        record_post(
            &sandbox,
            "mcp__context7__query-docs",
            json!({"libraryId": "/rust-lang/rust", "query": "fs"}),
            Some(true),
        );

        let calls = read_session_calls(&sandbox);
        assert_eq!(calls.len(), 1);
        assert_eq!(
            calls[0].get("name"),
            Some(&json!("mcp__context7__query-docs"))
        );
        assert_eq!(calls[0].get("succeeded"), Some(&json!(true)));
        for field in ["action", "command", "paths", "role"] {
            assert_eq!(
                calls[0].get(field),
                None,
                "unknown tool must omit {field}: {}",
                calls[0]
            );
        }
    }
}
