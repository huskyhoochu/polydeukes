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
    join_under, path_segments, proven_change_path, resolve_dot_segments, rooted_segments,
    shell_candidates, starts_with_segments, string_values,
};
use super::run_covenant::Judgment;
use super::self_mod::{directory, targets};
use super::shell_mod::{Target, follow_shell, judge_shell};
use super::shell_path::{Home, shell_path};
use crate::core::path_text::{Base, expands_to, places, same_segment, slashed};
use crate::core::protocol::ToolCall;

pub struct Transcript {
    /// The evidence path as configured: the row subject and the path every reason names.
    pub path: String,
    target: Vec<String>,
    /// The home directory when the path lies below it.
    home: Option<Home>,
    /// The absolute places the path leads to through links.
    led_to: Vec<String>,
}

pub struct TranscriptMod {
    transcript: Transcript,
    root: String,
    home: Option<Home>,
    mutating_tool_names: Vec<String>,
}

/// A candidate plus the rooted suffix behind a glued prefix (`curl -o/abs`, `host:/abs`,
/// `>>/abs`), which whole-path equality would otherwise miss.
pub fn path_forms(candidate: &str) -> impl Iterator<Item = &str> {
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
    fn new(path: &str, root: &Path, home: Option<&Home>) -> Option<Self> {
        let compared = slashed(path);
        let segments = path_segments(&compared);
        if segments.iter().all(|segment| *segment == ".") {
            return None;
        }
        let home = home.filter(|home| {
            compared.starts_with('/') && starts_with_segments(&segments, &path_segments(&home.path))
        });
        Some(Self {
            path: path.to_string(),
            target: resolve_dot_segments(&segments)
                .into_iter()
                .map(str::to_string)
                .collect(),
            home: home.cloned(),
            // No root is taken off, so both sides stay absolute however the root is spelled.
            led_to: places(path, &Base::new(root), &[]),
        })
    }

    /// True when the candidate names the transcript by whole-path equality. A home prefix is
    /// substituted before dots are resolved, as the shell expands it.
    fn names(&self, candidate: &str, cwd: Option<&str>) -> bool {
        let candidate = &*slashed(candidate);
        let segments = path_segments(candidate);
        let below_home = segments.split_first().and_then(|(head, rest)| {
            let home = self.home.as_ref().filter(|home| home.is_spelled(head))?;
            Some(format!("{}/{}", home.path, rest.join("/")))
        });
        let joined = below_home.unwrap_or_else(|| shell_path(candidate, cwd));
        let resolved = if joined.starts_with('/') {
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
        shell_candidates(token)
            .chain(std::iter::once(token))
            .flat_map(path_forms)
            .any(|candidate| self.names(candidate, cwd))
    }

    /// True when `text`, read from `base`, leads to a place of the transcript.
    pub fn is_reached_by(&self, text: &str, base: &Base) -> bool {
        places(text, base, &[])
            .iter()
            .any(|target| self.is_led_to(target, same_segment))
    }

    /// True when the glob `pattern`, read from `base`, can expand to a place of the transcript. One
    /// that ends with `/` expands only to directories.
    pub fn is_globbed_by(&self, pattern: &str, base: &Base) -> bool {
        !pattern.ends_with('/')
            && places(pattern, base, &[])
                .iter()
                .any(|target| self.is_led_to(target, expands_to))
    }

    /// True when every segment of `target` is that of one place, as `is_same` compares them.
    fn is_led_to(&self, target: &str, is_same: fn(&str, &str) -> bool) -> bool {
        let target = slashed(target);
        self.led_to.iter().any(|place| {
            let place = slashed(place);
            target.split('/').count() == place.split('/').count()
                && target
                    .split('/')
                    .zip(place.split('/'))
                    .all(|(left, right)| is_same(left, right))
        })
    }
}

pub fn registration(
    path: &str,
    root: &str,
    home: Option<Home>,
    mutating_tool_names: &[String],
) -> Option<Registration> {
    let transcript = Transcript::new(path, Path::new(root), home.as_ref())?;
    Some(Registration {
        label: "transcript-mod".to_string(),
        judge: Judge::TranscriptMod(TranscriptMod {
            transcript,
            root: root.to_string(),
            home,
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
        let target = Target::Transcript(transcript);
        let hit = judge_shell(&shell.lines, &target, Some(&cwd)).or_else(|| {
            let start = directory(call.cwd.as_deref(), Path::new(&spec.root));
            follow_shell(&shell.lines, &target, &start, spec.home.as_ref())
        });
        if let Some(hit) = hit {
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
        let (texts, base) = targets(call, Path::new(&self.root));
        texts
            .into_iter()
            .any(|text| self.transcript.is_reached_by(text, &base))
    }

    pub fn subject(&self) -> &str {
        &self.transcript.path
    }
}
