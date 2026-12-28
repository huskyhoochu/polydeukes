//! The self-mod meta-covenant: a mutating tool call that targets a protected path breaks.
//!
//! Only the call's own axis is judged: a non-mutating call that merely mentions a protected
//! path is upheld, because run-all co-existence with the other meta-covenants depends on it.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::dispatch::{Judge, Registration};
use super::mention::{
    Candidate, Location, entry_points_outside, locate, mentions_path, path_segments,
    proven_change_path, starts_with_segments,
};
use super::run_covenant::Judgment;
use crate::core::path_text::{Base, expands_to, on_disk, places, roots, slashed};
use crate::core::protocol::ToolCall;

/// Arguments that hold what an edit reads or writes, never where. A name missing here is read as a
/// path, so an unknown tool stays compared.
const TEXT_ARGS: [&str; 10] = [
    "old_string",
    "new_string",
    "content",
    "new_source",
    "cell_id",
    "cell_type",
    "edit_mode",
    "Content",
    "Target",
    "Replacement",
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

/// A resolved target as the protected entries are compared with it.
struct Reached<'a> {
    is_absolute: bool,
    is_outside: bool,
    path: Candidate<'a>,
}

impl<'a> Reached<'a> {
    /// `target` is `slashed`.
    fn new(target: &'a str, root: &str) -> Self {
        Self {
            is_absolute: target.starts_with('/'),
            is_outside: locate(target, root) == Location::Outside,
            path: Candidate::new(target),
        }
    }

    /// Whether the target is protected by `entry`. One that lies outside the root matches only
    /// an entry that itself points outside the root.
    fn is_protected_by(&self, entry: &str) -> bool {
        (!self.is_outside || entry_points_outside(entry)) && self.path.matches(entry)
    }

    /// Whether the target lies at, below or above a place an entry leads to. A place outside the
    /// root is one file or directory, not a name, so it is compared from its beginning.
    fn lies_on(&self, place: &str) -> bool {
        let text = slashed(place);
        if !text.starts_with('/') {
            return self.is_protected_by(place);
        }
        let (target, place) = (&self.path.segments, path_segments(&text));
        self.is_absolute
            && (starts_with_segments(target, &place) || starts_with_segments(&place, target))
    }
}

/// The strings that may name what a mutating call changes, and the directory they are read from:
/// the proven path from the root, else every argument that is not the text of the edit from the
/// call's own directory.
pub(super) fn targets<'a>(call: &'a ToolCall, root: &Path) -> (Vec<&'a str>, Base) {
    if let Some(path) = proven_change_path(call) {
        return (vec![path], Base::new(root));
    }
    let mut texts = Vec::new();
    if let Some(args) = &call.args {
        path_texts(args, &mut texts);
    }
    (texts, Base::new(&directory(call.cwd.as_deref(), root)))
}

/// The directory a call was made from.
pub(super) fn directory(cwd: Option<&str>, root: &Path) -> PathBuf {
    root.join(cwd.unwrap_or_default())
}

fn slashed_all(paths: Vec<String>) -> Vec<String> {
    paths
        .into_iter()
        .map(|path| slashed(&path).into_owned())
        .collect()
}

/// Whether a target is protected by an entry as written or by a place it leads to.
fn is_reached(target: &Reached, entry: &str, led_to: &[String]) -> bool {
    // `/`, which on Windows has a drive, is what a word such as `src/` ends with.
    let is_root = target.is_absolute && target.path.segments.len() <= usize::from(cfg!(windows));
    !is_root && (target.is_protected_by(entry) || led_to.iter().any(|place| target.lies_on(place)))
}

/// The protected entries with the places each leads to, followed once for every call of a run.
pub struct Protected {
    root: String,
    roots: Vec<PathBuf>,
    entries: Vec<(String, Vec<String>)>,
}

impl Protected {
    pub fn new(paths: &[String], root: &Path) -> Self {
        let roots = roots(root);
        let base = Base::new(root);
        let entries = paths
            .iter()
            .map(|path| {
                let mut led_to = places(path, &base, &roots);
                led_to.dedup();
                (path.clone(), led_to)
            })
            .collect();
        Self {
            root: root.to_string_lossy().into_owned(),
            roots,
            entries,
        }
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    pub fn root(&self) -> &Path {
        Path::new(&self.root)
    }

    /// The entries as written, in configuration order.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(path, _)| path.as_str())
    }

    /// The first entry `text`, read from `base`, leads to. A place outside the project, such as
    /// `..`, is above or on only an entry that leads outside as well.
    pub fn reached_by(&self, text: &str, base: &Base) -> Option<&str> {
        let targets = slashed_all(places(text, base, &self.roots));
        let targets: Vec<Reached> = targets
            .iter()
            .map(|target| Reached::new(target, &self.root))
            .collect();
        self.entries
            .iter()
            .find(|(path, led_to)| {
                let leads_outside = led_to.iter().any(|place| slashed(place).starts_with('/'));
                targets
                    .iter()
                    .filter(|target| leads_outside || !target.is_absolute)
                    .any(|target| is_reached(target, path, led_to))
            })
            .map(|(path, _)| path.as_str())
    }

    /// The first entry the glob `pattern`, read from `base`, can expand to a path at, below or
    /// above. No directory is listed: the entries are the only names that matter. A directory that
    /// holds the project is above none of them, and nothing is below a file.
    pub fn globbed_by(&self, pattern: &str, base: &Base) -> Option<&str> {
        let globs = slashed_all(places(pattern, base, &self.roots));
        let is_globbed = |place: &str| {
            let place = slashed(place);
            let is_file = || self.root().join(on_disk(&place)).is_file();
            let expands_below = |root: &str, glob: &str| {
                let glob = path_segments(glob);
                let root = path_segments(root);
                let names = [&root[..], &path_segments(&place)[..]].concat();
                let wants_directory = pattern.ends_with('/') || glob.len() > names.len();
                glob.len() > root.len()
                    && glob
                        .iter()
                        .zip(&names)
                        .all(|(glob, name)| expands_to(glob, name))
                    && !(wants_directory && is_file())
            };
            globs.iter().any(
                |glob| match (glob.starts_with('/'), place.starts_with('/')) {
                    (false, true) => false,
                    (true, false) => self
                        .roots
                        .iter()
                        .any(|root| expands_below(&slashed(&root.to_string_lossy()), glob)),
                    _ => expands_below("", glob),
                },
            )
        };
        self.entries
            .iter()
            .find(|(_, led_to)| led_to.iter().any(|place| is_globbed(place)))
            .map(|(path, _)| path.as_str())
    }

    /// The protected path a mutating call targets, with the broken judgment, or `None` when it
    /// targets none. The targets and the protected entries are compared as the places they lead
    /// to; an entry and a proven path are also compared as written, and the arguments of an
    /// unproven call as mentions. The dispatcher routes only calls to mutating tools.
    ///
    /// A proven path is never split into candidates: that would break one that contains a space
    /// into words that name nothing.
    pub fn judge(&self, call: &ToolCall) -> Option<(String, Judgment)> {
        let proven = proven_change_path(call);
        let (texts, base) = targets(call, Path::new(&self.root));
        let mut targets: Vec<String> = texts
            .into_iter()
            .flat_map(|text| places(text, &base, &self.roots))
            .chain(proven.map(str::to_string))
            .collect();
        targets.dedup();
        let targets = slashed_all(targets);
        let targets: Vec<Reached> = targets
            .iter()
            .map(|target| Reached::new(target, &self.root))
            .collect();
        let mentions = call.args.as_ref().filter(|_| proven.is_none());
        let (entry, _) = self.entries.iter().find(|(path, led_to)| {
            mentions.is_some_and(|args| mentions_path(args, path))
                || targets
                    .iter()
                    .any(|target| is_reached(target, path, led_to))
        })?;
        let target = proven.unwrap_or(entry);
        Some((
            entry.clone(),
            Judgment::Broken(format!(
                "{} would modify protected path {target}",
                call.name
            )),
        ))
    }
}

pub fn registration(protected: Protected, mutating_tool_names: Vec<String>) -> Registration {
    Registration {
        label: "self-mod".to_string(),
        judge: Judge::SelfMod {
            protected,
            mutating_tool_names,
        },
    }
}
