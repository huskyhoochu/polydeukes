//! Unified diff to the input IR: one pure translation, no judgment and no disk.
//!
//! The accepted grammar is finite: `diff --git` blocks and header-less `---`/`+++` blocks,
//! covering creation, deletion, modification, mode-only changes, renames and binary blobs.
//! Anything else is an error, so an unrecognised shape fails the run closed instead of
//! translating to a partial observation.
//!
//! A modification's `pre` and `post` are the hunk's `-` and `+` lines, never the whole file.
//! A creation and a deletion carry the whole text because every line of the file is in the
//! hunk.

use serde_json::{Value, json};

use crate::core::protocol::{Input, ToolCall};
use crate::core::validation::js_trim;
use crate::load_config::CONFIG_FILENAMES;

/// The tool name a staged write is dispatched under.
pub const STAGED_WRITE: &str = "staged-write";
/// The tool name a staged deletion is dispatched under.
pub const STAGED_DELETE: &str = "staged-delete";

/// What a `---` or `+++` line names.
#[derive(PartialEq)]
enum Side {
    DevNull,
    Path(String),
}

impl Side {
    fn path(&self) -> Option<String> {
        match self {
            Self::DevNull => None,
            Self::Path(path) => Some(path.clone()),
        }
    }
}

/// What one file block of the diff says, before it becomes tool calls.
#[derive(Default)]
struct Block {
    /// The `diff --git` header's two paths, when the block carries that header.
    header_paths: Option<(String, String)>,
    /// The prefixes of the two sides when they are not `a/` and `b/`.
    prefixes: Option<(&'static str, &'static str)>,
    old_path: Option<Side>,
    new_path: Option<Side>,
    rename_from: Option<String>,
    /// The new path of a rename or a copy.
    rename_to: Option<String>,
    /// The old path of a copy, which is still there after the change.
    copy_from: Option<String>,
    binary: bool,
    /// `deleted file mode` seen: the only sign of a deletion when the file was empty.
    deleted_file: bool,
    /// `new file mode` seen: the only sign of a creation when the file is empty.
    new_file: bool,
    removed: Vec<String>,
    added: Vec<String>,
    /// The hunks with their context, kept only for a config file.
    hunks: Vec<Hunk>,
}

impl Block {
    /// The path before and after the change; a side the file does not exist on is `None`.
    fn sides(&self) -> (Option<String>, Option<String>) {
        let (old, new) = self.header_paths.clone().unzip();
        // Only the rename lines have no prefix that could be part of the path.
        let side = |named: &Option<Side>, renamed: &Option<String>, header| {
            renamed.clone().or_else(|| match named {
                Some(side) => side.path(),
                None => header,
            })
        };
        let from = side(&self.old_path, &self.rename_from, old);
        let to = side(&self.new_path, &self.rename_to, new);
        (
            from.filter(|_| !self.new_file && self.copy_from.is_none()),
            to.filter(|_| !self.deleted_file),
        )
    }
}

/// Whether a path ends in a config file's name, whatever directory or prefix comes before it.
fn names_config(path: &str) -> bool {
    path.rsplit('/')
        .next()
        .is_some_and(|name| CONFIG_FILENAMES.contains(&name))
}

/// The prefixes `diff.mnemonicPrefix` puts on the two sides. Git never gives both sides the same
/// one, so an equal pair is a directory in a diff without prefixes.
fn mnemonic_prefixes(old: &str, new: &str) -> Option<(&'static str, &'static str)> {
    let of = |path: &str| {
        ["c/", "i/", "w/", "o/"]
            .into_iter()
            .find(|prefix| path.starts_with(prefix))
    };
    let (old, new) = (of(old)?, of(new)?);
    (old != new).then_some((old, new))
}

fn strip_once(path: &str, prefix: &str) -> String {
    path.strip_prefix(prefix).unwrap_or(path).to_string()
}

/// A path as git prints it after `rename from` / `rename to`: quoted only when it has to be.
fn read_bare_path(raw: &str) -> String {
    if raw.starts_with('"') {
        unquote_path(raw)
    } else {
        raw.to_string()
    }
}

/// Decode git's C-quoted path form. The octal escapes are bytes of the path, so they are
/// collected and decoded as UTF-8 together.
fn unquote_path(quoted: &str) -> String {
    let mut chars = quoted.chars();
    chars.next();
    chars.next_back();
    let mut bytes: Vec<u8> = Vec::new();
    let mut buffer = [0; 4];
    while let Some(character) = chars.next() {
        if character != '\\' {
            bytes.extend(character.encode_utf8(&mut buffer).bytes());
            continue;
        }
        let octal: String = chars.as_str().chars().take(3).collect();
        if octal.len() == 3 && octal.chars().all(|digit| ('0'..='7').contains(&digit)) {
            let value = u32::from_str_radix(&octal, 8).unwrap_or_default();
            bytes.push(u8::try_from(value & 0xff).unwrap_or_default());
            chars.nth(2);
            continue;
        }
        match chars.next() {
            Some('t') => bytes.push(0x09),
            Some('n') => bytes.push(0x0a),
            Some('r') => bytes.push(0x0d),
            Some(other) => bytes.extend(other.encode_utf8(&mut buffer).bytes().take(1)),
            None => {}
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The side a `---`/`+++` line names. A quoted path is unquoted
/// before anything is cut, because a quoted path may itself contain a tab; an unquoted one is
/// cut at the tab `diff -u` puts its timestamp behind. Exactly one `a/` or `b/` level is
/// stripped, so a repository directory literally named `a/` survives.
fn read_path(rest: &str, prefix: &str) -> Side {
    let path = if rest.starts_with('"') {
        let end = rest.rfind('"').map_or(rest.len(), |at| at + 1);
        unquote_path(rest.get(..end).unwrap_or(rest))
    } else {
        rest.split_once('\t')
            .map_or(rest, |(path, _)| path)
            .to_string()
    };
    if path == "/dev/null" {
        Side::DevNull
    } else {
        Side::Path(strip_once(&path, prefix))
    }
}

/// The two paths of a `diff --git a/X b/Y` header with their prefixes, or `None` when they cannot
/// be read.
fn read_header_paths(rest: &str) -> Option<(String, String)> {
    if rest.starts_with('"') {
        let end = rest.find("\" \"")?;
        let old = unquote_path(rest.get(..=end)?);
        let new = unquote_path(rest.get(end + 2..)?);
        return Some((old, new));
    }
    // Unquoted paths may contain spaces, and git writes no separator between the two. The
    // halves are equal in length whenever the prefixes are, which is git's own output; the
    // midpoint split is what recovers them. Lengths count UTF-16 units, as the original does.
    let units = rest.encode_utf16().count();
    let middle = (units % 2 == 1).then_some(units / 2);
    let mut offset = 0;
    let split = middle.and_then(|middle| {
        rest.char_indices().find_map(|(index, character)| {
            let at = offset;
            offset += character.len_utf16();
            (middle > 0 && at == middle && character == ' ').then_some(index)
        })
    });
    let (old, new) = match split.and_then(|index| rest.split_at_checked(index)) {
        Some((old, tail)) => (old, tail.strip_prefix(' ')?),
        None => rest.split_once(' ')?,
    };
    Some((old.to_string(), new.to_string()))
}

/// A run of ASCII digits at the start of `text` and what follows it.
fn number(text: &str) -> Option<(usize, &str)> {
    let end = text
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(text.len());
    let (digits, rest) = text.split_at_checked(end)?;
    if digits.is_empty() {
        return None;
    }
    Some((digits.parse().unwrap_or(usize::MAX), rest))
}

struct Range {
    start: usize,
    count: usize,
}

fn range(text: &str) -> Option<(Range, &str)> {
    let (line, rest) = number(text)?;
    let (count, rest) = match rest.strip_prefix(',') {
        Some(rest) => number(rest)?,
        None => (1, rest),
    };
    // An empty range names the line before the insertion point.
    let start = if count == 0 {
        line
    } else {
        line.saturating_sub(1)
    };
    Some((Range { start, count }, rest))
}

fn read_hunk(line: &str) -> Option<(Range, Range)> {
    let (old, rest) = range(line.strip_prefix("@@ -")?)?;
    let (new, rest) = range(rest.strip_prefix(" +")?)?;
    rest.starts_with(" @@").then_some((old, new))
}

#[derive(Default)]
struct Lines {
    start: usize,
    text: Vec<String>,
}

struct Hunk {
    old: Lines,
    new: Lines,
}

/// One config file's block with the context lines the tool calls leave out.
pub struct Patch {
    /// The path before and after the change; a side the file does not exist on is `None`.
    pub from: Option<String>,
    pub to: Option<String>,
    binary: bool,
    copied: bool,
    hunks: Vec<Hunk>,
}

/// A file's lines, with its final line break as an empty last one.
fn lines(text: &str) -> Vec<&str> {
    text.split('\n').collect()
}

impl Patch {
    fn new(block: &mut Block) -> Option<Self> {
        let (from, to) = block.sides();
        let named = [&from, &to]
            .into_iter()
            .flatten()
            .any(|path| names_config(path));
        named.then(|| Self {
            from,
            to,
            binary: block.binary,
            copied: block.copy_from.is_some(),
            hunks: std::mem::take(&mut block.hunks),
        })
    }

    /// The block changes no content: a mode change or an exact rename.
    pub fn keeps_content(&self) -> bool {
        self.hunks.is_empty() && !self.binary && self.from.is_some() && self.to.is_some()
    }

    /// The whole text of a created or deleted file, whose every line is in its hunk.
    pub fn whole(&self) -> Option<String> {
        let side: fn(&Hunk) -> &Lines = match (&self.from, &self.to) {
            (None, Some(_)) if !self.copied => |hunk| &hunk.new,
            (Some(_), None) => |hunk| &hunk.old,
            _ => return None,
        };
        (!self.binary).then(|| {
            self.hunks
                .iter()
                .flat_map(|hunk| &side(hunk).text)
                .fold(String::new(), |text, line| text + line + "\n")
        })
    }

    fn apply(&self, text: &str, sides: fn(&Hunk) -> (&Lines, &Lines)) -> Option<String> {
        let base = lines(text);
        let mut cursor = 0;
        let mut result = Vec::new();
        for hunk in &self.hunks {
            let (from, to) = sides(hunk);
            result.extend_from_slice(base.get(cursor..from.start)?);
            cursor = from.start.checked_add(from.text.len())?;
            if result.len() != to.start || base.get(from.start..cursor)? != from.text {
                return None;
            }
            result.extend(to.text.iter().map(String::as_str));
        }
        result.extend_from_slice(base.get(cursor..)?);
        (!self.hunks.is_empty()).then(|| result.join("\n"))
    }

    /// Whether the patch turns `before` into `after`. A change of the final line break alone is
    /// not in the lines a patch carries.
    pub fn turns(&self, before: &str, after: &str) -> bool {
        self.apply(before, |hunk| (&hunk.old, &hunk.new))
            .is_some_and(|result| result.trim_end_matches('\n') == after.trim_end_matches('\n'))
    }

    /// Both sides when `worktree` is one of them. A staged deletion can leave the original file
    /// in the working tree, so the longer side is preferred when a pure insertion or deletion
    /// matches both.
    pub fn versions(&self, worktree: &str) -> Option<(String, String)> {
        let forward = self.apply(worktree, |hunk| (&hunk.old, &hunk.new));
        let reverse = self.apply(worktree, |hunk| (&hunk.new, &hunk.old));
        match (forward, reverse) {
            (Some(post), Some(pre)) if post.len() < pre.len() => Some((worktree.into(), post)),
            (_, Some(pre)) => Some((pre, worktree.into())),
            (Some(post), None) => Some((worktree.into(), post)),
            (None, None) => None,
        }
    }
}

fn consume_hunk<'a>(
    lines: &mut std::iter::Peekable<impl Iterator<Item = &'a str>>,
    block: &mut Block,
    mut capture: Option<&mut Hunk>,
    mut old_left: usize,
    mut new_left: usize,
) -> Result<(), String> {
    while old_left > 0 || new_left > 0 {
        let body = match lines.next() {
            Some(body) if !(body.is_empty() && lines.peek().is_none()) => body,
            _ => {
                return Err("unified diff: hunk ends before its declared lines".to_string());
            }
        };
        if body.starts_with('\\') {
            continue;
        }
        // A line the declared counts have no room for is a malformed hunk: judging the
        // lines that fit and dropping the rest would be an observation smaller than
        // the input, so the whole run fails closed instead.
        if let Some(added) = body.strip_prefix('+')
            && new_left > 0
        {
            if let Some(h) = &mut capture {
                h.new.text.push(added.to_owned());
            }
            block.added.push(added.to_string());
            new_left -= 1;
        } else if let Some(removed) = body.strip_prefix('-')
            && old_left > 0
        {
            if let Some(h) = &mut capture {
                h.old.text.push(removed.to_owned());
            }
            block.removed.push(removed.to_string());
            old_left -= 1;
        } else if (body.starts_with(' ') || body.is_empty()) && old_left > 0 && new_left > 0 {
            if let Some(h) = &mut capture {
                let context = body.strip_prefix(' ').unwrap_or(body);
                h.old.text.push(context.to_owned());
                h.new.text.push(context.to_owned());
            }
            old_left -= 1;
            new_left -= 1;
        } else {
            return Err(format!("unified diff: unknown hunk line: {body}"));
        }
    }
    Ok(())
}

/// Whether `line` is where GNU diff names a changed file without a header. The words cannot always
/// be split into paths, so the change can neither be judged nor be given to the block before it.
fn names_no_block(line: &str, current: Option<&Block>) -> bool {
    if line.starts_with("Binary files ") {
        current.is_none_or(|block| block.old_path.is_some() || block.binary)
    } else {
        line.starts_with("Only in ") && line.contains(": ")
    }
}

/// Split the text into file blocks, reading hunk bodies by the line counts their headers
/// declare. The counts keep a removed `-- note` line (which reads as `--- note`) from being
/// taken for a new file header: header lines are only recognised outside a hunk.
fn parse_blocks(text: &str) -> Result<Vec<Block>, String> {
    let mut lines = text.split('\n').peekable();
    let mut blocks: Vec<Block> = Vec::new();
    let mut current: Option<Block> = None;

    while let Some(line) = lines.next() {
        // The empty element after the final newline is not a line.
        if line.is_empty() && lines.peek().is_none() {
            continue;
        }

        if line.starts_with("diff --cc ") || line.starts_with("diff --combined ") {
            return Err(format!(
                "unified diff: combined diffs are not translatable: {line}"
            ));
        }

        if let Some(rest) = line.strip_prefix("diff --git ") {
            blocks.extend(current.take());
            let named = read_header_paths(rest);
            let prefixes = named
                .as_ref()
                .and_then(|(old, new)| mnemonic_prefixes(old, new));
            let (before, after) = prefixes.unwrap_or(("a/", "b/"));
            current = Some(Block {
                header_paths: named
                    .map(|(old, new)| (strip_once(&old, before), strip_once(&new, after))),
                prefixes,
                ..Block::default()
            });
            continue;
        }

        if let Some(rest) = line.strip_prefix("--- ") {
            // A second `---` outside a hunk starts a new header-less block.
            if current
                .as_ref()
                .is_some_and(|block| block.old_path.is_some())
            {
                blocks.extend(current.take());
            }
            let block = current.get_or_insert_default();
            let prefix = block.prefixes.map_or("a/", |(old, _)| old);
            block.old_path = Some(read_path(rest, prefix));
            continue;
        }

        if let Some(rest) = line.strip_prefix("+++ ") {
            let block = current.get_or_insert_default();
            if block.old_path.is_none() {
                return Err(format!(
                    "unified diff: '+++' line with no '---' partner: {line}"
                ));
            }
            let prefix = block.prefixes.map_or("b/", |(_, new)| new);
            block.new_path = Some(read_path(rest, prefix));
            continue;
        }

        if let Some((old, new)) = read_hunk(line) {
            let block = current.get_or_insert_default();
            if (block.old_path.is_none() || block.new_path.is_none())
                && block.header_paths.is_none()
            {
                return Err(format!("unified diff: hunk with no file header: {line}"));
            }
            let (from, to) = block.sides();
            let mut hunk = [from, to]
                .into_iter()
                .flatten()
                .any(|path| names_config(&path))
                .then(|| Hunk {
                    old: Lines {
                        start: old.start,
                        ..Lines::default()
                    },
                    new: Lines {
                        start: new.start,
                        ..Lines::default()
                    },
                });
            consume_hunk(&mut lines, block, hunk.as_mut(), old.count, new.count)?;
            block.hunks.extend(hunk);
            continue;
        }

        if names_no_block(line, current.as_ref()) {
            return Err(format!(
                "unified diff: a changed file has no header; use `git diff`, or `git diff --no-index` for two directories: {line}"
            ));
        }

        if let Some(rest) = line.strip_prefix("rename from ") {
            current.get_or_insert_default().rename_from = Some(read_bare_path(rest));
        } else if let Some(rest) = line
            .strip_prefix("rename to ")
            .or_else(|| line.strip_prefix("copy to "))
        {
            current.get_or_insert_default().rename_to = Some(read_bare_path(rest));
        } else if let Some(rest) = line.strip_prefix("copy from ") {
            current.get_or_insert_default().copy_from = Some(read_bare_path(rest));
        } else if line.starts_with("deleted file mode ") {
            current.get_or_insert_default().deleted_file = true;
        } else if line.starts_with("new file mode ") {
            current.get_or_insert_default().new_file = true;
        } else if line.starts_with("Binary files ") || line == "GIT binary patch" {
            current.get_or_insert_default().binary = true;
        }
        // Everything else outside a hunk is an extended header line (`index`, `old mode`,
        // `similarity index`, a binary patch's base85 payload) that names nothing this
        // translation reads.
    }

    blocks.extend(current);
    Ok(blocks)
}

fn tool_call(name: &str, path: &str, file_change: Option<Value>) -> ToolCall {
    ToolCall {
        name: name.to_string(),
        args: Some(json!({ "file_path": path })),
        cwd: None,
        file_change,
    }
}

/// The tool calls one block translates to, in the order the judgment sees them.
fn block_tool_calls(block: &Block) -> Result<Vec<ToolCall>, String> {
    let removed = block.removed.join("\n");
    let added = block.added.join("\n");

    if let (Some(from), Some(to)) = (&block.rename_from, &block.rename_to) {
        // A binary rename shows no text, and an empty one would claim that nothing changed.
        let written = if block.binary {
            json!({ "kind": "modify", "path": to })
        } else {
            json!({ "kind": "modify", "path": to, "pre": removed, "post": added })
        };
        return Ok(vec![
            tool_call(
                STAGED_DELETE,
                from,
                Some(json!({ "kind": "delete", "path": from })),
            ),
            tool_call(STAGED_WRITE, to, Some(written)),
        ]);
    }

    // An empty file's deletion or creation carries no `---`/`+++` pair and no hunk, so the
    // mode line is the only evidence of which one it is.
    let deletion = block.new_path == Some(Side::DevNull) || block.deleted_file;
    let (named, from_header) = if deletion {
        (
            block.old_path.as_ref().and_then(Side::path),
            block.header_paths.as_ref().map(|(old, _)| old.clone()),
        )
    } else {
        (
            block.new_path.as_ref().and_then(Side::path),
            block.header_paths.as_ref().map(|(_, new)| new.clone()),
        )
    };
    let Some(path) = named.or(from_header) else {
        return Err("unified diff: a file block names no path".to_string());
    };

    if block.binary {
        let name = if deletion {
            STAGED_DELETE
        } else {
            STAGED_WRITE
        };
        return Ok(vec![tool_call(name, &path, None)]);
    }
    if deletion {
        let change = json!({ "kind": "delete", "path": path, "pre": removed });
        return Ok(vec![tool_call(STAGED_DELETE, &path, Some(change))]);
    }
    let change = if block.old_path == Some(Side::DevNull) || block.new_file {
        json!({ "kind": "create", "path": path, "post": added })
    } else {
        json!({ "kind": "modify", "path": path, "pre": removed, "post": added })
    };
    Ok(vec![tool_call(STAGED_WRITE, &path, Some(change))])
}

/// Translate a unified diff into the input IR: one tool call per file block in input order (a
/// rename is two, the deletion first), and no actor, because a diff proves no author. The blocks
/// that name a config file, in any directory, come with it.
pub fn translate(text: &str) -> Result<(Input, Vec<Patch>), String> {
    let mut blocks = parse_blocks(text)?;
    // Text that is not blank yet contains no recognised block (a colored diff, a pager
    // banner) must not translate to "nothing staged": an empty observation is a pass, and
    // this input may describe a whole commit.
    if blocks.is_empty() && !js_trim(text).is_empty() {
        return Err("unified diff: no file block recognized in the input".to_string());
    }
    let mut tool_calls = Vec::new();
    for block in &blocks {
        if let (Some(old), None) = (&block.old_path, &block.new_path) {
            return Err(format!(
                "unified diff: '---' line with no '+++' partner: {}",
                match old {
                    Side::DevNull => "null",
                    Side::Path(path) => path,
                }
            ));
        }
        tool_calls.extend(block_tool_calls(block)?);
    }
    let input = Input {
        tool_calls,
        has_world: false,
        actor: None,
        tools: None,
        session: None,
    };
    Ok((input, blocks.iter_mut().filter_map(Patch::new).collect()))
}
