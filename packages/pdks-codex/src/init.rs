//! `init`: pin the judge and this executable by absolute path in `.codex/hooks.json` and protect
//! the files that hold the registration.

use std::env::consts::EXE_SUFFIX;
use std::ffi::OsStr;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use serde_json::{Map, Value, json};

use crate::paths::resolve;

const EVENTS: [&str; 4] = [
    "PreToolUse",
    "UserPromptSubmit",
    "PostToolUse",
    "SessionEnd",
];
const MATCHER: &str = "apply_patch|Bash";
const HOOKS: &str = ".codex/hooks.json";
const CODEX_CONFIG: &str = ".codex/config.toml";
const CONFIG_NAMES: [&str; 3] = [
    "polydeukes.config.yaml",
    "polydeukes.config.yml",
    "polydeukes.config.json",
];
const SKILL_PATH: &str = ".agents/skills/discipline-draft/SKILL.md";
const SKILL: &str = include_str!("skill.md");
const SELF_NAME: &str = "pdks-codex";
/// npm puts `pdks.cmd`, not an executable, on a Windows PATH.
const PDKS_NAMES: &[&str] = if cfg!(windows) {
    &["pdks.exe", "pdks.cmd"]
} else {
    &["pdks"]
};
const TRUST: &str = "review and trust the new hook definitions with /hooks in Codex";
const FAILURE_SUFFIX: &str = " || exit 2";

pub fn run(argv0: Option<&OsStr>) -> ExitCode {
    match init(argv0) {
        Ok(lines) => {
            let mut stdout = std::io::stdout().lock();
            for line in lines {
                writeln!(stdout, "{line}").ok();
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn failure(message: &str) -> String {
    format!("{SELF_NAME} init: {message}")
}

fn init(argv0: Option<&OsStr>) -> Result<Vec<String>, String> {
    let dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|path| {
            std::env::split_paths(&path)
                .filter(|dir| dir.is_absolute())
                .collect()
        })
        .unwrap_or_default();
    let pdks = find_on_path(PDKS_NAMES, &dirs)
        .ok_or_else(|| failure("no pdks executable on PATH; install pdks first"))?;
    let this = match argv0 {
        Some(arg) if arg.to_string_lossy().contains(std::path::is_separator) => {
            with_exe_suffix(resolve(Path::new(arg))?)
        }
        _ => find_on_path(&[&format!("{SELF_NAME}{EXE_SUFFIX}")], &dirs)
            .ok_or_else(|| failure(&format!("no {SELF_NAME} executable on PATH")))?,
    };
    let root = std::env::current_dir()
        .map_err(|error| failure(&format!("cannot read the working directory: {error}")))?;

    // Planned before anything is written, so a hooks file of the wrong shape stops init early.
    let (before, hooks) = plan_hooks(&root, &this, &pdks)?;
    let mut lines = run_pdks_init(&pdks, &root)?;
    lines.extend(protect_codex_files(&root)?);
    lines.push(write_hooks(&root, before.as_deref(), &hooks)?);
    lines.push(write_skill(&root)?);
    lines.push(TRUST.to_owned());
    Ok(lines)
}

/// Windows starts `name.exe` from the spelling `name`, but no such file exists to register.
fn with_exe_suffix(mut path: PathBuf) -> PathBuf {
    if cfg!(windows)
        && path
            .extension()
            .is_none_or(|ext| !ext.eq_ignore_ascii_case("exe"))
    {
        path.as_mut_os_string().push(EXE_SUFFIX);
    }
    path
}

fn find_on_path(names: &[&str], dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter()
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|candidate| is_executable_file(candidate))
}

#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable_file(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|meta| meta.is_file())
}

/// The word as the shell that runs a hook reads it. On Windows that is `cmd` or PowerShell, where
/// `'` does not quote for the first and a word both read as is stays bare.
fn quote(word: &str) -> String {
    if cfg!(windows) {
        let bare = |c: char| c.is_alphanumeric() || r"\/:._-~@".contains(c);
        return if word.chars().all(bare) {
            word.to_owned()
        } else {
            format!("\"{word}\"")
        };
    }
    format!("'{}'", word.replace('\'', "'\"'\"'"))
}

/// The first word of a command. PowerShell prints a word that starts with a quote instead of
/// running it, so on Windows only the names inside the path are quoted: `C:\"my apps"\a.exe`.
fn quote_program(path: &str) -> String {
    if cfg!(windows) {
        path.split('\\').map(quote).collect::<Vec<_>>().join("\\")
    } else {
        quote(path)
    }
}

fn handler(command: &str, timeout: u32) -> Value {
    json!({ "type": "command", "command": command, "timeout": timeout })
}

/// The registration this adapter adds under an event, `None` for an event it does not use.
fn registration(event: &str, command: &str) -> Option<Value> {
    match event {
        "PreToolUse" => Some(json!({ "matcher": MATCHER, "hooks": [handler(command, 60)] })),
        "PostToolUse" => Some(json!({ "matcher": MATCHER, "hooks": [handler(command, 30)] })),
        "SessionEnd" => Some(json!({ "hooks": [handler(command, 3)] })),
        _ => None,
    }
}

/// The hooks text before (if the file exists) and after this registration is merged in.
fn plan_hooks(root: &Path, this: &Path, pdks: &Path) -> Result<(Option<String>, String), String> {
    let before = match fs::read_to_string(root.join(HOOKS)) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(failure(&format!("cannot read {HOOKS}: {error}"))),
    };
    let existing = match &before {
        None => Value::Object(Map::new()),
        Some(text) => serde_json::from_str(text)
            .map_err(|error| failure(&format!("{HOOKS} is not valid JSON: {error}")))?,
    };
    let Value::Object(mut file) = existing else {
        return Err(failure(&format!("{HOOKS} must contain a JSON object")));
    };
    let Value::Object(hooks) = file
        .entry("hooks")
        .or_insert_with(|| Value::Object(Map::new()))
    else {
        return Err(failure(&format!("{HOOKS} must contain a hooks object")));
    };
    for path in [this, root, pdks] {
        // Both Windows shells keep expanding inside double quotes, so the hook would never start.
        if cfg!(windows) && path.to_string_lossy().contains(['%', '$', '`']) {
            return Err(failure(&format!(
                "cannot register {}: a Windows shell expands %, $ and ` in it; use a path without them",
                path.display()
            )));
        }
    }
    let command = [
        quote_program(&this.to_string_lossy()),
        quote("hook"),
        quote("--project-root"),
        quote(&root.to_string_lossy()),
        quote("--pdks"),
        quote(&pdks.to_string_lossy()),
    ]
    .join(" ");
    for event in EVENTS {
        let mut entries: Vec<Value> = match hooks.get(event) {
            None => Vec::new(),
            Some(Value::Array(entries)) => entries.iter().filter_map(without_owned).collect(),
            Some(_) => return Err(failure(&format!("{event} must be an array"))),
        };
        entries.extend(registration(event, &command));
        if entries.is_empty() {
            hooks.shift_remove(event);
        } else {
            hooks.insert(event.to_owned(), Value::Array(entries));
        }
    }
    let text = serde_json::to_string_pretty(&Value::Object(file))
        .map_err(|error| failure(&error.to_string()))?;
    Ok((before, format!("{text}\n")))
}

/// The entry without the handlers this adapter or its 0.20.x predecessor registered; `None` when
/// that leaves it with no handler at all. An entry that never had handlers is kept as is.
fn without_owned(entry: &Value) -> Option<Value> {
    let Some(handlers) = entry.get("hooks").and_then(Value::as_array) else {
        return Some(entry.clone());
    };
    let siblings: Vec<Value> = handlers
        .iter()
        .filter(|handler| !is_owned(handler))
        .cloned()
        .collect();
    if siblings.is_empty() && !handlers.is_empty() {
        return None;
    }
    let mut kept = entry.clone();
    if let Some(slot) = kept.get_mut("hooks") {
        *slot = Value::Array(siblings);
    }
    Some(kept)
}

/// A handler is ours when its words end the way one of the two registrations we wrote ends.
fn is_owned(handler: &Value) -> bool {
    let Some(command) = handler.get("command").and_then(Value::as_str) else {
        return false;
    };
    let command = command.strip_suffix(FAILURE_SUFFIX).unwrap_or(command);
    let Some(words) = shell_words(command) else {
        return false;
    };
    if words.len() < 6 {
        return false;
    }
    let tail: Vec<&str> = words
        .iter()
        .rev()
        .take(5)
        .rev()
        .map(String::as_str)
        .collect();
    let absolute = |word: &str| Path::new(word).is_absolute();
    match (words.first(), tail.as_slice()) {
        (Some(first), ["adapter", "codex", "hook", "--project-root", root]) => {
            absolute(first) && absolute(root)
        }
        (Some(first), ["hook", "--project-root", root, "--pdks", pdks]) => {
            Path::new(first).file_name() == Some(OsStr::new(&format!("{SELF_NAME}{EXE_SUFFIX}")))
                && absolute(root)
                && absolute(pdks)
        }
        _ => false,
    }
}

/// The words of a command written by `quote` and joined with one space. `None` for anything else.
fn shell_words(command: &str) -> Option<Vec<String>> {
    if cfg!(windows) {
        return windows_words(command);
    }
    let mut words = Vec::new();
    let mut rest = command;
    while !rest.is_empty() {
        rest = rest.strip_prefix('\'')?;
        let mut word = String::new();
        loop {
            if let Some(after) = rest.strip_prefix("'\"'\"'") {
                word.push('\'');
                rest = after;
            } else if let Some(after) = rest.strip_prefix('\'') {
                rest = after;
                break;
            } else {
                let next = rest.chars().next()?;
                word.push(next);
                rest = rest.strip_prefix(next)?;
            }
        }
        words.push(word);
        if !rest.is_empty() {
            rest = rest.strip_prefix(' ')?;
        }
    }
    Some(words)
}

fn windows_words(command: &str) -> Option<Vec<String>> {
    let mut words = vec![String::new()];
    let mut quoted = false;
    for character in command.chars() {
        match character {
            '"' => quoted = !quoted,
            ' ' if !quoted => words.push(String::new()),
            _ => words.last_mut()?.push(character),
        }
    }
    (!quoted).then_some(words)
}

/// Have `pdks` create the config and the telemetry ignore line when they are missing; returns the
/// non-empty lines it reported.
fn run_pdks_init(pdks: &Path, root: &Path) -> Result<Vec<String>, String> {
    let output = Command::new(pdks)
        .arg("init")
        .env("NoDefaultCurrentDirectoryInExePath", "1")
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| failure(&format!("cannot run {} init: {error}", pdks.display())))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_owned)
            .collect());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    Err(if stderr.trim().is_empty() {
        failure(&format!("{} init failed", pdks.display()))
    } else {
        stderr.trim_end().to_owned()
    })
}

/// Add the two Codex files to the config's `protectedPaths`, leaving every other byte of the
/// config alone. Only an empty `[]` list and a block list are edited. Returns the report line
/// when the config was rewritten.
fn protect_codex_files(root: &Path) -> Result<Option<String>, String> {
    let wanted = [HOOKS, CODEX_CONFIG];
    let name = CONFIG_NAMES
        .into_iter()
        .find(|name| root.join(name).is_file())
        .unwrap_or(CONFIG_NAMES[0]);
    let by_hand = || {
        failure(&format!(
            "add {HOOKS} and {CODEX_CONFIG} to protectedPaths in {name}, then run init again"
        ))
    };
    let path = root.join(name);
    let text = fs::read_to_string(&path)
        .map_err(|error| failure(&format!("cannot read {name}: {error}")))?;
    let present = protected_paths(&text).ok_or_else(by_hand)?;
    let missing: Vec<&str> = wanted
        .into_iter()
        .filter(|path| !present.iter().any(|item| item == path))
        .collect();
    if missing.is_empty() {
        return Ok(None);
    }
    let edited = append_items(&text, &missing).ok_or_else(by_hand)?;
    let confirmed = protected_paths(&edited).is_some_and(|items| {
        wanted
            .iter()
            .all(|path| items.iter().any(|item| item == path))
    });
    if !confirmed {
        return Err(by_hand());
    }
    fs::write(&path, edited).map_err(|error| failure(&format!("cannot write {name}: {error}")))?;
    Ok(Some(format!("updated {name}")))
}

fn protected_paths(text: &str) -> Option<Vec<String>> {
    let config: Value = serde_saphyr::from_str(text).ok()?;
    let list = match config.get("protectedPaths") {
        Some(Value::Object(fields)) => Some(fields.get("paths")?),
        list => list,
    };
    match list {
        None | Some(Value::Null) => Some(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| item.as_str().map(str::to_owned))
            .collect(),
        Some(_) => None,
    }
}

/// The text with `- '<path>'` lines added to a top-level `protectedPaths` list, or to the list
/// under its `paths`, that is either `[]` or a block list.
fn append_items(text: &str, paths: &[&str]) -> Option<String> {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let mut key = lines
        .iter()
        .position(|line| line.starts_with("protectedPaths:"))?;
    let mut head = "protectedPaths:".to_owned();
    // The form that can be locked keeps the list under a `paths:` line of its own.
    let nested = lines
        .iter()
        .skip(key + 1)
        .take_while(|line| line.starts_with(' ') || line.trim().is_empty())
        .position(|line| line.trim_start().starts_with("paths:"));
    if let Some(offset) = nested {
        key += 1 + offset;
        let line = lines.get(key)?;
        head = format!(
            "{}paths:",
            line.get(..line.len() - line.trim_start().len())?
        );
    }
    let value = lines.get(key)?.strip_prefix(&head)?.trim().to_owned();
    let (last, indent) = if value == "[]" {
        head.clone_into(lines.get_mut(key)?);
        (
            key,
            format!("{}  ", head.strip_suffix("paths:").unwrap_or_default()),
        )
    } else if value.is_empty() {
        let indent = item_indent(lines.get(key + 1)?)?.to_owned();
        let items = lines
            .iter()
            .skip(key + 1)
            .take_while(|line| item_indent(line) == Some(indent.as_str()))
            .count();
        (key + items, indent)
    } else {
        return None;
    };
    for (offset, path) in paths.iter().enumerate() {
        lines.insert(last + 1 + offset, format!("{indent}- '{path}'"));
    }
    Some(lines.join("\n"))
}

/// The leading whitespace of a block-list item line, `None` for any other line.
fn item_indent(line: &str) -> Option<&str> {
    let rest = line.trim_start();
    rest.starts_with("- ")
        .then(|| line.get(..line.len() - rest.len()))
        .flatten()
}

/// The skill stays as the owner left it once it exists.
fn write_skill(root: &Path) -> Result<String, String> {
    let path = root.join(SKILL_PATH);
    if path.exists() {
        return Ok(format!("unchanged {SKILL_PATH}"));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| failure(&format!("cannot create {}: {error}", parent.display())))?;
    }
    fs::write(&path, SKILL)
        .map_err(|error| failure(&format!("cannot write {}: {error}", path.display())))?;
    Ok(format!("created {SKILL_PATH}"))
}

fn write_hooks(root: &Path, before: Option<&str>, text: &str) -> Result<String, String> {
    if before == Some(text) {
        return Ok(format!("unchanged {HOOKS}"));
    }
    let path = root.join(HOOKS);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| failure(&format!("cannot create {}: {error}", parent.display())))?;
    }
    fs::write(&path, text)
        .map_err(|error| failure(&format!("cannot write {}: {error}", path.display())))?;
    Ok(format!(
        "{} {HOOKS}",
        if before.is_none() {
            "created"
        } else {
            "updated"
        }
    ))
}
