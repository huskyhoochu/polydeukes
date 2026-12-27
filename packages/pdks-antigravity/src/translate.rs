//! Turns one Antigravity hook event into a judge input, lifecycle action, or error.

use std::path::Path;

use serde_json::{Map, Value, json};

use crate::evidence;
use crate::file_change;
use crate::paths::{canonical, canonical_target, name_below, relative, resolve};

const TRUNCATION_KEYS: [&str; 5] = [
    "truncated",
    "toolInputTruncated",
    "tool_input_truncated",
    "inputTruncated",
    "input_truncated",
];

const MUTATING_TOOLS: [&str; 2] = ["write_file", "edit_file"];
const SHELL_TOOLS: [&str; 1] = ["run_command"];
const COMMAND_ARGS: [&str; 1] = ["CommandLine"];

pub enum EventOutcome {
    /// Judge this `PreToolUse` IR; keep `conversation_id` so advisories can be queued.
    Judge { conversation_id: String, ir: Value },
    /// Emit this JSON directly on stdout with exit 0 (lifecycle event handled).
    Reply(Value),
}

pub fn translate(raw: &[u8], root: &Path) -> Result<EventOutcome, String> {
    let text =
        std::str::from_utf8(raw).map_err(|error| format!("payload is not valid UTF-8: {error}"))?;
    let Value::Object(payload) =
        serde_json::from_str::<Value>(text).map_err(|error| error.to_string())?
    else {
        return Err("payload must be an object".to_owned());
    };
    if TRUNCATION_KEYS
        .iter()
        .any(|key| payload.get(*key) == Some(&Value::Bool(true)))
    {
        return Err("host payload is truncated".to_owned());
    }
    let Some(conversation_id) = nonempty(payload.get("conversationId")) else {
        return Err("payload conversationId must be a nonempty string".to_owned());
    };
    match payload.get("hookEventName").and_then(Value::as_str) {
        Some("Stop") => {
            // `Stop` fires at the end of every turn, not only at conversation end; keep tool
            // history so multi-turn `precedent` disciplines remain valid across turns.
            evidence::clear_advisories(root, conversation_id)?;
            Ok(EventOutcome::Reply(json!({})))
        }
        Some("PostInvocation") => {
            let advisories = evidence::drain_advisories(root, conversation_id)?;
            if advisories.is_empty() {
                Ok(EventOutcome::Reply(json!({})))
            } else {
                let message = advisories.join("\n\n");
                Ok(EventOutcome::Reply(json!({
                    "injectSteps": [
                        { "systemMessage": { "systemMessage": message } }
                    ]
                })))
            }
        }
        Some("PostToolUse") => {
            record_tool(&payload, root, conversation_id)?;
            Ok(EventOutcome::Reply(json!({})))
        }
        Some("PreToolUse") => {
            let ir = pre_tool_use(&payload, root, conversation_id)?;
            Ok(EventOutcome::Judge {
                conversation_id: conversation_id.to_owned(),
                ir,
            })
        }
        _ => Err("unsupported hook event".to_owned()),
    }
}

fn nonempty(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

fn record_tool(
    payload: &Map<String, Value>,
    root: &Path,
    conversation_id: &str,
) -> Result<(), String> {
    let Some(tool_call) = payload.get("toolCall").and_then(Value::as_object) else {
        return Err("post-tool payload must include a toolCall object".to_owned());
    };
    let (Some(name), Some(args)) = (
        tool_call.get("name").and_then(Value::as_str),
        tool_call.get("args").filter(|a| a.is_object()),
    ) else {
        return Err("post-tool toolCall must name a tool and object args".to_owned());
    };
    let file = evidence::history_path(root, conversation_id);
    // Validate existing file before appending so corruption surfaces immediately.
    evidence::read_tool_calls(&file)?;
    let mut record = Map::new();
    record.insert("kind".to_owned(), Value::from("tool"));
    record.insert("name".to_owned(), Value::from(name));
    record.insert("args".to_owned(), args.clone());
    if let Some(succeeded) = tool_succeeded(name, payload) {
        record.insert("succeeded".to_owned(), Value::Bool(succeeded));
    }
    evidence::append_line(&file, &Value::Object(record))
}

fn tool_succeeded(name: &str, payload: &Map<String, Value>) -> Option<bool> {
    if let Some(error) = payload.get("error").and_then(Value::as_str)
        && !error.is_empty()
    {
        return Some(false);
    }
    if name == "run_command" {
        let result = payload.get("result").and_then(Value::as_str)?;
        return parse_run_command_succeeded(result);
    }
    if matches!(
        name,
        "read_file" | "edit_file" | "write_file" | "invoke_subagent"
    ) && payload.get("error").and_then(Value::as_str) == Some("")
    {
        return Some(true);
    }
    None
}

fn parse_run_command_succeeded(result: &str) -> Option<bool> {
    let first = result.lines().next()?.trim_end_matches('\r');
    let rest = first.strip_prefix("Command exited with code ")?;
    let digits = rest.strip_suffix('.')?;
    if digits.is_empty() || !digits.as_bytes().iter().all(u8::is_ascii_digit) {
        return None;
    }
    let code: u32 = digits.parse().ok()?;
    Some(code == 0)
}

fn pre_tool_use(
    payload: &Map<String, Value>,
    root: &Path,
    conversation_id: &str,
) -> Result<Value, String> {
    let Some(tool_call) = payload.get("toolCall").and_then(Value::as_object) else {
        return Err("invalid pre-tool envelope: missing toolCall".to_owned());
    };
    let (Some(tool), Some(args)) = (
        tool_call.get("name").and_then(Value::as_str),
        tool_call.get("args").and_then(Value::as_object),
    ) else {
        return Err("invalid pre-tool envelope: toolCall needs name and args".to_owned());
    };
    let cwd = payload
        .get("cwd")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map_or(root, Path::new);

    let mutating = MUTATING_TOOLS.contains(&tool);
    let shell = SHELL_TOOLS.contains(&tool);
    if !mutating && !shell {
        return Err(format!("unsupported tool {tool}"));
    }

    let history_file = evidence::history_path(root, conversation_id);
    let tool_calls_history = evidence::read_tool_calls(&history_file)?;
    let transcript_path = nonempty(payload.get("transcriptPath")).map(Path::new);
    let user_messages = transcript_path
        .map(evidence::read_user_messages)
        .unwrap_or_default();
    let evidence_path = transcript_path.map_or_else(
        || history_file.to_string_lossy().into_owned(),
        |p| p.to_string_lossy().into_owned(),
    );

    let real_root = canonical(root)?;
    let base = canonical(cwd)?;
    let tool_calls = if mutating {
        mutating_calls(tool, args, &base, &real_root)?
    } else {
        vec![call_from(tool, args, &base, &real_root)]
    };

    Ok(json!({
        "toolCalls": tool_calls,
        "subagentSpawns": [],
        "userMessages": [],
        "session": {
            "evidencePath": evidence_path,
            "userMessages": user_messages,
            "toolCalls": tool_calls_history,
        },
        "tools": {
            "mutating": MUTATING_TOOLS,
            "shell": SHELL_TOOLS,
            "commandArgs": COMMAND_ARGS,
        },
    }))
}

/// A call whose arguments keep the host's spelling, with the directory they start from.
fn call_from(tool: &str, args: &Map<String, Value>, base: &Path, real_root: &Path) -> Value {
    let from_root = relative(real_root, base);
    let from_root = if from_root.is_empty() {
        "."
    } else {
        from_root.as_str()
    };
    json!({ "name": tool, "args": args, "cwd": from_root })
}

fn mutating_calls(
    tool: &str,
    args: &Map<String, Value>,
    base: &Path,
    real_root: &Path,
) -> Result<Vec<Value>, String> {
    let Some(raw_path) = args
        .get("Path")
        .and_then(Value::as_str)
        .filter(|p| !p.is_empty())
    else {
        return Ok(vec![call_from(tool, args, base, real_root)]);
    };
    let names = target_paths(raw_path, base, real_root)?;
    let change = file_change::collect(tool, raw_path, args, base)?;
    let mut calls = Vec::new();
    for path in names {
        let mut entry = Map::new();
        entry.insert("name".to_owned(), Value::from(tool));
        let mut norm_args = args.clone();
        norm_args.insert("Path".to_owned(), Value::from(path.as_str()));
        entry.insert("args".to_owned(), Value::Object(norm_args));
        if let Some(fc) = &change {
            entry.insert("fileChange".to_owned(), fc.to_value(&path));
        }
        calls.push(Value::Object(entry));
    }
    Ok(calls)
}

fn target_paths(path: &str, base: &Path, real_root: &Path) -> Result<Vec<String>, String> {
    let absolute = resolve(&base.join(path))?;
    let spelled = name_below(&absolute, real_root);
    let Some(real) = canonical_target(&absolute)? else {
        return Ok(vec![spelled]);
    };
    let real_name = name_below(&real, real_root);
    Ok(if real_name == spelled {
        vec![spelled]
    } else {
        vec![spelled, real_name]
    })
}
