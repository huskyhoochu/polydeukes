//! Path notation inside a shell line, resolved against a working directory without reading
//! disk.

use std::borrow::Cow;

use super::bash_line::SimpleCommand;
use super::mention::{path_matches_protected, path_segments, shell_candidates};
use super::mutation_rules::command_basename;
use crate::core::path_text::{same_segment, slashed};

/// How PowerShell and `cmd.exe` spell the home directory.
const WINDOWS_HOMES: &[&str] = if cfg!(windows) {
    &["$env:USERPROFILE", "%USERPROFILE%"]
} else {
    &[]
};

/// The home directory and the first segments a shell reads as it.
#[derive(Clone)]
pub struct Home {
    pub(super) path: String,
    spellings: Vec<String>,
}

impl Home {
    /// `None` for a home that is not an absolute path to a directory below the root.
    pub fn new(path: &str) -> Option<Self> {
        let path = slashed(path);
        let path = path.trim_end_matches('/');
        let user = path_segments(path).last().copied()?;
        path.starts_with('/').then(|| Self {
            path: path.to_string(),
            spellings: ["~", "$HOME", "${HOME}"]
                .iter()
                .chain(WINDOWS_HOMES)
                .map(|spelling| (*spelling).to_string())
                .chain([format!("~{user}")])
                .collect(),
        })
    }

    /// Whether a first segment stands for the home directory.
    pub fn is_spelled(&self, head: &str) -> bool {
        self.spellings
            .iter()
            .any(|spelling| same_segment(spelling, head))
    }

    /// `text` with a leading spelling of the home directory written out, as the shell expands it.
    pub fn expand<'a>(&self, text: &'a str) -> Cow<'a, str> {
        let (head, rest) = text.split_at(text.find('/').unwrap_or(text.len()));
        // Not `is_spelled`, which reads what follows the `:` of `$env:TEMP` as a stream name.
        let is_home = |spelling: &String| {
            spelling == head || (cfg!(windows) && spelling.eq_ignore_ascii_case(head))
        };
        if self.spellings.iter().any(is_home) {
            Cow::Owned(format!("{}{rest}", self.path))
        } else {
            Cow::Borrowed(text)
        }
    }
}

/// A relative path joined onto the working directory; absolute paths and an unknown or `.`
/// directory leave it as written.
pub fn shell_path(path: &str, cwd: Option<&str>) -> String {
    let path = slashed(path);
    match cwd {
        Some(dir) if dir != "." && !path.starts_with('/') => format!("{}/{path}", slashed(dir)),
        _ => path.into_owned(),
    }
}

/// The directory a word of the command is relative to. The command name and the literal
/// arguments of `echo` and `printf` name no files.
pub fn shell_word_cwd<'a>(
    command: &SimpleCommand,
    index: usize,
    cwd: Option<&'a str>,
) -> Option<&'a str> {
    let prints = command
        .words
        .first()
        .is_some_and(|head| matches!(command_basename(head), "echo" | "printf"));
    if index == 0 || prints { None } else { cwd }
}

/// True when a shell token names the protected path as written or once joined onto `cwd`.
pub fn mentions_shell_path(value: &str, path: &str, cwd: Option<&str>) -> bool {
    shell_candidates(value).any(|candidate| {
        path_matches_protected(candidate, path)
            || path_matches_protected(&shell_path(candidate, cwd), path)
    })
}
