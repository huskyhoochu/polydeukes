//! `hook`: translate the Antigravity payload on stdin, invoke `pdks`, and emit the protojson
//! response on stdout (exit 0 with `{"decision":"deny","reason":...}` on block, `{}` on pass/advise).

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::evidence;
use crate::translate::{EventOutcome, translate};

const DEADLINE: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(5);

fn write_stderr(text: &str) {
    let mut stderr = std::io::stderr().lock();
    #[expect(
        clippy::let_underscore_must_use,
        reason = "stderr delivery is best-effort; a closed or failing sink must not panic with exit 101"
    )]
    let _ = writeln!(stderr, "{text}");
}

fn write_stdout(value: &Value) {
    let mut stdout = std::io::stdout().lock();
    #[expect(
        clippy::let_underscore_must_use,
        reason = "stdout delivery is best-effort; a closed or failing sink must not panic with exit 101"
    )]
    let _ = writeln!(stdout, "{value}");
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Input {
    Translated,
    Failure,
}

enum Answer {
    Passed,
    Advised(String),
    FailOpen(String),
    Blocked(String),
}

pub fn run(root: &Path, pdks: &Path) -> ExitCode {
    if !root.is_dir() {
        write_stderr(&format!(
            "pdks-antigravity: project root {} does not exist; this call was not judged; run `pdks antigravity init` in the project again",
            root.display()
        ));
        write_stdout(&json!({}));
        return ExitCode::SUCCESS;
    }
    let mut raw = Vec::new();
    let translated = match std::io::stdin().lock().read_to_end(&mut raw) {
        Ok(_) => translate(&raw, root),
        Err(error) => Err(format!("cannot read stdin: {error}")),
    };
    let (conversation_id, input, document) = match translated {
        Ok(EventOutcome::Reply(reply)) => {
            write_stdout(&reply);
            return ExitCode::SUCCESS;
        }
        Ok(EventOutcome::Judge {
            conversation_id,
            ir,
        }) => (Some(conversation_id), Input::Translated, ir.to_string()),
        Err(reason) => (
            None,
            Input::Failure,
            json!({ "reason": reason }).to_string(),
        ),
    };
    match judge(pdks, root, &document, input) {
        Answer::Passed => {
            write_stdout(&json!({}));
            ExitCode::SUCCESS
        }
        Answer::Advised(advice) => {
            write_stderr(&advice);
            if let Some(conv_id) = conversation_id
                && let Err(error) = evidence::queue_advisory(root, &conv_id, &advice)
            {
                write_stderr(&format!("pdks-antigravity: {error}"));
            }
            write_stdout(&json!({}));
            ExitCode::SUCCESS
        }
        Answer::FailOpen(notice) => {
            write_stderr(&notice);
            write_stdout(&json!({}));
            ExitCode::SUCCESS
        }
        Answer::Blocked(reason) => {
            if !reason.is_empty() {
                write_stderr(&reason);
            }
            let deny_reason = if reason.is_empty() {
                "blocked by pdks covenant check".to_owned()
            } else {
                reason
            };
            // Antigravity user/workspace PreToolUse hooks fail open on non-zero exit codes;
            // blocking requires exit 0 with `{"decision": "deny", "reason": "..."}` on stdout.
            write_stdout(&json!({ "decision": "deny", "reason": deny_reason }));
            ExitCode::SUCCESS
        }
    }
}

fn judge(pdks: &Path, root: &Path, document: &str, input: Input) -> Answer {
    let mut command = Command::new(pdks);
    // `pdks` can be npm's `.cmd` file on Windows, and `cmd` would look for `node` in the project first.
    command.env("NoDefaultCurrentDirectoryInExePath", "1");
    command.args(["covenant", "check", "--enforce", "block"]);
    if input == Input::Failure {
        command.arg("--input-failure");
    }
    let mut child = match command
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            return Answer::FailOpen(format!(
                "pdks-antigravity: cannot start {}: {error}; this call was not judged; install pdks, then run `pdks antigravity init` again",
                pdks.display()
            ));
        }
    };
    let started = Instant::now();
    let (tx, rx) = mpsc::channel();
    let mut stderr = if let Some(mut pipe) = child.stderr.take() {
        if let Err(error) = thread::Builder::new().spawn(move || {
            let mut bytes = Vec::new();
            pipe.read_to_end(&mut bytes).ok();
            tx.send(bytes).ok();
        }) {
            return stop(child, &error.to_string());
        }
        None
    } else {
        drop(tx);
        Some(Vec::new())
    };
    if let Some(mut stdin) = child.stdin.take() {
        let payload = document.as_bytes().to_vec();
        if let Err(error) = thread::Builder::new().spawn(move || {
            stdin.write_all(&payload).ok();
        }) {
            return stop(child, &error.to_string());
        }
    }
    let mut status = None;
    let (status, stderr) = loop {
        let remaining = DEADLINE.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            return stop(child, "process communication deadline timed out");
        }
        if status.is_none() {
            match child.try_wait() {
                Ok(next) => status = next,
                Err(error) => return stop(child, &error.to_string()),
            }
        }
        if let Some(exit_status) = status
            && let Some(bytes) = stderr.take()
        {
            break (exit_status, bytes);
        }
        let wait = remaining.min(POLL);
        if stderr.is_none() {
            match rx.recv_timeout(wait) {
                Ok(bytes) => stderr = Some(bytes),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => stderr = Some(Vec::new()),
            }
        } else {
            sleep(wait);
        }
    };
    let stderr = String::from_utf8_lossy(&stderr).trim_end().to_owned();
    match status.code() {
        Some(0) if stderr.trim().is_empty() => Answer::Passed,
        Some(0) => Answer::Advised(stderr),
        Some(2) => Answer::Blocked(stderr),
        Some(code) if stderr.is_empty() => {
            Answer::Blocked(format!("judge returned unexpected status {code}"))
        }
        Some(_) => Answer::Blocked(stderr),
        None => {
            let reason = signal_reason(status);
            Answer::Blocked(if stderr.trim().is_empty() {
                reason
            } else {
                format!("{reason}\n{}", stderr.trim())
            })
        }
    }
}

#[cfg(unix)]
fn signal_reason(status: ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt;
    match status.signal() {
        Some(number) => format!("process terminated by signal {number}"),
        None => "process terminated by signal".to_owned(),
    }
}

#[cfg(not(unix))]
fn signal_reason(_status: ExitStatus) -> String {
    "process terminated by signal".to_owned()
}

fn stop(mut child: Child, reason: &str) -> Answer {
    child.kill().ok();
    child.wait().ok();
    Answer::Blocked(reason.to_owned())
}
