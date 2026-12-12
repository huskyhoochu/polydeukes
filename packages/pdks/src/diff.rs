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
    old_path: Option<Side>,
    new_path: Option<Side>,
    rename_from: Option<String>,
    rename_to: Option<String>,
    binary: bool,
    /// `deleted file mode` seen: the only sign of a deletion when the file was empty.
    deleted_file: bool,
    /// `new file mode` seen: the only sign of a creation when the file is empty.
    new_file: bool,
    removed: Vec<String>,
    added: Vec<String>,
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

/// The two paths of a `diff --git a/X b/Y` header, or `None` when they cannot be read.
fn read_header_paths(rest: &str) -> Option<(String, String)> {
    if rest.starts_with('"') {
        let end = rest.find("\" \"")?;
        let old = unquote_path(rest.get(..=end)?);
        let new = unquote_path(rest.get(end + 2..)?);
        return Some((strip_once(&old, "a/"), strip_once(&new, "b/")));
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
    Some((strip_once(old, "a/"), strip_once(new, "b/")))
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

struct Lines {
    start: usize,
    text: Vec<String>,
}

struct Hunk {
    old: Lines,
    new: Lines,
}

/// Context is needed only for the delegated file. The IR still carries only changed lines.
pub struct Patch<'a> {
    path: &'a str,
    hunks: Vec<Hunk>,
}

impl<'a> Patch<'a> {
    pub fn new(path: &'a str) -> Self {
        Self {
            path,
            hunks: Vec::new(),
        }
    }

    fn capture(&mut self, block: &Block, old: &Range, new: &Range) -> Option<&mut Hunk> {
        let named = block.new_path.as_ref().or(block.old_path.as_ref());
        let path = match named {
            Some(Side::Path(path)) => path,
            Some(Side::DevNull) => match block.old_path.as_ref()? {
                Side::Path(path) => path,
                Side::DevNull => return None,
            },
            None => &block.header_paths.as_ref()?.1,
        };
        if path != self.path || block.old_path == Some(Side::DevNull) || block.new_file {
            return None;
        }
        self.hunks.push(Hunk {
            old: Lines {
                start: old.start,
                text: Vec::new(),
            },
            new: Lines {
                start: new.start,
                text: Vec::new(),
            },
        });
        self.hunks.last_mut()
    }

    pub fn has_edits(&self) -> bool {
        !self.hunks.is_empty()
    }

    /// A staged deletion can leave the original file in the working tree. Prefer
    /// the longer matching side when a pure insertion or deletion matches both.
    pub fn versions(&self, worktree: &str) -> Option<(String, String)> {
        let disk: Vec<_> = worktree.split_terminator('\n').collect();
        let apply = |sides: fn(&Hunk) -> (&Lines, &Lines)| {
            let mut cursor = 0;
            let mut result = Vec::new();
            for hunk in &self.hunks {
                let (from, to) = sides(hunk);
                result.extend_from_slice(disk.get(cursor..from.start)?);
                cursor = from.start.checked_add(from.text.len())?;
                if result.len() != to.start || disk.get(from.start..cursor)? != from.text {
                    return None;
                }
                result.extend(to.text.iter().map(String::as_str));
            }
            result.extend_from_slice(disk.get(cursor..)?);
            Some(result.join("\n"))
        };
        if self.hunks.is_empty() {
            return None;
        }
        let forward = apply(|h| (&h.old, &h.new));
        let reverse = apply(|h| (&h.new, &h.old));
        match (forward, reverse) {
            (Some(post), Some(pre)) if post.len() < pre.len() => Some((worktree.into(), post)),
            (_, Some(pre)) => Some((pre, worktree.into())),
            (Some(post), _) => Some((worktree.into(), post)),
            (None, None) => {
                let [hunk] = self.hunks.as_slice() else {
                    return None;
                };
                (hunk.old.start == 0 && hunk.new.start == 0)
                    .then(|| (hunk.old.text.join("\n"), hunk.new.text.join("\n")))
            }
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

/// Split the text into file blocks, reading hunk bodies by the line counts their headers
/// declare. The counts keep a removed `-- note` line (which reads as `--- note`) from being
/// taken for a new file header: header lines are only recognised outside a hunk.
fn parse_blocks(text: &str, mut patch: Option<&mut Patch>) -> Result<Vec<Block>, String> {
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
            current = Some(Block {
                header_paths: read_header_paths(rest),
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
            current.get_or_insert_default().old_path = Some(read_path(rest, "a/"));
            continue;
        }

        if let Some(rest) = line.strip_prefix("+++ ") {
            let block = current.get_or_insert_default();
            if block.old_path.is_none() {
                return Err(format!(
                    "unified diff: '+++' line with no '---' partner: {line}"
                ));
            }
            block.new_path = Some(read_path(rest, "b/"));
            continue;
        }

        if let Some((old, new)) = read_hunk(line) {
            let block = current.get_or_insert_default();
            if (block.old_path.is_none() || block.new_path.is_none())
                && block.header_paths.is_none()
            {
                return Err(format!("unified diff: hunk with no file header: {line}"));
            }
            let capture = patch
                .as_deref_mut()
                .and_then(|p| p.capture(block, &old, &new));
            consume_hunk(&mut lines, block, capture, old.count, new.count)?;
            continue;
        }

        if let Some(rest) = line.strip_prefix("rename from ") {
            current.get_or_insert_default().rename_from = Some(read_bare_path(rest));
        } else if let Some(rest) = line.strip_prefix("rename to ") {
            current.get_or_insert_default().rename_to = Some(read_bare_path(rest));
        } else if line.starts_with("deleted file mode ") {
            current.get_or_insert_default().deleted_file = true;
        } else if line.starts_with("new file mode ") {
            current.get_or_insert_default().new_file = true;
        } else if line.starts_with("Binary files ") || line == "GIT binary patch" {
            let block = current.get_or_insert_default();
            block.binary = true;
            if line.ends_with("and /dev/null differ") {
                block.deleted_file = true;
            }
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
        return Ok(vec![
            tool_call(
                STAGED_DELETE,
                from,
                Some(json!({ "kind": "delete", "path": from })),
            ),
            tool_call(
                STAGED_WRITE,
                to,
                Some(json!({ "kind": "modify", "path": to, "pre": removed, "post": added })),
            ),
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
/// rename is two, the deletion first), and no actor, because a diff proves no author.
pub fn translate(text: &str, review: Option<&mut Patch>) -> Result<Input, String> {
    let blocks = parse_blocks(text, review)?;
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
    Ok(Input {
        tool_calls,
        has_world: false,
        actor: None,
        tools: None,
        session: None,
    })
}
