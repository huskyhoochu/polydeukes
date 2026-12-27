//! `check_covenant` is the whole crate: one input in, one `pdks covenant check` spawn, the
//! child's status and stderr back as a verdict value. It judges nothing, writes no row, and
//! neither adds to nor removes from the input. Every case injects the `spawn` seam and reads
//! what the seam was handed — command, args, cwd, stdin — because those four values are the
//! contract between this crate and the judge process, and the status → verdict table.
#![expect(
    clippy::indexing_slicing,
    clippy::panic,
    reason = "test assertions fail loudly by design"
)]

mod common;

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use common::{FIXTURE_PDKS, LAYER_PATH, RecordingSeam, TELEMETRY_PATH, empty_input, fixture_root};
use polydeukes_sdk::{
    CheckCovenantSpec, CheckCovenantVerdict, CovenantInput, Enforce, FileChange, SpawnOutcome,
    SpawnSpec, ToolCall, Tools, check_covenant,
};
use serde_json::Value;

/// Injected fixture values — the consumer's own tool roster and a target it writes.
const WRITE_FILE: &str = "writeFile";
const RM: &str = "rm";
const EXEC: &str = "exec";
const COMMAND_ARG: &str = "command";
const TARGET: &str = "src/answer.ts";
const CONTENT: &str = "export const answer = 42;\n";
/// What the child must be asked to run, under each posture.
const BLOCK_ARGS: [&str; 5] = ["covenant", "check", "--enforce", "block", "--unattended"];
const ADVISE_ARGS: [&str; 5] = ["covenant", "check", "--enforce", "advise", "--unattended"];

/// The consumer-built input: one write under the consumer's own roster, no `session`, no `actor`.
fn write_input() -> CovenantInput {
    let mut args = serde_json::Map::new();
    args.insert("path".into(), Value::String(TARGET.into()));
    args.insert("content".into(), Value::String(CONTENT.into()));
    let call: ToolCall = ToolCall::builder()
        .name(WRITE_FILE)
        .args(args)
        .file_change(FileChange::Create {
            path: TARGET.into(),
            post: CONTENT.into(),
        })
        .try_into()
        .expect("every required field is set");
    let tools: Tools = Tools::builder()
        .mutating(vec![WRITE_FILE.into(), RM.into()])
        .shell(vec![EXEC.into()])
        .command_args(vec![COMMAND_ARG.into()])
        .try_into()
        .expect("every required field is set");
    CovenantInput::builder()
        .tool_calls(vec![call])
        .subagent_spawns(vec![])
        .user_messages(vec![])
        .tools(tools)
        .try_into()
        .expect("every required field is set")
}

/// The spec every case starts from: default posture, no layer, no row path, the seam injected.
fn spec<'a>(
    repo_root: &'a Path,
    input: &'a CovenantInput,
    spawn: &'a dyn Fn(SpawnSpec) -> io::Result<SpawnOutcome>,
) -> CheckCovenantSpec<'a> {
    CheckCovenantSpec {
        repo_root,
        input,
        enforce: None,
        config_layer: None,
        telemetry_path: None,
        executable: Some(Path::new(FIXTURE_PDKS)),
        timeout: None,
        spawn: Some(spawn),
    }
}

#[test]
fn each_option_changes_only_its_own_arguments() {
    // `advise` by default turns every break into exit 0 with no one reading stderr; a level
    // rendered as `Block` is refused as usage; a path dropped, resolved here, or put under the
    // other flag hands the child another file or none. The command, the cwd, and the input's own
    // JSON on stdin are the same in every case.
    let (_dir, root) = fixture_root();
    let input = write_input();
    let layer = ["--config-layer", LAYER_PATH];
    let telemetry = ["--telemetry-path", TELEMETRY_PATH];
    for (enforce, config_layer, telemetry_path, expected) in [
        (None, None, None, BLOCK_ARGS.to_vec()),
        (Some(Enforce::Block), None, None, BLOCK_ARGS.to_vec()),
        (Some(Enforce::Advise), None, None, ADVISE_ARGS.to_vec()),
        (
            None,
            Some(LAYER_PATH),
            None,
            [&BLOCK_ARGS[..], &layer].concat(),
        ),
        (
            None,
            None,
            Some(TELEMETRY_PATH),
            [&BLOCK_ARGS[..], &telemetry].concat(),
        ),
        (
            Some(Enforce::Advise),
            Some(LAYER_PATH),
            Some(TELEMETRY_PATH),
            [&ADVISE_ARGS[..], &layer, &telemetry].concat(),
        ),
    ] {
        let seam = RecordingSeam::new();
        let spawn = |s| seam.spawn(s);

        drop(check_covenant(CheckCovenantSpec {
            enforce,
            config_layer: config_layer.map(Path::new),
            telemetry_path: telemetry_path.map(Path::new),
            ..spec(&root, &input, &spawn)
        }));

        let calls = seam.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].args, expected);
        assert_eq!(calls[0].command, FIXTURE_PDKS);
        assert_eq!(calls[0].cwd, root);
        let sent: Value = serde_json::from_slice(&calls[0].stdin).expect("stdin is JSON");
        assert_eq!(sent, serde_json::to_value(&input).expect("input is JSON"));
    }
}

#[test]
fn an_input_with_no_actor_session_or_tools_travels_without_them() {
    // The host proves session evidence; this crate is not a host. A crate that fills in
    // `session`, an `actor`, or an empty `tools` roster makes the judge read a proof
    // nobody gave.
    let (_dir, root) = fixture_root();
    let input = empty_input();
    let seam = RecordingSeam::new();

    drop(check_covenant(spec(&root, &input, &|s| seam.spawn(s))));

    let sent: Value = serde_json::from_slice(&seam.calls()[0].stdin).expect("stdin is JSON");
    let keys: Vec<&String> = sent.as_object().expect("an object").keys().collect();
    assert_eq!(keys, ["subagentSpawns", "toolCalls", "userMessages"]);
}

#[test]
fn the_child_status_is_the_verdict_and_its_stderr_the_text() {
    // Only 0 upholds and only 2 is a break: a crash (1), an unreadable input (3), or a child
    // killed before it left a status is no verdict, and `unwrap_or(0)` reads that kill as
    // uphold. Stderr comes back verbatim; with nothing on it the status is all there is to say.
    let upheld = |text: &str| CheckCovenantVerdict::Upheld {
        advisories: text.into(),
    };
    let blocked = |text: &str| CheckCovenantVerdict::Blocked {
        reason: text.into(),
    };
    let unjudged = |text: &str| CheckCovenantVerdict::Unjudged {
        reason: text.into(),
    };
    let crash = "TypeError: covenant.x is not a function";
    let refused = "covenant check failed closed: input carries no subagentSpawns array\n";
    let (_dir, root) = fixture_root();
    let input = write_input();
    for (status, stderr, expected) in [
        (Some(0), "advised: no-todo\n", upheld("advised: no-todo\n")),
        (Some(2), "self-mod: .codex\n", blocked("self-mod: .codex\n")),
        (Some(1), crash, unjudged(crash)),
        (Some(3), refused, unjudged(refused)),
        (
            Some(3),
            "",
            unjudged("the judge exited with status 3 instead of a verdict"),
        ),
        (
            None,
            "",
            unjudged("the judge was killed by a signal before it answered"),
        ),
    ] {
        let seam = RecordingSeam::answering(status, "", stderr);

        let verdict = check_covenant(spec(&root, &input, &|s| seam.spawn(s)));

        assert_eq!(verdict, expected, "status {status:?}, stderr {stderr:?}");
    }
}

#[test]
fn a_relative_repo_root_resolves_from_the_current_directory_and_spawns_absolute_paths() {
    // A relative cwd handed to the child is read against the host cwd.
    let (_dir, workspace) = fixture_root();
    let repo_root = workspace.join("apps").join("consumer");
    fs::create_dir_all(&repo_root).expect("nested repo_root");
    let cwd = std::env::current_dir()
        .expect("cwd")
        .canonicalize()
        .expect("canonical cwd");
    let names = |path: &Path| -> PathBuf {
        path.components()
            .filter(|part| matches!(part, Component::Normal(_)))
            .collect()
    };
    let mut relative: PathBuf = names(&cwd).iter().map(|_| "..").collect();
    relative.push(names(&repo_root));
    let input = write_input();
    let seam = RecordingSeam::new();

    drop(check_covenant(spec(&relative, &input, &|s| seam.spawn(s))));

    let calls = seam.calls();
    assert_eq!(calls.len(), 1);
    assert!(Path::new(&calls[0].command).is_absolute());
    assert!(calls[0].cwd.is_absolute());
    assert_eq!(calls[0].args, BLOCK_ARGS);
    assert_eq!(calls[0].cwd.canonicalize().expect("cwd exists"), repo_root);
}
