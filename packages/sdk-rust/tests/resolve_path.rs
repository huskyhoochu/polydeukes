//! Every verb selects the first executable pdks in an absolute PATH directory.
//! Environment mutations are serialized and restored after each test.
#![expect(
    clippy::indexing_slicing,
    clippy::panic,
    reason = "test assertions fail loudly by design"
)]

mod common;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use common::{QUERY, RecordingSeam, every_verb, failure_reasons, fixture_root};
use polydeukes_sdk::{MemorySearchOutcome, MemorySearchSpec, memory_search};
use tempfile::TempDir;

const EXECUTABLE_NAME: &str = if cfg!(windows) { "pdks.exe" } else { "pdks" };

/// A regular file at `path` with the exec bit when `executable`.
fn write_executable(path: &Path, executable: bool) {
    fs::write(path, "#!/bin/sh\n").expect("fake executable");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if executable { 0o755 } else { 0o644 };
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("chmod");
    }
    let _ = executable;
}

/// A directory holding one `pdks` regular file; returns the directory and that file.
fn dir_with_pdks(executable: bool) -> (TempDir, PathBuf, PathBuf) {
    let (dir, path) = fixture_root();
    let pdks = path.join(EXECUTABLE_NAME);
    write_executable(&pdks, executable);
    (dir, path, pdks)
}

/// The one command the seam was handed.
fn only_command(seam: &RecordingSeam) -> String {
    let calls = seam.calls();
    assert_eq!(calls.len(), 1, "one spawn");
    calls[0].command.clone()
}

fn search(root: &Path, seam: &RecordingSeam) -> MemorySearchOutcome {
    memory_search(MemorySearchSpec {
        root,
        query: QUERY,
        limit: None,
        executable: None,
        timeout: None,
        spawn: Some(&|s| seam.spawn(s)),
    })
}

/// Tests share a process-wide PATH, so each mutation holds this lock.
static PATH_LOCK: Mutex<()> = Mutex::new(());

/// Restores the original `PATH` when dropped, so a failed assertion leaves none of the
/// fixture directories on it for the rest of the process.
struct PathRestore(Option<OsString>);

impl PathRestore {
    #[expect(
        unsafe_code,
        reason = "edition 2024 makes environment mutation unsafe; the test runs single-threaded"
    )]
    fn set(entries: &[&Path]) -> Self {
        let original = std::env::var_os("PATH");
        let joined = std::env::join_paths(entries).expect("fixture entries join into one PATH");
        unsafe { std::env::set_var("PATH", joined) };
        Self(original)
    }

    #[expect(
        unsafe_code,
        reason = "edition 2024 makes environment mutation unsafe; the test runs single-threaded"
    )]
    fn unset() -> Self {
        let original = std::env::var_os("PATH");
        unsafe { std::env::remove_var("PATH") };
        Self(original)
    }
}

impl Drop for PathRestore {
    #[expect(
        unsafe_code,
        reason = "edition 2024 makes environment mutation unsafe; the test runs single-threaded"
    )]
    fn drop(&mut self) {
        match &self.0 {
            Some(original) => unsafe { std::env::set_var("PATH", original) },
            None => unsafe { std::env::remove_var("PATH") },
        }
    }
}

fn path_lock() -> MutexGuard<'static, ()> {
    PATH_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[test]
fn no_path_entry_spawns_nothing_and_names_pdks_and_path() {
    // Spawning nothing is the fail-closed answer: an `Empty` or `Upheld` here reads a
    // host with no umbrella as one that answered. An unset `PATH` read as an error would turn
    // the reason into a spawn failure, and read as `.` would search the process cwd.
    let _lock = path_lock();
    let (_root_dir, root) = fixture_root();
    let (_empty_dir, empty_dir) = fixture_root();
    for (state, change) in [
        ("empty", (|dir| PathRestore::set(&[dir])) as fn(&Path) -> _),
        ("unset", |_| PathRestore::unset()),
    ] {
        let _path = change(&empty_dir);
        let seam = RecordingSeam::new();

        let reasons = failure_reasons(every_verb(&root, None, None, Some(&|s| seam.spawn(s))));

        for reason in reasons {
            assert!(
                reason.contains("pdks") && reason.contains("PATH"),
                "{state} PATH: {reason}"
            );
        }
        assert!(seam.calls().is_empty(), "{state} PATH");
    }
}

#[cfg(unix)]
#[test]
fn a_pdks_without_the_exec_bit_or_a_pdks_directory_is_skipped_and_the_first_executable_wins() {
    // A file the kernel would refuse to exec, or a directory of that name, is not the
    // executable: a lookup that takes the first name match hands the host a spawn that
    // fails with EACCES, and one that stops at the first miss never reaches the real one.
    // Two executables after them: a lookup that takes the last match, or collects every
    // match and sorts, runs the one the operator put second.
    let _lock = path_lock();
    let (_root_dir, root) = fixture_root();
    let (_plain_dir, plain_dir, _) = dir_with_pdks(false);
    let (_dir_dir, dir_dir) = fixture_root();
    fs::create_dir(dir_dir.join(EXECUTABLE_NAME)).expect("a directory named pdks");
    let (_first_dir, first_dir, first) = dir_with_pdks(true);
    let (_second_dir, second_dir, _) = dir_with_pdks(true);
    let _path = PathRestore::set(&[&plain_dir, &dir_dir, &first_dir, &second_dir]);
    let seam = RecordingSeam::new();

    search(&root, &seam);

    assert_eq!(only_command(&seam), first.to_string_lossy());

    // With no executable entry after them, the same two are not a fallback either.
    let _path = PathRestore::set(&[&plain_dir, &dir_dir]);
    let seam = RecordingSeam::new();

    let reason = common::unavailable(search(&root, &seam));

    assert!(
        reason.contains("pdks"),
        "reason starts with the shared head: {reason}"
    );
    assert_eq!(seam.calls().len(), 0);
}

#[cfg(unix)]
#[test]
fn a_pdks_symlink_to_an_executable_is_used_and_a_dangling_one_is_skipped() {
    // A `pdks` that is a symlink is what a package manager's bin directory holds, and
    // the command stays the `PATH` entry joined with the name — what the operator put on
    // `PATH`. A lookup that refuses symlinks as "not a regular file" skips every such
    // install; one that reads the link itself as a file hands the host a dangling target.
    let _lock = path_lock();
    let (_root_dir, root) = fixture_root();
    let (_dangling_dir, dangling_dir) = fixture_root();
    std::os::unix::fs::symlink(
        dangling_dir.join("gone"),
        dangling_dir.join(EXECUTABLE_NAME),
    )
    .expect("dangling symlink");
    let (_link_dir, link_dir) = fixture_root();
    let target = link_dir.join("real-pdks");
    write_executable(&target, true);
    let link = link_dir.join(EXECUTABLE_NAME);
    std::os::unix::fs::symlink(&target, &link).expect("symlink to the executable");
    let _path = PathRestore::set(&[&dangling_dir, &link_dir]);
    let seam = RecordingSeam::new();

    search(&root, &seam);

    assert_eq!(only_command(&seam), link.to_string_lossy());
}

#[test]
fn a_relative_or_empty_path_entry_is_skipped_for_the_first_absolute_one() {
    // A relative entry and an empty entry only resolve against the process cwd, which is
    // not the root: a lookup that joins them anyway runs whatever file the test binary
    // happens to sit beside, or spawns a command whose path means something else to the
    // child. The absolute entry after them is the one chosen.
    let _lock = path_lock();
    let (_root_dir, root) = fixture_root();
    let (_abs_dir, abs_dir, pdks) = dir_with_pdks(true);
    let _path = PathRestore::set(&[Path::new("rel-dir"), Path::new(""), &abs_dir]);
    let seam = RecordingSeam::new();

    search(&root, &seam);

    assert_eq!(only_command(&seam), pdks.to_string_lossy());
}
