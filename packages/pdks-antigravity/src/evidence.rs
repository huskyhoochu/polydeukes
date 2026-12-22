//! Adapter-owned lifecycle evidence and advisory queue for one Antigravity conversation:
//! one JSONL history file and one advisory queue file per conversation.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

fn sessions_dir(root: &Path) -> PathBuf {
    root.join(".polydeukes").join("antigravity-sessions")
}

fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 15])
        .filter_map(|nibble| char::from_digit(u32::from(nibble), 16))
        .collect()
}

/// The tool-history JSONL file for one conversation, named by hash so host-supplied ids
/// never become path components.
pub fn history_path(root: &Path, conversation_id: &str) -> PathBuf {
    sessions_dir(root).join(format!("{}.jsonl", sha256_hex(conversation_id)))
}

/// The queued advisory messages waiting for the next `PostInvocation` hook in this conversation.
pub fn advisories_path(root: &Path, conversation_id: &str) -> PathBuf {
    sessions_dir(root).join(format!("{}.advisories.jsonl", sha256_hex(conversation_id)))
}

/// Append one JSON record line.
pub fn append_line(path: &Path, record: &Value) -> Result<(), String> {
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

/// Queue one advisory text to be relayed on `PostInvocation`.
pub fn queue_advisory(root: &Path, conversation_id: &str, text: &str) -> Result<(), String> {
    let path = advisories_path(root, conversation_id);
    append_line(&path, &json!({ "text": text }))
}

/// Read and clear all queued advisories for this conversation.
pub fn drain_advisories(root: &Path, conversation_id: &str) -> Result<Vec<String>, String> {
    let path = advisories_path(root, conversation_id);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("advisory queue could not be read ({error})")),
    };
    remove(&path)?;
    let mut out = Vec::new();
    for line in String::from_utf8_lossy(&bytes).lines() {
        if line.trim().is_empty() {
            continue;
        }
        if let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(line)
            && let Some(text) = obj.get("text").and_then(Value::as_str)
            && !text.is_empty()
        {
            out.push(text.to_owned());
        }
    }
    Ok(out)
}

/// Remove one file; an already absent file is a successful cleanup.
pub fn remove(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            Err(format!("session evidence could not be removed ({error})"))
        }
        _ => Ok(()),
    }
}

/// Remove pending advisories for a conversation on `Stop`, keeping tool history intact across turns.
pub fn clear_advisories(root: &Path, conversation_id: &str) -> Result<(), String> {
    remove(&advisories_path(root, conversation_id))
}

/// Read the history JSONL strictly into normalized IR `toolCalls`.
pub fn read_tool_calls(path: &Path) -> Result<Vec<Value>, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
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
        tool_calls.push(parse_tool_record(&value, number)?);
    }
    Ok(tool_calls)
}

fn parse_tool_record(value: &Value, number: usize) -> Result<Value, String> {
    let Some(record) = value.as_object() else {
        return Err(format!("session evidence record {number} is not an object"));
    };
    let Some(kind) = record.get("kind").and_then(Value::as_str) else {
        return Err(format!(
            "session evidence record {number} is not an object with a kind"
        ));
    };
    if kind != "tool"
        || !record.get("name").is_some_and(Value::is_string)
        || !record.get("args").is_none_or(Value::is_object)
        || !record.get("succeeded").is_none_or(Value::is_boolean)
    {
        return Err(format!(
            "session evidence record {number} has an invalid {kind} shape"
        ));
    }
    let mut call = Map::new();
    for key in ["name", "args", "succeeded"] {
        if let Some(field) = record.get(key) {
            call.insert(key.to_owned(), field.clone());
        }
    }
    attach_normalized_fields(&mut call, record);
    Ok(Value::Object(call))
}

fn attach_normalized_fields(call: &mut Map<String, Value>, record: &Map<String, Value>) {
    let Some(name) = record.get("name").and_then(Value::as_str) else {
        return;
    };
    let args = record.get("args");
    match name {
        "run_command" => {
            call.insert("action".to_owned(), Value::from("shell"));
            if let Some(command) = args
                .and_then(|a| a.get("CommandLine"))
                .and_then(Value::as_str)
                .filter(|t| !t.is_empty())
            {
                call.insert("command".to_owned(), Value::from(command));
            }
        }
        "read_file" => {
            call.insert("action".to_owned(), Value::from("read"));
            if let Some(path) = args
                .and_then(|a| a.get("Path"))
                .and_then(Value::as_str)
                .filter(|t| !t.is_empty())
            {
                call.insert("paths".to_owned(), json!([path]));
            }
        }
        "edit_file" | "write_file" => {
            call.insert("action".to_owned(), Value::from("edit"));
            if let Some(path) = args
                .and_then(|a| a.get("Path"))
                .and_then(Value::as_str)
                .filter(|t| !t.is_empty())
            {
                call.insert("paths".to_owned(), json!([path]));
            }
        }
        "invoke_subagent" => {
            call.insert("action".to_owned(), Value::from("spawn"));
            let role = args
                .and_then(|a| a.get("TypeName").or_else(|| a.get("Role")))
                .and_then(Value::as_str)
                .filter(|t| !t.is_empty());
            if let Some(role) = role {
                call.insert("role".to_owned(), Value::from(role));
            }
        }
        _ => {}
    }
}

/// Extract explicit human messages (`source == "USER_EXPLICIT"` and `type == "USER_INPUT"`)
/// from the Antigravity JSONL transcript, stripping the `<USER_REQUEST>` wrapper if present.
pub fn read_user_messages(transcript_path: &Path) -> Vec<Value> {
    let Ok(bytes) = fs::read(transcript_path) else {
        return Vec::new();
    };
    let mut messages = Vec::new();
    for line in String::from_utf8_lossy(&bytes).lines() {
        if line.trim().is_empty() {
            continue;
        }
        let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if obj.get("source").and_then(Value::as_str) != Some("USER_EXPLICIT")
            || obj.get("type").and_then(Value::as_str) != Some("USER_INPUT")
        {
            continue;
        }
        let Some(raw_content) = obj.get("content").and_then(Value::as_str) else {
            continue;
        };
        let text = unwrap_user_request(raw_content);
        if text.is_empty() {
            continue;
        }
        let mut msg = Map::new();
        msg.insert("text".to_owned(), Value::from(text));
        if let Some(ts) = obj
            .get("created_at")
            .and_then(Value::as_str)
            .and_then(parse_instant)
        {
            msg.insert("timestampMs".to_owned(), Value::from(ts));
        }
        messages.push(Value::Object(msg));
    }
    messages
}

fn parse_instant(text: &str) -> Option<i64> {
    let (date, time) = match text.split_once('T') {
        Some((date, time)) => (date, Some(time)),
        None => (text, None),
    };
    let mut parts = date.split('-');
    let year = digits(parts.next()?, 4)?;
    let month = digits(parts.next()?, 2)?;
    let day = digits(parts.next()?, 2)?;
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let (clock, offset) = match time {
        None => (0, 0),
        Some(time) => clock_and_offset(time)?,
    };
    Some(days_from_civil(year, month, day) * 86_400_000 + clock - offset)
}

fn clock_and_offset(time: &str) -> Option<(i64, i64)> {
    let (clock, offset) = if let Some(clock) = time.strip_suffix('Z') {
        (clock, 0)
    } else {
        let at = time.rfind(['+', '-'])?;
        let (clock, zone) = time.split_at(at);
        let (sign, zone) = zone.split_at(1);
        let (hours, minutes) = zone.split_once(':')?;
        let minutes = digits(hours, 2)? * 60 + digits(minutes, 2)?;
        (clock, if sign == "-" { -minutes } else { minutes } * 60_000)
    };
    let mut fields = clock.split(':');
    let hours = digits(fields.next()?, 2)?;
    let minutes = digits(fields.next()?, 2)?;
    let (seconds, fraction) = match fields.next() {
        None => (0, 0),
        Some(field) => {
            let (whole, fraction) = field.split_once('.').unwrap_or((field, ""));
            let millis: String = fraction.chars().chain("000".chars()).take(3).collect();
            (digits(whole, 2)?, digits(&millis, 3)?)
        }
    };
    if fields.next().is_some() || hours > 24 || minutes > 59 || seconds > 59 {
        return None;
    }
    Some((
        ((hours * 60 + minutes) * 60 + seconds) * 1000 + fraction,
        offset,
    ))
}

fn digits(text: &str, len: usize) -> Option<i64> {
    if text.len() != len || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * m + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn unwrap_user_request(content: &str) -> &str {
    let trimmed = content.trim();
    if let Some((_, after)) = trimmed.split_once("<USER_REQUEST>")
        && let Some((inner, _)) = after.split_once("</USER_REQUEST>")
    {
        return inner.trim();
    }
    trimmed
}
