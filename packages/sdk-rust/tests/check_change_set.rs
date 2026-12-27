//! `check_change_set` is `check_covenant` with one more argument and another stdin: a unified
//! diff goes to `pdks covenant check --diff` byte for byte, and the child's status and stderr
//! come back as the same verdict value. Every case injects the `spawn` seam and reads what it
//! was handed, because the argv and the stdin are the only two places this verb can differ
//! from its sibling, and the status → verdict table is the one place it must not.
#![expect(
    clippy::indexing_slicing,
    clippy::panic,
    reason = "test assertions fail loudly by design"
)]

mod common;

use std::io;
use std::path::Path;

use common::{DIFF, FIXTURE_PDKS, LAYER_PATH, RecordingSeam, TELEMETRY_PATH, fixture_root};
use polydeukes_sdk::{
    CheckChangeSetSpec, CheckCovenantVerdict, Enforce, SpawnOutcome, SpawnSpec, check_change_set,
};

/// What the child must be asked to run, under each posture.
const BLOCK_ARGS: [&str; 5] = ["covenant", "check", "--diff", "--enforce", "block"];
const ADVISE_ARGS: [&str; 5] = ["covenant", "check", "--diff", "--enforce", "advise"];

/// The spec every case starts from: default posture, no layer, no row path, the seam injected.
fn spec<'a>(
    repo_root: &'a Path,
    diff: &'a str,
    spawn: &'a dyn Fn(SpawnSpec) -> io::Result<SpawnOutcome>,
) -> CheckChangeSetSpec<'a> {
    CheckChangeSetSpec {
        repo_root,
        diff,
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
    // Without `--diff` the child parses the diff as an input IR and exits 2 on every call;
    // `advise` by default lands every break at exit 0 with nobody reading stderr; a path
    // dropped, resolved here, or put under the other flag hands the child another file or none; a
    // stdin that is not the diff byte for byte is a change set this crate edited.
    let (_dir, root) = fixture_root();
    let paths = [
        "--config-layer",
        LAYER_PATH,
        "--telemetry-path",
        TELEMETRY_PATH,
    ];
    for (enforce, config_layer, telemetry_path, expected) in [
        (None, None, None, BLOCK_ARGS.to_vec()),
        (Some(Enforce::Advise), None, None, ADVISE_ARGS.to_vec()),
        (
            None,
            Some(LAYER_PATH),
            Some(TELEMETRY_PATH),
            [&BLOCK_ARGS[..], &paths].concat(),
        ),
    ] {
        let seam = RecordingSeam::new();
        let spawn = |s| seam.spawn(s);

        drop(check_change_set(CheckChangeSetSpec {
            enforce,
            config_layer: config_layer.map(Path::new),
            telemetry_path: telemetry_path.map(Path::new),
            ..spec(&root, DIFF, &spawn)
        }));

        let calls = seam.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].args, expected);
        assert_eq!(calls[0].command, FIXTURE_PDKS);
        assert_eq!(calls[0].cwd, root);
        assert_eq!(calls[0].stdin, DIFF.as_bytes());
    }
}

#[test]
fn an_empty_diff_is_sent_as_is_and_judged() {
    // Nothing changed is a change set the judge answers (exit 0, no row). A crate that
    // short-circuits an empty diff — as `Upheld` without spawning, or as `Unjudged` —
    // answers for the judge.
    let (_dir, root) = fixture_root();
    let seam = RecordingSeam::new();

    let verdict = check_change_set(spec(&root, "", &|s| seam.spawn(s)));

    assert_eq!(seam.calls().len(), 1);
    assert_eq!(seam.calls()[0].stdin, [] as [u8; 0]);
    assert!(matches!(verdict, CheckCovenantVerdict::Upheld { .. }));
}
