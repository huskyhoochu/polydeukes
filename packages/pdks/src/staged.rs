//! `covenant validate --staged`: the root config and its delegated file assembled from Git
//! index blobs, with no working-tree read and no checkout filter.

use std::path::Path;
use std::process::Command;

use crate::load_config::{CONFIG_FILENAMES, Loaded, load_staged};

struct Entry {
    path: String,
    oid: String,
}

impl Entry {
    fn line(&self) -> String {
        format!("{} {}\n", self.path, self.oid)
    }
}

/// Git's own index lookup (`GIT_INDEX_FILE` applies) with no replace refs, lazy fetch, file
/// system monitor or pathspec expansion.
fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .env("GIT_NO_LAZY_FETCH", "1")
        .args(["--no-replace-objects", "-c", "core.fsmonitor=false"])
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run git: {error}"))?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    Err(format!(
        "git {}: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr).trim()
    ))
}

/// The stage-0 regular-file entry at exactly `path`; a conflict, link or submodule mode is an
/// error and an absent path is `None`.
fn indexed(listing: &[u8], path: &str) -> Result<Option<Entry>, String> {
    let mut found = None;
    for record in listing.split(|&b| b == 0).filter(|r| !r.is_empty()) {
        let Some((meta, name)) = record
            .iter()
            .position(|&b| b == b'\t')
            .map(|i| record.split_at(i))
        else {
            return Err("unreadable Git index".into());
        };
        if name.get(1..) != Some(path.as_bytes()) {
            continue;
        }
        let meta = std::str::from_utf8(meta).map_err(|e| e.to_string())?;
        let fields: Vec<&str> = meta.split(' ').collect();
        let [mode, oid, stage] = fields.as_slice() else {
            return Err(format!("unreadable index entry for {path}"));
        };
        if *stage != "0" {
            return Err(format!("{path} has an unresolved conflict in the index"));
        }
        if !matches!(*mode, "100644" | "100755") {
            return Err(format!(
                "{path} is not a regular file in the index (mode {mode})"
            ));
        }
        found = Some(Entry {
            path: path.to_owned(),
            oid: (*oid).to_owned(),
        });
    }
    Ok(found)
}

fn blob(root: &Path, entry: &Entry) -> Result<String, String> {
    let bytes = git(root, &["cat-file", "blob", &entry.oid])?;
    String::from_utf8(bytes).map_err(|error| format!("{} is not UTF-8 text: {error}", entry.path))
}

fn check_root(root: &Path) -> Result<(), String> {
    if !git(root, &["rev-parse", "--show-prefix"])?
        .trim_ascii()
        .is_empty()
    {
        return Err("run it from the project root".into());
    }
    Ok(())
}

pub(crate) struct Snapshot {
    pub loaded: Loaded,
    pub source: String,
    pub path: String,
    report: String,
}

pub(crate) fn index(root: &Path) -> Result<Option<Snapshot>, String> {
    check_root(root)?;
    snapshot(root, &git(root, &["ls-files", "--stage", "-z"])?)
}

pub(crate) fn head(root: &Path) -> Result<Option<Snapshot>, String> {
    // An unborn branch has a symbolic HEAD but no corresponding ref. A missing object
    // in an existing tree must still fail the comparison.
    let revision = git(root, &["rev-parse", "--revs-only", "HEAD"])?;
    if revision.is_empty() {
        git(root, &["symbolic-ref", "HEAD"])?;
        return Ok(None);
    }
    let oid = std::str::from_utf8(&revision).map_err(|e| e.to_string())?;
    // Match ls-files --stage's record shape, including the stage-zero field.
    let listing = git(
        root,
        &[
            "ls-tree",
            "-r",
            "-z",
            "--format=%(objectmode) %(objectname) 0%x09%(path)",
            oid.trim(),
        ],
    )?;
    snapshot(root, &listing)
}

fn snapshot(root: &Path, listing: &[u8]) -> Result<Option<Snapshot>, String> {
    let mut roots = Vec::new();
    for name in CONFIG_FILENAMES {
        roots.extend(indexed(listing, name)?);
    }
    let config = match roots.as_slice() {
        [only] => only,
        [] => return Ok(None),
        _ => return Err("more than one Polydeukes config in the Git index".into()),
    };
    let delegated = |path: &str| {
        indexed(listing, path)?
            .ok_or_else(|| format!("delegation.path {path} is not in the Git index"))
    };
    let source = blob(root, config)?;
    let loaded = load_staged(root, &source, &config.path, &|path| {
        blob(root, &delegated(path)?)
    })?;
    let mut report = config.line();
    if let Some(declaration) = &loaded.config.delegation {
        report.push_str(&delegated(declaration.path())?.line());
    }
    Ok(Some(Snapshot {
        loaded,
        source,
        path: config.path.clone(),
        report,
    }))
}

/// List the validated index paths and object IDs.
pub(crate) fn validate(root: &Path) -> Result<String, String> {
    index(root)?
        .map(|snapshot| snapshot.report)
        .ok_or_else(|| "no Polydeukes config in the Git index".into())
}
