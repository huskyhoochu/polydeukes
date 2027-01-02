//! `hook`: translate the payload on stdin, have the judge decide, and answer the host.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use serde_json::json;

use crate::translate::translate;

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Input {
    Translated,
    Failure,
}

struct Answer {
    allowed: bool,
    stderr: String,
}

impl Answer {
    fn blocked(reason: impl Into<String>) -> Self {
        Self {
            allowed: false,
            stderr: reason.into(),
        }
    }
}

pub fn run(root: &Path, pdks: &Path) -> ExitCode {
    // Checked before any event is translated: recording evidence would recreate a missing root.
    if !root.is_dir() {
        write_stderr(&format!(
            "pdks-codex: project root {} does not exist; this call was not judged; run `pdks codex init` in the project again",
            root.display()
        ));
        return ExitCode::SUCCESS;
    }
    let mut raw = Vec::new();
    let translated = match std::io::stdin().lock().read_to_end(&mut raw) {
        Ok(_) => translate(&raw, root),
        Err(error) => Err(format!("cannot read stdin: {error}")),
    };
    let (input, document) = match translated {
        Ok(Some(ir)) => (Input::Translated, ir.to_string()),
        // A recorded lifecycle event is not judged.
        Ok(None) => return ExitCode::SUCCESS,
        Err(reason) => (Input::Failure, json!({ "reason": reason }).to_string()),
    };
    let answer = judge(pdks, root, &document, input);
    if !answer.stderr.is_empty() {
        write_stderr(&answer.stderr);
    }
    if answer.allowed {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    }
}

/// Run the judge on one input document. A judge that cannot start lets the call proceed; one that
/// started allows the call only by exiting 0.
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
        // Without the judge nothing can be decided, so the call proceeds and the user is told.
        Err(error) => {
            return Answer {
                allowed: true,
                stderr: format!(
                    "pdks-codex: cannot start {}: {error}; this call was not judged; install pdks, then run `pdks codex init` again",
                    pdks.display()
                ),
            };
        }
    };
    let started = Instant::now();
    let (tx, rx) = mpsc::channel();
    // Drain stderr concurrently so output past the OS pipe buffer cannot stall the child before
    // exit; the reader detaches on timeout so a descendant keeping stderr open cannot extend it.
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
        // Written beside the deadline loop, which a judge that does not read would otherwise hold up.
        // One that exits before reading closes the pipe; its status still decides.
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
        Some(0) => Answer {
            allowed: true,
            stderr,
        },
        Some(2) => Answer::blocked(stderr),
        Some(code) if stderr.is_empty() => {
            Answer::blocked(format!("judge returned unexpected status {code}"))
        }
        Some(_) => Answer::blocked(stderr),
        None => {
            let reason = signal_reason(status);
            Answer::blocked(if stderr.trim().is_empty() {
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
    Answer::blocked(reason)
}
