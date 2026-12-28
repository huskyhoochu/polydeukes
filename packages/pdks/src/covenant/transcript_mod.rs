//! The transcript-mod covenant: nothing may write the session's evidence file.
//!
//! The file is compared by whole-path equality, never as an ancestor, so the home-directory
//! spellings (`~`, `$HOME`, `${HOME}`, `~<user>`) are closed with the home value instead of
//! by protecting home itself. A shell call is judged by the shared shell judgment; a call to
//! a mutating tool is judged on its proven change, else on every string in its `args`, and then
//! on the places those paths lead to through links.

use std::path::Path;

use super::dispatch::{Judge, Registration, ShellCall};
use super::mention::{
    join_under, path_candidates, path_segments, proven_change_path, resolve_dot_segments,
    rooted_segments, starts_with_segments, string_values,
};
use super::run_covenant::Judgment;
use super::self_mod::targets;
use super::shell_mod::{Target, judge_shell};
use super::shell_path::shell_path;
use crate::core::path_text::{places, same_segment, slashed};
use crate::core::protocol::ToolCall;

/// How PowerShell and `cmd.exe` spell the home directory.
const WINDOWS_HOMES: &[&str] = if cfg!(windows) {
    &["$env:USERPROFILE", "%USERPROFILE%"]
} else {
    &[]
};

pub struct Transcript {
    /// The evidence path as configured: the row subject and the path every reason names.
    pub path: String,
    target: Vec<String>,
    /// Leading segments that stand for the home directory.
    home_prefixes: Vec<String>,
    home_segments: Vec<String>,
}

pub struct TranscriptMod {
    transcript: Transcript,
    root: String,
    mutating_tool_names: Vec<String>,
}

/// A candidate plus the rooted suffix behind a glued prefix (`curl -o/abs`, `host:/abs`,
/// `>>/abs`), which whole-path equality would otherwise miss.
fn path_forms(candidate: &str) -> impl Iterator<Item = &str> {
    let rooted = if candidate.starts_with(['/', '~', '$']) {
        None
    } else {
        candidate
            .find(['/', '~', '$'])
            .map(|at| {
                // A glued Windows path starts at its drive letter.
                let drive = at
                    .checked_sub(2)
                    .filter(|start| cfg!(windows) && candidate.get(start + 1..at) == Some(":"));
                drive.unwrap_or(at)
            })
            .and_then(|at| candidate.get(at..))
    };
    std::iter::once(candidate).chain(rooted)
}

impl Transcript {
    /// `None` for a path with no segment that names a file: the covenant has nothing to compare.
    fn new(path: &str, home: Option<&str>) -> Option<Self> {
        let compared = slashed(path);
        let segments = path_segments(&compared);
        if segments.iter().all(|segment| *segment == ".") {
            return None;
        }
        let home = home.map(slashed);
        let home = home
            .as_deref()
            .filter(|home| home.starts_with('/'))
            .map(|home| home.trim_end_matches('/'))
            .and_then(|home| Some((home, path_segments(home).last().copied()?)));
        let under_home = home.is_some_and(|(home, _)| {
            compared.starts_with('/') && starts_with_segments(&segments, &path_segments(home))
        });
        let home_prefixes = match home {
            Some((_, user)) if under_home => ["~", "$HOME", "${HOME}"]
                .iter()
                .chain(WINDOWS_HOMES)
                .map(|prefix| (*prefix).to_string())
                .chain([format!("~{user}")])
                .collect(),
            _ => Vec::new(),
        };
        Some(Self {
            path: path.to_string(),
            target: resolve_dot_segments(&segments)
                .into_iter()
                .map(str::to_string)
                .collect(),
            home_prefixes,
            home_segments: home
                .map(|(home, _)| path_segments(home))
                .unwrap_or_default()
                .into_iter()
                .map(str::to_string)
                .collect(),
        })
    }

    /// True when the candidate names the transcript by whole-path equality. A home prefix is
    /// substituted before dots are resolved, as the shell expands it.
    fn names(&self, candidate: &str, cwd: Option<&str>) -> bool {
        let candidate = &*slashed(candidate);
        let segments = path_segments(candidate);
        let home_expanded = segments.first().is_some_and(|head| {
            self.home_prefixes
                .iter()
                .any(|prefix| same_segment(prefix, head))
        });
        let joined = shell_path(candidate, cwd);
        let resolved = if home_expanded {
            let home = self.home_segments.iter().map(String::as_str);
            let expanded: Vec<&str> = home.chain(segments.iter().skip(1).copied()).collect();
            rooted_segments(expanded)
        } else if joined.starts_with('/') {
            rooted_segments(path_segments(&joined))
        } else {
            resolve_dot_segments(&path_segments(&joined))
        };
        resolved.len() == self.target.len()
            && resolved
                .iter()
                .zip(&self.target)
                .all(|(left, right)| same_segment(left, right))
    }

    /// True when the token, any path candidate inside it, or the token as a whole names the
    /// transcript. A quoted word is one word to the shell, so it can hold a space.
    pub fn names_token(&self, token: &str, cwd: Option<&str>) -> bool {
        let token = &*slashed(token);
        path_candidates(token)
            .chain(std::iter::once(token))
            .flat_map(path_forms)
            .any(|candidate| self.names(candidate, cwd))
    }
}

pub fn registration(
    path: &str,
    root: &str,
    home: Option<&str>,
    mutating_tool_names: &[String],
) -> Option<Registration> {
    let transcript = Transcript::new(path, home)?;
    Some(Registration {
        label: "transcript-mod".to_string(),
        judge: Judge::TranscriptMod(TranscriptMod {
            transcript,
            root: root.to_string(),
            mutating_tool_names: mutating_tool_names.to_vec(),
        }),
    })
}

fn judge_mutating(call: &ToolCall, spec: &TranscriptMod) -> Option<String> {
    let transcript = &spec.transcript;
    let proven = proven_change_path(call);
    let mut strings: Vec<&str> = Vec::new();
    if let Some(args) = call.args.as_ref().filter(|_| proven.is_none()) {
        string_values(args, &mut strings);
    }
    let named = proven.is_some_and(|path| transcript.names(path, None))
        || strings
            .into_iter()
            .any(|text| transcript.names_token(text, None));
    (named || spec.is_reached_by(call)).then(|| match proven {
        Some(path) => format!("{} would modify the session transcript {path}", call.name),
        // No target is proven here, so the reason reports the observation, not a write.
        None => format!(
            "{} names the session transcript {} with no proven target",
            call.name, transcript.path
        ),
    })
}

/// The judgment of one call, or `None` when it is upheld and so not routed here. A call whose
/// name is on both the shell and the mutating list is judged on both axes.
pub fn judge(spec: &TranscriptMod, call: &ToolCall, shell: &ShellCall) -> Option<Judgment> {
    let transcript = &spec.transcript;
    if shell.is_shell {
        let cwd = join_under(
            &slashed(&spec.root),
            &slashed(call.cwd.as_deref().unwrap_or(".")),
        );
        if let Some(hit) = judge_shell(&shell.lines, &Target::Transcript(transcript), Some(&cwd)) {
            return Some(Judgment::Broken(hit.reason));
        }
    }
    if spec
        .mutating_tool_names
        .iter()
        .any(|name| !name.is_empty() && *name == call.name)
    {
        return judge_mutating(call, spec).map(Judgment::Broken);
    }
    None
}

impl TranscriptMod {
    /// True when a place the call's targets lead to is a place of the evidence file.
    fn is_reached_by(&self, call: &ToolCall) -> bool {
        let root = Path::new(&self.root);
        // No root is taken off, so both sides stay absolute however the root is spelled.
        let evidence = places(&self.transcript.path, root, &[]);
        let same = |left: &str, right: &str| {
            let (left, right) = (slashed(left), slashed(right));
            left.split('/').count() == right.split('/').count()
                && left
                    .split('/')
                    .zip(right.split('/'))
                    .all(|(left, right)| same_segment(left, right))
        };
        let (texts, base) = targets(call, root);
        texts
            .into_iter()
            .flat_map(|text| places(text, &base, &[]))
            .any(|target| evidence.iter().any(|place| same(&target, place)))
    }

    pub fn subject(&self) -> &str {
        &self.transcript.path
    }
}
