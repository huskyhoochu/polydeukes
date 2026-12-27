//! What the test files share: a canonical fixture root, a recording spawn seam, and one call of
//! every verb. Each test binary compiles this module and uses only part of it.
#![allow(dead_code, reason = "each test binary uses a part of this module")]

use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use polydeukes_sdk::{
    CheckChangeSetSpec, CheckCovenantSpec, CheckCovenantVerdict, CovenantInput,
    MemorySearchOutcome, MemorySearchSpec, SpawnOutcome, SpawnSpec, check_change_set,
    check_covenant, memory_search,
};
use tempfile::TempDir;

/// A two-word query the CLI must receive as one argument.
pub const QUERY: &str = "hook block";
pub const EMPTY_OUTPUT: &str = "{\"results\":[]}";
/// A consumer's own diff, as `git diff` prints it.
pub const DIFF: &str = "diff --git a/src/answer.ts b/src/answer.ts\n--- a/src/answer.ts\n+++ b/src/answer.ts\n@@ -1 +1 @@\n-export const answer = 41;\n+export const answer = 42;\n";
/// A host layer and a row file, both outside the judged tree.
pub const LAYER_PATH: &str = "/host/policy/discipline-layer.json";
pub const TELEMETRY_PATH: &str = "/host/logs/roi.log";
/// An absolute path no install provides; the seam never runs it.
pub const FIXTURE_PDKS: &str = if cfg!(windows) {
    r"C:\fixture\pdks"
} else {
    "/fixture/pdks"
};

/// A fixture tree whose path is canonical, so a path computed from it agrees with one
/// computed through the filesystem (macOS hands out `/var/...` for `/private/var/...`).
pub fn fixture_root() -> (TempDir, PathBuf) {
    let dir = tempfile::Builder::new()
        .prefix("pdks-sdk-rust-")
        .tempdir()
        .expect("tempdir");
    let root = dir.path().canonicalize().expect("canonical tempdir");
    (dir, root)
}

pub fn empty_input() -> CovenantInput {
    CovenantInput::builder()
        .tool_calls(vec![])
        .subagent_spawns(vec![])
        .user_messages(vec![])
        .try_into()
        .expect("every required field is set")
}

/// A seam that records every spec it is handed and answers the same outcome for each.
pub struct RecordingSeam {
    calls: RefCell<Vec<SpawnSpec>>,
    answer: Box<dyn Fn() -> io::Result<SpawnOutcome>>,
}

impl RecordingSeam {
    /// Status 0 with an empty search on stdout.
    pub fn new() -> Self {
        Self::answering(Some(0), EMPTY_OUTPUT, "")
    }

    pub fn answering(status: Option<i32>, stdout: &str, stderr: &str) -> Self {
        let outcome = SpawnOutcome {
            status,
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        };
        Self {
            calls: RefCell::default(),
            answer: Box::new(move || Ok(outcome.clone())),
        }
    }

    pub fn failing(kind: io::ErrorKind, message: &'static str) -> Self {
        Self {
            calls: RefCell::default(),
            answer: Box::new(move || Err(io::Error::new(kind, message))),
        }
    }

    pub fn spawn(&self, spec: SpawnSpec) -> io::Result<SpawnOutcome> {
        self.calls.borrow_mut().push(spec);
        (self.answer)()
    }

    pub fn calls(&self) -> std::cell::Ref<'_, Vec<SpawnSpec>> {
        self.calls.borrow()
    }
}

/// `check_covenant`, `check_change_set`, and `memory_search` once each, in that order.
pub fn every_verb(
    root: &Path,
    executable: Option<&Path>,
    timeout: Option<Duration>,
    spawn: Option<&dyn Fn(SpawnSpec) -> io::Result<SpawnOutcome>>,
) -> (
    CheckCovenantVerdict,
    CheckCovenantVerdict,
    MemorySearchOutcome,
) {
    (
        check_covenant(CheckCovenantSpec {
            repo_root: root,
            input: &empty_input(),
            enforce: None,
            config_layer: None,
            telemetry_path: None,
            executable,
            timeout,
            spawn,
        }),
        check_change_set(CheckChangeSetSpec {
            repo_root: root,
            diff: DIFF,
            enforce: None,
            config_layer: None,
            telemetry_path: None,
            executable,
            timeout,
            spawn,
        }),
        memory_search(MemorySearchSpec {
            root,
            query: QUERY,
            limit: None,
            executable,
            timeout,
            spawn,
        }),
    )
}

/// The reasons of three calls that must all have failed to answer.
pub fn failure_reasons(
    outcomes: (
        CheckCovenantVerdict,
        CheckCovenantVerdict,
        MemorySearchOutcome,
    ),
) -> [String; 3] {
    [
        unjudged(outcomes.0),
        unjudged(outcomes.1),
        unavailable(outcomes.2),
    ]
}

pub fn unjudged(verdict: CheckCovenantVerdict) -> String {
    match verdict {
        CheckCovenantVerdict::Unjudged { reason } => reason,
        other => panic!("expected unjudged, got {other:?}"),
    }
}

pub fn unavailable(outcome: MemorySearchOutcome) -> String {
    match outcome {
        MemorySearchOutcome::Unavailable { reason } => reason,
        other => panic!("expected unavailable, got {other:?}"),
    }
}
