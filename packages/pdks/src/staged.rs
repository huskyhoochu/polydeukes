//! The root config as Git holds it, in the index or at HEAD, with no working-tree read and no
//! checkout filter.

use std::path::Path;
use std::process::Command;

use crate::core::config::Config;
use crate::load_config::{CONFIG_FILENAMES, LayerSource, parse_config_source};

struct Entry {
    path: String,
    oid: String,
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

fn parsed(file: Option<LayerSource>) -> Result<Option<Config>, String> {
    file.map(|file| parse_config_source(&file.source, &file.path))
        .transpose()
}

pub(crate) fn index(root: &Path) -> Result<Option<Config>, String> {
    check_root(root)?;
    parsed(text(root, index_entry(root)?)?)
}

pub(crate) fn head(root: &Path) -> Result<Option<Config>, String> {
    parsed(text(root, head_entry(root)?)?)
}

/// The config texts Git holds, neither parsed yet.
pub(crate) struct Texts {
    /// The path from Git's root to the project root, empty or ending in `/`.
    pub prefix: String,
    pub head: Option<LayerSource>,
    pub index: Option<LayerSource>,
}

fn in_repository(root: &Path) -> bool {
    std::env::var_os("GIT_DIR").is_some()
        || root
            .ancestors()
            .any(|parent| parent.join(".git").symlink_metadata().is_ok())
}

/// Whether the index holds other config entries than HEAD, whatever they contain.
pub(crate) fn changed(root: &Path) -> Result<bool, String> {
    if !in_repository(root) {
        return Ok(false);
    }
    let (head, index) = (head_listing(root)?, index_listing(root)?);
    let configs = |listing: &[u8]| -> Vec<Vec<u8>> {
        listing
            .split(|&b| b == 0)
            .filter(|record| {
                let name = record.splitn(2, |&b| b == b'\t').nth(1);
                CONFIG_FILENAMES
                    .iter()
                    .any(|config| name == Some(config.as_bytes()))
            })
            .map(<[u8]>::to_vec)
            .collect()
    };
    Ok(configs(&head) != configs(&index))
}

/// `None` outside a Git repository. Inside one, a Git that cannot answer is an error.
pub(crate) fn texts(root: &Path) -> Result<Option<Texts>, String> {
    if !in_repository(root) {
        return Ok(None);
    }
    let prefix = String::from_utf8(git(root, &["rev-parse", "--show-prefix"])?)
        .map_err(|error| error.to_string())?;
    Ok(Some(Texts {
        prefix: prefix.trim_end_matches('\n').to_string(),
        head: text(root, head_entry(root)?)?,
        index: text(root, index_entry(root)?)?,
    }))
}

fn index_entry(root: &Path) -> Result<Option<Entry>, String> {
    config_entry(&index_listing(root)?)
}

fn head_entry(root: &Path) -> Result<Option<Entry>, String> {
    config_entry(&head_listing(root)?)
}

fn index_listing(root: &Path) -> Result<Vec<u8>, String> {
    git(root, &["ls-files", "--stage", "-z"])
}

fn head_listing(root: &Path) -> Result<Vec<u8>, String> {
    // An unborn branch has a symbolic HEAD but no corresponding ref. A missing object
    // in an existing tree must still fail the comparison.
    let revision = git(root, &["rev-parse", "--revs-only", "HEAD"])?;
    if revision.is_empty() {
        git(root, &["symbolic-ref", "HEAD"])?;
        return Ok(Vec::new());
    }
    let oid = std::str::from_utf8(&revision).map_err(|e| e.to_string())?;
    // Match ls-files --stage's record shape, including the stage-zero field.
    git(
        root,
        &[
            "ls-tree",
            "-r",
            "-z",
            "--format=%(objectmode) %(objectname) 0%x09%(path)",
            oid.trim(),
        ],
    )
}

fn config_entry(listing: &[u8]) -> Result<Option<Entry>, String> {
    let mut found = None;
    for name in CONFIG_FILENAMES {
        let entry = indexed(listing, name)?;
        if entry.is_some() && found.is_some() {
            return Err("more than one Polydeukes config in Git".into());
        }
        found = found.or(entry);
    }
    Ok(found)
}

fn text(root: &Path, entry: Option<Entry>) -> Result<Option<LayerSource>, String> {
    entry
        .map(|entry| {
            Ok(LayerSource {
                source: blob(root, &entry)?,
                path: entry.path,
            })
        })
        .transpose()
}

/// `covenant validate --staged`: the validated index path and its object ID.
pub(crate) fn validate(root: &Path) -> Result<String, String> {
    check_root(root)?;
    let entry = index_entry(root)?.ok_or("no Polydeukes config in the Git index")?;
    parse_config_source(&blob(root, &entry)?, &entry.path)?;
    Ok(format!("{} {}\n", entry.path, entry.oid))
}
