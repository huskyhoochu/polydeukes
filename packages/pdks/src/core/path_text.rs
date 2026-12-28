//! The one text form paths are compared in: `/` separators and a leading `/` when absolute.
//!
//! Windows spells one file many ways (`C:\a`, `c:/a`, `\a`, `\\?\C:\a`, Git Bash's `/c/a`), and
//! all of them become `/c/a`. A short name (`PROGRA~1`) becomes the name it stands for, which only
//! the disk knows. Elsewhere a path already is its own form.

use std::borrow::Cow;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

pub fn slashed(path: &str) -> Cow<'_, str> {
    if !cfg!(windows) {
        return Cow::Borrowed(path);
    }
    let text = windows_slashed(path);
    if !has_short_name(&text) {
        return Cow::Owned(text);
    }
    // A relative path may start in a directory only the caller knows, so it is looked up below the
    // project root and stays as written when the short name is not there.
    let mut below = text.as_str();
    while let Some(rest) = below
        .strip_prefix("../")
        .or_else(|| below.strip_prefix("./"))
    {
        below = rest;
    }
    let long = canonicalize_existing(&on_disk(below))
        .map(|real| windows_slashed(&real.to_string_lossy()))
        .filter(|real| !has_short_name(real));
    Cow::Owned(long.unwrap_or(text))
}

fn has_short_name(text: &str) -> bool {
    text.split('/').any(|segment| {
        segment
            .split_once('~')
            .is_some_and(|(_, number)| number.starts_with(|c: char| c.is_ascii_digit()))
    })
}

/// The path with its longest existing prefix canonicalized and the rest appended under the names a
/// write would create.
pub fn canonicalize_existing(path: &Path) -> Option<PathBuf> {
    let mut tail: Vec<&OsStr> = Vec::new();
    let mut current = path;
    loop {
        if let Ok(mut resolved) = std::fs::canonicalize(current) {
            for name in tail.into_iter().rev() {
                match name.to_str() {
                    Some(name) if cfg!(windows) => resolved.push(entry_name(name)),
                    _ => resolved.push(name),
                }
            }
            return Some(resolved);
        }
        tail.push(current.file_name()?);
        current = current.parent()?;
    }
}

/// `path.resolve` against the root: an absolute argument replaces the root, then `.`, `..` and
/// repeated separators are folded lexically, without touching the filesystem.
pub fn resolve_from(root: &Path, argument: &str) -> PathBuf {
    fold(PathBuf::new(), &root.join(argument))
}

/// `path` read from `folded`, a directory without `.` and `..`, on the text alone.
fn fold(mut folded: PathBuf, path: &Path) -> PathBuf {
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                folded.pop();
            }
            other => folded.push(other),
        }
    }
    folded
}

/// Resolve links before subsequent `..` components, including links to a file that a write would
/// create. `canonicalize` alone requires the final file to exist.
pub fn destination(path: &Path, links: &mut usize, parents: &mut Vec<PathBuf>) -> Option<PathBuf> {
    descend(PathBuf::new(), path, links, Some(parents))
}

/// `destination` of `path` read from `resolved`, a directory without links.
fn descend(
    mut resolved: PathBuf,
    path: &Path,
    links: &mut usize,
    mut parents: Option<&mut Vec<PathBuf>>,
) -> Option<PathBuf> {
    // Nothing lies below a missing directory, so the disk is not asked again until `..` leaves it.
    let mut missing = false;
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                // create_dir_all can create this directory even though ".." leaves it.
                if let Some(parents) = parents.as_deref_mut() {
                    parents.push(resolved.clone());
                }
                resolved.pop();
                missing = false;
            }
            Component::Normal(name) => {
                resolved.push(name);
                if missing {
                    continue;
                }
                match fs::symlink_metadata(&resolved) {
                    Ok(meta) if meta.is_symlink() => {
                        *links = links.checked_sub(1)?;
                        let target = fs::read_link(&resolved).ok()?;
                        resolved.pop();
                        resolved = descend(resolved, &target, links, parents.as_deref_mut())?;
                    }
                    Ok(_) => {}
                    Err(error) if error.kind() == ErrorKind::NotFound => missing = true,
                    Err(_) => return None,
                }
            }
            other => resolved.push(other),
        }
    }
    Some(resolved)
}

/// The spellings of `root` that [`places`] makes a path relative to: as written and as followed.
pub fn roots(root: &Path) -> Vec<PathBuf> {
    std::iter::once(root.to_path_buf())
        .chain(followed(root))
        .collect()
}

fn followed(path: &Path) -> Option<PathBuf> {
    follow(PathBuf::new(), path)
}

/// `path` followed from `place`, a directory without links.
fn follow(place: PathBuf, path: &Path) -> Option<PathBuf> {
    descend(place, path, &mut 40, None)
}

/// The longest path Linux opens. A longer one names nothing there, and every comparison costs its
/// length.
pub const PATH_LIMIT: usize = 4096;

/// A directory that paths are read from, followed through links once for all of them.
#[derive(Clone, PartialEq)]
pub struct Base {
    folded: PathBuf,
    /// Where the directory leads to with `..` folded first, and as the system follows it.
    leads: [Option<PathBuf>; 2],
}

impl Base {
    pub fn new(path: &Path) -> Self {
        let folded = resolve_from(path, "");
        let leads = [followed(&folded), followed(path)];
        Self { folded, leads }
    }

    /// The directory `to` names when it is read from this one, or `None` when none of its
    /// spellings can be opened.
    pub fn join(&self, to: &Path) -> Option<Self> {
        let opens = |path: &PathBuf| path.as_os_str().len() <= PATH_LIMIT;
        let [_, dir] = &self.leads;
        let system = dir.clone().and_then(|dir| follow(dir, to)).filter(opens);
        let folded = Some(fold(self.folded.clone(), to)).filter(opens);
        let folded = folded.or_else(|| system.clone())?;
        let leads = [followed(&folded), system];
        Some(Self { folded, leads })
    }
}

/// The places `text` can lead to when it is read from `base`, relative to a root when below it:
/// `..` folded before links are followed, as an adapter folds it, and after, as the system does.
/// Each is taken with its last name followed, which a write changes, and with that name kept,
/// which a removal or a replacement changes. A place that cannot be followed is left out, because
/// no write reaches it either.
pub fn places(text: &str, base: &Base, roots: &[PathBuf]) -> Vec<String> {
    let path = on_disk(&slashed(text));
    let folded = fold(base.folded.clone(), &path);
    let climbs = path.components().any(|part| part == Component::ParentDir);
    // An absolute path does not depend on the directory, which may lead nowhere.
    let from = |lead: &Option<PathBuf>| {
        if path.has_root() {
            Some(PathBuf::new())
        } else {
            lead.clone()
        }
    };
    let [as_folded, as_system] = &base.leads;
    let readings = [
        if climbs {
            (Some(PathBuf::new()), &folded)
        } else {
            (from(as_folded), &path)
        },
        (from(as_system), &path),
    ];
    let mut found = Vec::new();
    for (lead, rest) in readings {
        let Some(lead) = lead else { continue };
        match (rest.parent(), rest.file_name()) {
            (Some(parent), Some(name)) => {
                if let Some(parent) = follow(lead, parent) {
                    found.push(parent.join(name));
                    found.extend(follow(parent, Path::new(name)));
                }
            }
            _ => found.extend(follow(lead, rest)),
        }
    }
    found.push(folded);
    found.sort_unstable();
    found.dedup();
    found
        .into_iter()
        .map(|place| {
            let place = place.to_string_lossy();
            roots
                .iter()
                .find_map(|root| below(&place, &root.to_string_lossy()))
                .unwrap_or_else(|| place.into_owned())
        })
        .collect()
}

/// `path` relative to `root`, or `None` when it lies elsewhere. `Path::strip_prefix` reads `C:\Repo`
/// and `c:\repo` as two directories.
fn below(path: &str, root: &str) -> Option<String> {
    let (path, root) = (slashed(path), slashed(root));
    let mut rest = Some(&*path);
    for name in root.trim_end_matches('/').split('/') {
        let (part, below) = rest?
            .split_once('/')
            .map_or((rest?, None), |(part, below)| (part, Some(below)));
        if !same_segment(part, name) {
            return None;
        }
        rest = below;
    }
    Some(rest.unwrap_or_default().to_string())
}

/// The filesystem path a `slashed` text names.
pub fn on_disk(slashed: &str) -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(windows_on_disk(slashed))
    } else {
        PathBuf::from(slashed)
    }
}

/// Whether two path segments name one directory entry.
pub fn same_segment(left: &str, right: &str) -> bool {
    left == right
        || (cfg!(windows) && entry_name(left).to_lowercase() == entry_name(right).to_lowercase())
}

/// Whether a shell can expand the path segment `pattern` to `name`. `*` stands for any text and `?`
/// for one character, and a name that starts with `.` is matched only by a pattern that does.
pub fn expands_to(pattern: &str, name: &str) -> bool {
    if same_segment(pattern, name) {
        return true;
    }
    let is_hidden = name.starts_with('.') && !pattern.starts_with('.');
    if is_hidden || !pattern.contains(['*', '?']) {
        return false;
    }
    let (pattern, name) = if cfg!(windows) {
        (pattern.to_lowercase(), entry_name(name).to_lowercase())
    } else {
        (pattern.to_string(), name.to_string())
    };
    // Whether the pattern read so far matches the first 0, 1, 2, ... characters of the name.
    let mut matched = vec![true];
    matched.resize(name.chars().count() + 1, false);
    for wanted in pattern.chars() {
        if wanted == '*' {
            let mut any = false;
            for is_matched in &mut matched {
                any |= *is_matched;
                *is_matched = any;
            }
        } else {
            let next = matched
                .iter()
                .zip(name.chars())
                .map(|(is_matched, found)| *is_matched && (wanted == '?' || wanted == found));
            matched = std::iter::once(false).chain(next).collect();
        }
    }
    matched.last() == Some(&true)
}

/// A command line as a shell with `\` path separators reads it, `None` where `\` is no separator
/// or the line has none. A `\` before a quote, a space or an operator stays an escape, as does one
/// that starts a word unless a name follows it.
pub fn separator_reading(line: &str) -> Option<String> {
    cfg!(windows).then(|| windows_reading(line)).flatten()
}

fn windows_slashed(path: &str) -> String {
    if path.starts_with('\\') && !(path.starts_with(r"\\") || path.starts_with(r"\/")) {
        // Never Git Bash's `/c/a`, even when the first directory has a one-letter name.
        return format!("{}{}", current_drive(), path.replace('\\', "/"));
    }
    let path = path.replace('\\', "/");
    let device = path
        .strip_prefix("//?/")
        .or_else(|| path.strip_prefix("//./"));
    let path = match device {
        Some(rest) => rest
            .strip_prefix("UNC/")
            .map_or_else(|| rest.to_owned(), |share| format!("//{share}")),
        None => path,
    };
    match path.split_once(':') {
        Some((drive, rest))
            if !rest.is_empty()
                && drive.len() == 1
                && drive.starts_with(|c: char| c.is_ascii_alphabetic()) =>
        {
            if rest.starts_with('/') {
                format!("/{}{rest}", drive.to_ascii_lowercase())
            } else {
                // `C:a` is relative to the working directory on that drive.
                rest.to_owned()
            }
        }
        _ => match administrative_share(&path) {
            Some(local) => local,
            None => on_current_drive(path),
        },
    }
}

/// `//localhost/C$/a` is this machine's own `C:/a`. Any host is read that way, because the names of
/// this machine are not known here.
fn administrative_share(path: &str) -> Option<String> {
    let (_, share) = path.strip_prefix("//")?.split_once('/')?;
    let (drive, rest) = share.split_once('$')?;
    (drive.len() == 1
        && drive.starts_with(|c: char| c.is_ascii_alphabetic())
        && (rest.is_empty() || rest.starts_with('/')))
    .then(|| format!("/{}{rest}", drive.to_ascii_lowercase()))
}

/// `/a` with no drive names a path on the working directory's drive; `/c/a` already has one.
fn on_current_drive(path: String) -> String {
    let first = path
        .strip_prefix('/')
        .and_then(|rest| rest.split('/').next());
    if first.is_none_or(|name| name.len() < 2) {
        return path;
    }
    format!("{}{path}", current_drive())
}

/// The working directory's drive as `/c`, empty when it has none.
fn current_drive() -> String {
    let cwd = std::env::current_dir().unwrap_or_default();
    match cwd
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .split_once(':')
    {
        Some((drive, _)) if drive.len() == 1 => format!("/{}", drive.to_ascii_lowercase()),
        _ => String::new(),
    }
}

fn windows_on_disk(slashed: &str) -> String {
    let mut parts = slashed.splitn(3, '/');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(""), Some(drive), rest)
            if drive.len() == 1 && drive.starts_with(|c: char| c.is_ascii_alphabetic()) =>
        {
            format!("{drive}:/{}", rest.unwrap_or_default())
        }
        _ => slashed.to_owned(),
    }
}

/// Windows ignores trailing dots and spaces, and `name::$DATA` is `name`'s own content.
fn entry_name(segment: &str) -> &str {
    let name = segment.split(':').next().unwrap_or_default();
    let name = name.trim_end_matches(['.', ' ']);
    if name.is_empty() { segment } else { name }
}

fn windows_reading(line: &str) -> Option<String> {
    let mut reading = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    let mut glued_to = ' ';
    let mut word_starts = true;
    while let Some(character) = chars.next() {
        let glued = !glued_to.is_whitespace();
        let starts = word_starts;
        glued_to = character;
        word_starts = match character {
            // An opening quote starts the word it quotes; a closing one ends no word.
            '"' | '\'' => starts,
            _ => character.is_whitespace() || "`=,;&|<>(".contains(character),
        };
        if character != '\\' {
            reading.push(character);
            continue;
        }
        let mut ahead = chars.clone();
        let (next, after) = (ahead.next(), ahead.next());
        if starts && matches!(next, Some('\\' | '/')) && after.is_some_and(|c| !c.is_whitespace()) {
            // `\\server`, `\\?\` and `\\.\` keep both separators.
            chars.next();
            reading.push_str("//");
            continue;
        }
        if starts
            && next.is_some_and(|c| c.is_ascii_alphabetic())
            && matches!(after, Some('\\' | '/'))
        {
            // Once `\a\b` is written `/a/b`, `a` reads as a drive.
            reading.push_str(&current_drive());
        }
        let separates = next.is_some_and(|next| {
            next.is_alphanumeric()
                || matches!(next, '.' | '_' | '-')
                || glued && !next.is_whitespace() && !"\"'`;&|<>\\".contains(next)
        });
        reading.push(if separates { '/' } else { character });
    }
    (reading != line).then_some(reading)
}
