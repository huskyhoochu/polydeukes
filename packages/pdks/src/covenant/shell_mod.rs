//! The shell judgment shared by the shell-mod and transcript-mod covenants: a shell command
//! that mentions the compared target breaks, and so does one whose words lead to it through
//! links or whose globs can expand to it. The ladder below only picks which sentence explains a
//! mention.

use std::path::{Path, PathBuf};

use super::bash_line::{SimpleCommand, Tokenized, Word};
use super::dispatch::{Judge, Registration, ShellCall};
use super::mention::{
    Location, locate, option_values, path_candidates, shell_candidates,
    untokenizable_line_candidates,
};
use super::mutation_rules::detect;
use super::run_covenant::Judgment;
use super::self_mod::{Protected, directory};
use super::shell_path::{Home, mentions_shell_path, shell_path, shell_word_cwd};
use super::transcript_mod::{Transcript, path_forms};
use crate::core::path_text::{Base, PATH_LIMIT, on_disk, slashed};

/// What a shell line is compared with.
pub enum Target<'a> {
    /// The protected paths: ancestor, descendant or equal, as written and joined onto `cwd`.
    Protected(&'a Protected),
    /// The session transcript: whole-path equality in every spelling of its location.
    Transcript(&'a Transcript),
}

enum Clause<'a> {
    Unread,
    Detected(&'a str),
    OpaqueRedirect,
    Backstop(&'a str),
}

impl Target<'_> {
    /// The target a text mentions: the first protected path in configuration order that any
    /// of the texts mentions, or the transcript's path.
    fn mention(&self, texts: &[&str], cwd: Option<&str>) -> Option<&str> {
        match self {
            Target::Protected(protected) => protected.paths().find(|path| {
                texts
                    .iter()
                    .any(|text| mentions_shell_path(text, path, cwd))
            }),
            Target::Transcript(transcript) => texts
                .iter()
                .any(|text| transcript.names_token(text, cwd))
                .then_some(transcript.path.as_str()),
        }
    }

    /// The target `text`, read from `base`, leads to through links.
    fn reached_by(&self, text: &str, base: &Base) -> Option<&str> {
        match self {
            Target::Protected(protected) => protected.reached_by(text, base),
            Target::Transcript(transcript) => transcript
                .is_reached_by(text, base)
                .then_some(transcript.path.as_str()),
        }
    }

    /// The target the glob `pattern`, read from `base`, can expand to.
    fn globbed_by(&self, pattern: &str, base: &Base) -> Option<&str> {
        match self {
            Target::Protected(protected) => protected.globbed_by(pattern, base),
            Target::Transcript(transcript) => transcript
                .is_globbed_by(pattern, base)
                .then_some(transcript.path.as_str()),
        }
    }

    fn word_cwd<'c>(
        &self,
        command: &SimpleCommand,
        index: usize,
        cwd: Option<&'c str>,
    ) -> Option<&'c str> {
        match self {
            Target::Protected(_) => shell_word_cwd(command, index, cwd),
            Target::Transcript(_) => cwd,
        }
    }

    fn noun(&self, hit: &str) -> String {
        match self {
            Target::Protected(_) => format!("protected path {hit}"),
            Target::Transcript(_) => format!("the session transcript {hit}"),
        }
    }

    fn reason(&self, clause: &Clause, hit: &str) -> String {
        let noun = self.noun(hit);
        let verb = match self {
            Target::Protected(_) => "mentions",
            Target::Transcript(_) => "names",
        };
        match clause {
            Clause::Unread => format!("untokenizable command line {verb} {noun}"),
            Clause::Detected(rule) => format!("{rule} targets {noun}"),
            Clause::OpaqueRedirect => format!("opaque redirect target alongside {noun}"),
            Clause::Backstop(first) => format!("{first} {verb} {noun} without read-only proof"),
        }
    }
}

/// The protected entry or transcript path a reason names, and the reason.
pub struct Hit<'a> {
    pub entry: &'a str,
    pub reason: String,
}

fn judge_command<'a>(
    command: &SimpleCommand,
    target: &'a Target,
    cwd: Option<&str>,
) -> Option<Hit<'a>> {
    // (a) A detected write whose target is the compared target.
    for found in detect(command) {
        if let Some(hit) = target.mention(&[found.path], cwd) {
            return Some(Hit {
                entry: hit,
                reason: target.reason(&Clause::Detected(found.rule), hit),
            });
        }
    }

    // (b) The first word or redirect target that mentions it; heredoc bodies are data. Every
    // token is read, because an opaque mention anywhere decides clause (c).
    let tokens = command
        .words
        .iter()
        .enumerate()
        .map(|(index, word)| (word, target.word_cwd(command, index, cwd)))
        .chain(
            command
                .redirects
                .iter()
                .map(|redirect| (&redirect.target, cwd)),
        );
    let mut mentioned = None;
    let mut mention_is_opaque = false;
    for (token, token_cwd) in tokens {
        let Some(hit) = target.mention(&[&token.text], token_cwd) else {
            continue;
        };
        mentioned.get_or_insert(hit);
        mention_is_opaque |= token.opaque;
    }
    let mentioned = mentioned?;

    // (c) A protected path inside an opaque token (substitution, expansion, glob) is
    // undecidable. The transcript has no such clause: it falls through to (e).
    if mention_is_opaque && matches!(target, Target::Protected(_)) {
        return Some(Hit {
            entry: mentioned,
            reason: format!("protected path {mentioned} inside an opaque token"),
        });
    }

    // (d) An opaque write target could resolve to the compared target.
    if command
        .redirects
        .iter()
        .any(|redirect| redirect.operator.contains('>') && redirect.target.opaque)
    {
        return Some(Hit {
            entry: mentioned,
            reason: target.reason(&Clause::OpaqueRedirect, mentioned),
        });
    }

    // (e) Backstop: a mention breaks.
    let first = first_word(command);
    Some(Hit {
        entry: mentioned,
        reason: target.reason(&Clause::Backstop(first), mentioned),
    })
}

/// Text the tokenizer did not take apart. The shell would remove quotes and backslashes, so a
/// target split by them (`sr"c"`) would otherwise be missed.
fn unquoted(text: &str) -> String {
    text.replace(['\'', '"', '\\'], "")
}

/// The first hit in the command lines, or `None` when none mentions the target.
/// For each line, an unread span is answered before the commands, so a mention only the span
/// can see is named as one.
pub fn judge_shell<'a>(
    lines: &[Tokenized],
    target: &'a Target,
    cwd: Option<&str>,
) -> Option<Hit<'a>> {
    for line in lines {
        for span in &line.unread {
            let stripped = unquoted(span);
            let candidates = untokenizable_line_candidates(&stripped);
            if let Some(hit) = target.mention(&candidates, cwd) {
                return Some(Hit {
                    entry: hit,
                    reason: target.reason(&Clause::Unread, hit),
                });
            }
        }
        for command in &line.commands {
            if let Some(found) = judge_command(command, target, cwd) {
                return Some(found);
            }
        }
    }
    None
}

/// Words that may stand before the command they run in the same shell.
const LEADING_WORDS: &[&str] = &[
    "{", "!", "if", "then", "elif", "else", "do", "while", "until", "time", "builtin", "command",
];

/// Where a command leaves the shell.
enum Move {
    Stays,
    To(PathBuf),
    /// A directory only the shell knows.
    Unknown,
}

fn changed_directory(command: &SimpleCommand, home: Option<&Home>) -> Move {
    // A subshell is read as part of its first word.
    let bare = |text: &str| text.trim_start_matches(['$', '(', '`']).to_string();
    let mut words = command
        .words
        .iter()
        .skip_while(|word| word.text.contains('=') || LEADING_WORDS.contains(&&*word.text));
    match words.next().map(|word| bare(&word.text)).as_deref() {
        Some("cd" | "pushd") => {}
        Some("popd") => return Move::Unknown,
        _ => return Move::Stays,
    }
    let mut to =
        words.find(|word| !word.text.starts_with('-') || matches!(&*word.text, "-" | "--"));
    if to.is_some_and(|word| word.text == "--") {
        to = words.next();
    }
    let Some(mut to) = to else {
        return home.map_or(Move::Unknown, |home| Move::To(on_disk(&home.path)));
    };
    // The option with which `cmd.exe` also changes the drive.
    if cfg!(windows) && to.text.eq_ignore_ascii_case("/d") {
        to = words.next().unwrap_or(to);
    }
    let text = slashed(&to.text);
    let text = home.map_or_else(|| text.clone(), |home| home.expand(&text));
    if to.opaque && text.contains(['$', '`', '*', '?']) {
        return Move::Unknown;
    }
    Move::To(on_disk(&text))
}

/// The target one of the texts leads to from one of the directories, and the part that does.
fn follow<'a, 't>(
    mut texts: impl Iterator<Item = &'t str>,
    target: &'a Target,
    bases: &[Base],
    home: Option<&Home>,
) -> Option<(&'a str, String)> {
    let reached = |path: &str| {
        // An absolute path is the same one from every directory.
        let count = if path.starts_with('/') {
            1
        } else {
            bases.len()
        };
        bases
            .iter()
            .take(count)
            .find_map(|base| target.reached_by(path, base))
    };
    texts.find_map(|text| {
        let text = &*slashed(text);
        // A quoted word is one word to the shell, so it can hold a space.
        let whole = path_candidates(text)
            .all(|candidate| candidate != text)
            .then_some(text)
            .into_iter()
            .flat_map(|text| std::iter::once(text).chain(option_values(text)));
        shell_candidates(text)
            .chain(whole)
            .flat_map(path_forms)
            .filter(|form| form.len() <= PATH_LIMIT)
            .find_map(|form| {
                // A quoted `~` is a name, and the quotes are gone here.
                let expanded = home
                    .map(|home| home.expand(form))
                    .filter(|expanded| expanded != form);
                reached(form)
                    .or_else(|| reached(&expanded?))
                    .map(|hit| (hit, form.to_string()))
            })
    })
}

/// Whether a word holds a command of its own, which `echo` or an assignment does not keep from
/// running.
pub(super) fn runs_a_command(text: &str) -> bool {
    ["$(", "`", "<(", ">("]
        .iter()
        .any(|opening| text.contains(opening))
}

/// The words of a command and its redirect targets that can name a file it opens.
fn file_words(command: &SimpleCommand) -> impl Iterator<Item = &Word> {
    command
        .words
        .iter()
        .enumerate()
        .filter(|(index, word)| {
            shell_word_cwd(command, *index, Some(".")).is_some() || runs_a_command(&word.text)
        })
        .map(|(_, word)| word)
        .chain(command.redirects.iter().map(|redirect| &redirect.target))
}

fn first_word(command: &SimpleCommand) -> &str {
    command.words.first().map_or("", |word| &word.text)
}

/// How many directories one line is read from.
const DIRECTORY_LIMIT: usize = 8;

/// The first hit of a word that leads to the target through links, else of a glob that can expand
/// to it, for lines `judge_shell` finds no mention in. A word is read from the directory of the
/// call and from the last ones a `cd` before it may have led to, because only the run shows which
/// of them took effect.
pub fn follow_shell<'a>(
    lines: &[Tokenized],
    target: &'a Target,
    start: &Path,
    home: Option<&Home>,
) -> Option<Hit<'a>> {
    let hit = |subject: &str, (entry, text): (&'a str, String)| Hit {
        entry,
        reason: format!("{subject} reaches {} through {text}", target.noun(entry)),
    };
    for line in lines {
        let mut bases = vec![Base::new(start)];
        for command in &line.commands {
            let words = file_words(command).map(|word| word.text.as_str());
            let (commands, words): (Vec<&str>, Vec<&str>) =
                words.partition(|text| runs_a_command(text));
            let commands: Vec<String> = commands.into_iter().map(unquoted).collect();
            let inner = commands
                .iter()
                .flat_map(|text| untokenizable_line_candidates(text));
            if let Some(found) = follow(words.into_iter().chain(inner), target, &bases, home) {
                return Some(hit(first_word(command), found));
            }
            if let Move::To(to) = changed_directory(command, home) {
                // The `cd` before this one may have failed or been undone. The last base stays the
                // directory every `cd` so far led to.
                let next = [bases.first(), bases.last()].map(|base| base?.join(&to));
                for base in next.into_iter().flatten() {
                    if let Some(at) = bases.iter().skip(1).position(|known| *known == base) {
                        bases.remove(at + 1);
                    }
                    bases.push(base);
                    if bases.len() > DIRECTORY_LIMIT {
                        bases.remove(1);
                    }
                }
            }
        }
        for span in &line.unread {
            let stripped = unquoted(span);
            let candidates = untokenizable_line_candidates(&stripped);
            if let Some(found) = follow(candidates.into_iter(), target, &bases, home) {
                return Some(hit("untokenizable command line", found));
            }
        }
    }
    expand_shell(lines, target, start, home)
}

/// The first hit of a glob that can expand to the target. The shell expands a whole word in the
/// directory it is in, so a relative one is read from there alone, and not at all while only the
/// shell knows that directory.
fn expand_shell<'a>(
    lines: &[Tokenized],
    target: &'a Target,
    start: &Path,
    home: Option<&Home>,
) -> Option<Hit<'a>> {
    let start = Base::new(start);
    for line in lines {
        // Where the line is now, `None` while only the shell knows it.
        let mut here = Some(start.clone());
        for command in &line.commands {
            // An absolute path is the same one from every directory.
            let base = |is_absolute: bool| here.as_ref().or(is_absolute.then_some(&start));
            for word in file_words(command).filter(|word| word.glob) {
                // `**` matches what `*` does, so a run of them can make any glob long.
                let mut text = word.text.clone();
                while text.contains("**") {
                    text = text.replace("**", "*");
                }
                if text.len() > PATH_LIMIT {
                    continue;
                }
                let text = slashed(&text);
                let text = home.map_or_else(|| text.clone(), |home| home.expand(&text));
                let entry =
                    base(text.starts_with('/')).and_then(|base| target.globbed_by(&text, base));
                if let Some(entry) = entry {
                    return Some(Hit {
                        entry,
                        reason: format!(
                            "{} may expand {} to {}",
                            first_word(command),
                            word.text,
                            target.noun(entry)
                        ),
                    });
                }
            }
            here = match changed_directory(command, home) {
                Move::Stays => here,
                Move::To(to) => base(to.has_root()).and_then(|base| base.join(&to)),
                Move::Unknown => None,
            };
        }
    }
    None
}

/// The row subject and judgment of a shell call, or `None` when it is not routed here. A shell
/// call with no command string cannot be read, so it takes the placeholder subject and breaks.
pub fn judge(
    call_name: &str,
    shell: &ShellCall,
    protected: &Protected,
    home: Option<&Home>,
    cwd: Option<&str>,
) -> Option<(String, Judgment)> {
    if !shell.is_shell {
        return None;
    }
    if shell.lines.is_empty() {
        return Some((
            "-".to_string(),
            Judgment::Broken(format!(
                "unjudgeable shell call {call_name}: no command string under any command-arg name"
            )),
        ));
    }
    let target = Target::Protected(protected);
    let hit = judge_shell(&shell.lines, &target, cwd).or_else(|| {
        let start = directory(cwd, protected.root());
        follow_shell(&shell.lines, &target, &start, home)
    })?;
    let reason = match outside_namesake(&shell.lines, hit.entry, protected, cwd) {
        Some(path) => format!(
            "{} (matched by name: {path} is outside the project; use a file tool to change it)",
            hit.reason
        ),
        None => hit.reason,
    };
    Some((hit.entry.to_string(), Judgment::Broken(reason)))
}

/// The first path that mentions `entry`, when every one that does is known to lie outside the
/// project and leads to no protected entry. The command still breaks: a path outside does not show
/// that the command changes nothing inside, as `cp /tmp/x/biome.json .` does.
fn outside_namesake(
    lines: &[Tokenized],
    entry: &str,
    protected: &Protected,
    cwd: Option<&str>,
) -> Option<String> {
    if lines.iter().any(|line| !line.unread.is_empty()) {
        return None;
    }
    let root = protected.root().to_string_lossy();
    let base = Base::new(&directory(cwd, protected.root()));
    let commands = || lines.iter().flat_map(|line| &line.commands);
    let moves = commands().any(|command| !matches!(changed_directory(command, None), Move::Stays));
    let mut first = None;
    for (word, word_cwd) in commands().flat_map(|command| {
        let words = command.words.iter().enumerate();
        let targets = command.redirects.iter().map(|redirect| &redirect.target);
        words
            .map(move |(index, word)| (word, shell_word_cwd(command, index, cwd)))
            .chain(targets.map(move |target| (target, cwd)))
    }) {
        for candidate in path_candidates(&word.text)
            .filter(|candidate| mentions_shell_path(candidate, entry, word_cwd))
        {
            let is_absolute = slashed(candidate).starts_with('/');
            // Only the shell knows the home directory, and only Windows where `C:name` is.
            let is_placed =
                is_absolute || !(moves || candidate.starts_with('~') || candidate.contains(':'));
            let path = shell_path(candidate, word_cwd);
            let is_outside = is_placed
                && !word.opaque
                && locate(&path, &root) == Location::Outside
                && protected.reached_by(candidate, &base).is_none();
            if !is_outside {
                return None;
            }
            first.get_or_insert(if is_absolute {
                (*candidate).to_string()
            } else {
                path
            });
        }
    }
    first
}

pub fn registration(protected: Protected, config: Protected, home: Option<Home>) -> Registration {
    Registration {
        label: "shell-mod".to_string(),
        judge: Judge::ShellMod {
            protected,
            config,
            home,
        },
    }
}
