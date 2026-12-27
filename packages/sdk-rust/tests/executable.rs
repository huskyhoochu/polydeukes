//! A spec that names its `executable` runs that file and nothing else: the file is the
//! command, the verb is its first argument, and `PATH` is not consulted. A relative path
//! resolves against the calling process's cwd. The file is not inspected ahead of the spawn, so
//! one that cannot run comes back through the spawn failure branch each verb already has.
#![expect(
    clippy::indexing_slicing,
    clippy::panic,
    reason = "test assertions fail loudly by design"
)]

mod common;

use std::path::Path;

use common::{FIXTURE_PDKS, QUERY, RecordingSeam, every_verb, failure_reasons, fixture_root};
use polydeukes_sdk::SpawnSpec;

/// What the seam is handed by every verb, from `root` with `executable`.
fn spawns_of_every_verb(root: &Path, executable: &Path) -> Vec<SpawnSpec> {
    let seam = RecordingSeam::new();
    every_verb(root, Some(executable), None, Some(&|s| seam.spawn(s)));
    let calls = seam.calls().clone();
    assert_eq!(calls.len(), 3);
    calls
}

#[test]
fn an_absolute_executable_is_the_command_and_the_verb_its_first_argument() {
    // A launcher prefix would move the verb; a query split on spaces, or a memory call without
    // `--json`, is another command line than the one the CLI reads.
    let (_dir, root) = fixture_root();

    let calls = spawns_of_every_verb(&root, Path::new(FIXTURE_PDKS));

    for call in &calls {
        assert_eq!(call.command, FIXTURE_PDKS);
        assert_eq!(call.cwd, root);
    }
    assert_eq!(
        calls[0].args,
        ["covenant", "check", "--enforce", "block", "--unattended"]
    );
    assert_eq!(
        calls[1].args,
        ["covenant", "check", "--diff", "--enforce", "block"]
    );
    assert_eq!(calls[2].args, ["memory", "search", QUERY, "--json"]);
    assert_eq!(calls[2].stdin, [] as [u8; 0]);
}

#[test]
fn a_relative_executable_resolves_against_the_calling_process_cwd_not_the_root() {
    // The root is a tempdir, never the process cwd, so a resolution that joins the relative
    // path onto the root (or passes it through for the child to resolve from its cwd, which
    // is the root) names a file the caller never meant.
    let (_dir, root) = fixture_root();
    let cwd = std::env::current_dir().expect("cwd");
    assert_ne!(cwd, root);

    for call in spawns_of_every_verb(&root, Path::new("tools/pdks")) {
        assert_eq!(Path::new(&call.command), cwd.join("tools/pdks"));
        assert!(Path::new(&call.command).is_absolute());
    }
}

#[test]
fn an_executable_that_cannot_be_spawned_is_unjudged_or_unavailable_through_the_spawn_branch() {
    // A crate that inspects the file first, or falls back to `PATH`, answers something else.
    let (_dir, root) = fixture_root();

    let reasons = failure_reasons(every_verb(&root, Some(&root.join("missing")), None, None));

    assert_spawn_failures(&reasons);
}

#[cfg(unix)]
#[test]
fn a_symlinked_executable_is_the_command_as_named_not_its_target() {
    // The target exists, so a crate that canonicalizes the path whenever it can would hand
    // the seam the target; the missing files the other cases name would not show that.
    let (_dir, root) = fixture_root();
    let target = root.join("pdks-linux-x64");
    std::fs::write(&target, "").expect("link target");
    let link = root.join("pdks");
    std::os::unix::fs::symlink(&target, &link).expect("symlink");

    for call in spawns_of_every_verb(&root, &link) {
        assert_eq!(call.command, link.to_string_lossy());
    }
}

#[test]
fn an_empty_executable_spawns_nothing_rather_than_falling_back() {
    // Reading an empty explicit path as absent would execute a judge the caller did not select.
    let (_dir, root) = fixture_root();
    let seam = RecordingSeam::new();

    let reasons = failure_reasons(every_verb(
        &root,
        Some(Path::new("")),
        None,
        Some(&|s| seam.spawn(s)),
    ));

    assert_spawn_failures(&reasons);
    assert!(seam.calls().is_empty());
}

fn assert_spawn_failures(reasons: &[String; 3]) {
    for (reason, subject) in reasons
        .iter()
        .zip(["the judge", "the judge", "pdks memory"])
    {
        assert!(
            reason.starts_with(&format!("{subject} could not be spawned: ")),
            "{reason}"
        );
    }
}
