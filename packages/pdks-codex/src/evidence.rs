//! Adapter-owned lifecycle evidence for one Codex session: one JSONL file per session or agent.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

fn sessions_dir(root: &Path) -> PathBuf {
    root.join(".polydeukes").join("codex-sessions")
}

fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 15])
        .filter_map(|nibble| char::from_digit(u32::from(nibble), 16))
        .collect()
}

/// The file for one session or subagent identity, named by hashes so that host-supplied ids
/// never become path components.
pub fn path(root: &Path, session_id: &str, agent_id: Option<&str>) -> PathBuf {
    let session_hash = sha256_hex(session_id);
    let filename = match agent_id {
        None => format!("{session_hash}.jsonl"),
        Some(agent_id) => format!("{session_hash}-{}.jsonl", sha256_hex(agent_id)),
    };
    sessions_dir(root).join(filename)
}

/// Append one record in receive order.
pub fn append(path: &Path, record: &Value) -> Result<(), String> {
    let failed = |error: std::io::Error| format!("session evidence could not be written ({error})");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(failed)?;
    }
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .map_err(failed)?;
    file.write_all(format!("{record}\n").as_bytes())
        .map_err(failed)
}

/// Remove one session's file; an already absent file is a successful cleanup.
pub fn remove(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            Err(format!("session evidence could not be removed ({error})"))
        }
        _ => Ok(()),
    }
}

/// Remove the main and subagent evidence files belonging to `session_id`, leaving other sessions
/// and unrelated entries untouched.
pub fn remove_session(root: &Path, session_id: &str) -> Result<(), String> {
    let dir = sessions_dir(root);
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("session evidence could not be removed ({error})")),
    };
    let session_hash = sha256_hex(session_id);
    let mut matched = Vec::new();
    let mut first_error: Option<String> = None;
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                first_error.get_or_insert_with(|| {
                    format!("session evidence could not be removed ({error})")
                });
                continue;
            }
        };
        if entry
            .file_name()
            .to_str()
            .is_some_and(|name| belongs_to_session(name, &session_hash))
        {
            matched.push(entry.path());
        }
    }
    matched.sort();
    for path in matched {
        if let Err(error) = remove(&path) {
            first_error.get_or_insert(error);
        }
    }
    first_error.map_or(Ok(()), Err)
}

fn belongs_to_session(name: &str, session_hash: &str) -> bool {
    let Some(rest) = name.strip_prefix(session_hash) else {
        return false;
    };
    rest == ".jsonl"
        || rest
            .strip_prefix('-')
            .and_then(|tail| tail.strip_suffix(".jsonl"))
            .is_some_and(is_sha256_hex)
}

fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Read the file strictly into the IR's `session`. A missing file is an empty history; a user
/// line is checked for its shape but never reaches the IR, because a Codex prompt is not human
/// evidence.
pub fn read(path: &Path) -> Result<Value, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => {
            return Err(format!(
                "session evidence JSONL could not be read ({error})"
            ));
        }
    };
    let source = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = source.split('\n').collect();
    let mut tool_calls = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let number = index + 1;
        if line.is_empty() && number == lines.len() {
            continue;
        }
        if line.trim().is_empty() {
            return Err(format!("session evidence JSONL record {number} is blank"));
        }
        let value: Value = serde_json::from_str(line).map_err(|error| {
            format!("session evidence JSONL record {number} is invalid ({error})")
        })?;
        if let Some(call) = parse_record(&value, number)? {
            tool_calls.push(call);
        }
    }
    Ok(json!({
        "evidencePath": path.to_string_lossy(),
        "userMessages": [],
        "toolCalls": tool_calls,
    }))
}

fn has_only(record: &Map<String, Value>, keys: &[&str]) -> bool {
    record.len() == keys.len() && keys.iter().all(|key| record.contains_key(*key))
}

/// The tool call a record carries, `None` for a well-formed user record.
fn parse_record(value: &Value, number: usize) -> Result<Option<Value>, String> {
    let Some(record) = value.as_object() else {
        return Err(format!(
            "session evidence record {number} is not an object with a kind"
        ));
    };
    let Some(kind) = record.get("kind").and_then(Value::as_str) else {
        return Err(format!(
            "session evidence record {number} is not an object with a kind"
        ));
    };
    let user = kind == "user"
        && has_only(record, &["kind", "text", "timestampMs"])
        && record.get("text").is_some_and(Value::is_string)
        && record.get("timestampMs").is_some_and(Value::is_number);
    if user {
        return Ok(None);
    }
    let tool = kind == "tool"
        && (has_only(record, &["kind", "name"])
            || has_only(record, &["kind", "name", "args"])
            || has_only(record, &["kind", "name", "args", "succeeded"]))
        && record.get("name").is_some_and(Value::is_string)
        && record.get("args").is_none_or(Value::is_object)
        && record.get("succeeded").is_none_or(Value::is_boolean);
    if tool {
        let mut call = Map::new();
        for key in ["name", "args", "succeeded"] {
            if let Some(field) = record.get(key) {
                call.insert(key.to_owned(), field.clone());
            }
        }
        attach_normalized_fields(&mut call, record);
        return Ok(Some(Value::Object(call)));
    }
    Err(format!(
        "session evidence record {number} has an invalid {kind} shape"
    ))
}

fn attach_normalized_fields(call: &mut Map<String, Value>, record: &Map<String, Value>) {
    let Some(name) = record.get("name").and_then(Value::as_str) else {
        return;
    };
    let args = record.get("args");
    match name {
        "Bash" => {
            call.insert("action".to_owned(), Value::from("shell"));
            if let Some(command) = args
                .and_then(|args| args.get("command"))
                .and_then(Value::as_str)
                .filter(|text| !text.is_empty())
            {
                call.insert("command".to_owned(), Value::from(command));
            }
        }
        "apply_patch" => {
            call.insert("action".to_owned(), Value::from("edit"));
            if let Some(command) = args
                .and_then(|args| args.get("command"))
                .and_then(Value::as_str)
            {
                let paths = crate::apply_patch::target_paths(command);
                if !paths.is_empty() {
                    call.insert("paths".to_owned(), Value::from(paths));
                }
            }
        }
        _ => {}
    }
}
