//! The self-mod meta-covenant: a mutating tool call that targets a protected path breaks.
//!
//! Only the call's own axis is judged: a non-mutating call that merely mentions a protected
//! path is upheld, because run-all co-existence with the other meta-covenants depends on it.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::dispatch::{Judge, Registration};
use super::mention::{
    Location, entry_points_outside, locate, mentions_path, path_matches_protected,
    proven_change_path,
};
use super::run_covenant::Judgment;
use crate::core::path_text::{destination, on_disk, resolve_from, slashed};
use crate::core::protocol::ToolCall;

/// Arguments that hold what an edit reads or writes, never where. A name missing here is read as a
/// path, so an unknown tool stays compared.
const TEXT_ARGS: [&str; 7] = [
    "old_string",
    "new_string",
    "content",
    "new_source",
    "cell_id",
    "cell_type",
    "edit_mode",
];

/// Every string in `value` that may name a path, at any depth. An empty one names no file, yet
/// joined to a directory it would name that directory.
fn path_texts<'a>(value: &'a Value, out: &mut Vec<&'a str>) {
    match value {
        Value::String(text) if !text.is_empty() => out.push(text),
        Value::Array(items) => items.iter().for_each(|item| path_texts(item, out)),
        Value::Object(fields) => fields
            .iter()
            .filter(|(name, field)| !(field.is_string() && TEXT_ARGS.contains(&name.as_str())))
            .for_each(|(_, field)| path_texts(field, out)),
        _ => {}
    }
}

fn followed(path: &Path) -> Option<PathBuf> {
    destination(path, &mut 40, &mut Vec::new())
}

/// The places `text` can lead to when it is read from `base`, relative to a root when below it:
/// `..` folded before links are followed, as an adapter folds it, and after, as the system does.
/// Each is taken with its last name followed, which a write changes, and with that name kept,
/// which a removal or a replacement changes. A place that cannot be followed is left out, because
/// no write reaches it either.
fn places(text: &str, base: &Path, roots: &[PathBuf]) -> Vec<String> {
    let path = on_disk(&slashed(text));
    let folded = resolve_from(base, &path.to_string_lossy());
    let joined = base.join(path);
    let entry = |path: &Path| Some(followed(path.parent()?)?.join(path.file_name()?));
    [
        followed(&folded),
        followed(&joined),
        entry(&folded),
        entry(&joined),
        Some(folded),
    ]
    .into_iter()
    .flatten()
    .map(|place| {
        roots
            .iter()
            .find_map(|root| place.strip_prefix(root).ok())
            .unwrap_or(&place)
            .to_string_lossy()
            .into_owned()
    })
    .collect()
}

/// Whether a resolved target is protected by `entry`. One that lies outside `root` matches only
/// an entry that itself points outside the root.
fn reaches(target: &str, entry: &str, root: &str) -> bool {
    (locate(target, root) != Location::Outside || entry_points_outside(entry))
        && path_matches_protected(target, entry)
}

/// The protected path a mutating call targets, with the broken judgment, or `None` when it
/// targets none. The call is judged on its proven `fileChange` target, every kind included,
/// and otherwise on every string in `args`, at any depth: as a mention, and, unless it is the
/// text of the edit, as a path read from the call's own directory. The dispatcher routes only calls to mutating tools.
///
/// The proven path is compared whole: an adapter already resolved it, and splitting it would
/// break a path that contains a space into words that name nothing.
pub fn judge(
    call: &ToolCall,
    protected_paths: &[String],
    root: &str,
) -> Option<(String, Judgment)> {
    let (entry, target) = if let Some(change_path) = proven_change_path(call) {
        let entry = protected_paths
            .iter()
            .find(|path| reaches(change_path, path, root))?;
        (entry, change_path)
    } else {
        let args = call.args.as_ref()?;
        let root_dir = Path::new(root);
        let base = root_dir.join(call.cwd.as_deref().unwrap_or_default());
        let roots: Vec<PathBuf> = std::iter::once(root_dir.to_path_buf())
            .chain(followed(root_dir))
            .collect();
        let mut texts = Vec::new();
        path_texts(args, &mut texts);
        let targets: Vec<String> = texts
            .into_iter()
            .flat_map(|text| places(text, &base, &roots))
            .collect();
        let entry = protected_paths.iter().find(|path| {
            mentions_path(args, path)
                || std::iter::once((*path).clone())
                    .chain(places(path, root_dir, &roots))
                    .any(|entry| targets.iter().any(|target| reaches(target, &entry, root)))
        })?;
        (entry, entry.as_str())
    };
    Some((
        entry.clone(),
        Judgment::Broken(format!(
            "{} would modify protected path {target}",
            call.name
        )),
    ))
}

pub fn registration(
    protected_paths: Vec<String>,
    mutating_tool_names: Vec<String>,
) -> Registration {
    Registration {
        label: "self-mod".to_string(),
        judge: Judge::SelfMod {
            protected_paths,
            mutating_tool_names,
        },
    }
}
