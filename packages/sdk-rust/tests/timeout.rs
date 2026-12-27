//! A spec's `timeout` is the deadline the spawn enforces on the child, measured from the
//! spawn. Past it a covenant verb answers `Unjudged` and the memory verb `Unavailable`, each
//! naming the deadline. A caller's spawn receives the same deadline on `SpawnSpec.timeout`.
//! `standalone_contract.rs` holds the default spawn to it with real children.
#![expect(clippy::panic, reason = "test assertions fail loudly by design")]

mod common;

use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

use common::{FIXTURE_PDKS, RecordingSeam, every_verb, failure_reasons, fixture_root};

const DEADLINE: Duration = Duration::from_millis(200);

#[test]
fn every_verb_hands_its_spawn_the_deadline_it_was_given_or_none() {
    // A verb that builds `SpawnSpec` with `timeout: None` hides the deadline from a caller's
    // spawn; one that fills a deadline of its own bounds a wait nobody asked to bound.
    let (_dir, root) = fixture_root();
    for timeout in [Some(DEADLINE), None] {
        let seam = RecordingSeam::new();

        every_verb(
            &root,
            Some(Path::new(FIXTURE_PDKS)),
            timeout,
            Some(&|s| seam.spawn(s)),
        );

        let handed: Vec<_> = seam.calls().iter().map(|call| call.timeout).collect();
        assert_eq!(handed, [timeout; 3]);
    }
}

#[test]
fn a_failed_spawn_names_the_deadline_only_when_one_was_set_and_passed() {
    // The generic spawn-failure reason would read a hung judge as a missing one; a verb that
    // matches on the error kind alone prints "within None", and one that matches on the
    // deadline alone hides the error. A verb that retries hands the seam a fourth call.
    let (_dir, root) = fixture_root();
    let spawn_failure = "could not be spawned: spawn EACCES";
    for (kind, timeout, expected) in [
        (
            ErrorKind::TimedOut,
            Some(DEADLINE),
            "did not answer within 200ms",
        ),
        (ErrorKind::TimedOut, None, spawn_failure),
        (ErrorKind::PermissionDenied, Some(DEADLINE), spawn_failure),
        (ErrorKind::PermissionDenied, None, spawn_failure),
    ] {
        let seam = RecordingSeam::failing(kind, "spawn EACCES");

        let reasons = failure_reasons(every_verb(
            &root,
            Some(Path::new(FIXTURE_PDKS)),
            timeout,
            Some(&|s| seam.spawn(s)),
        ));

        let subjects = ["the judge", "the judge", "pdks memory"];
        assert_eq!(
            reasons,
            subjects.map(|subject| format!("{subject} {expected}")),
            "{kind:?} under {timeout:?}"
        );
        assert_eq!(seam.calls().len(), 3, "{kind:?} under {timeout:?}");
    }
}
