//! The file-change evidence of one `write_file` or `edit_file` call: the file as it is on disk
//! and the content the call would leave there.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde_json::{Map, Value};

use crate::paths::resolve;

pub struct FileChange {
    pub kind: &'static str,
    pub pre: Option<String>,
    pub post: String,
}

impl FileChange {
    /// The IR element, naming the change after `path` (which may differ from the call's own).
    pub fn to_value(&self, path: &str) -> Value {
        let mut change = Map::new();
        change.insert("kind".to_owned(), Value::from(self.kind));
        change.insert("path".to_owned(), Value::from(path));
        if let Some(pre) = &self.pre {
            change.insert("pre".to_owned(), Value::from(pre.as_str()));
        }
        change.insert("post".to_owned(), Value::from(self.post.as_str()));
        Value::Object(change)
    }
}

/// The evidence for one `write_file` or `edit_file` call, `None` when the call proves no change.
pub fn collect(
    tool: &str,
    args: &Map<String, Value>,
    base: &Path,
) -> Result<Option<FileChange>, String> {
    if !matches!(tool, "write_file" | "edit_file") {
        return Ok(None);
    }
    let Some(path) = args
        .get("Path")
        .and_then(Value::as_str)
        .filter(|p| !p.is_empty())
    else {
        return Ok(None);
    };
    let pre = read_pre(base, path)?;
    let Some(post) = post_state(tool, args, pre.as_deref()) else {
        return Ok(None);
    };
    Ok(Some(FileChange {
        kind: if pre.is_some() { "modify" } else { "create" },
        pre,
        post,
    }))
}

fn read_pre(base: &Path, path: &str) -> Result<Option<String>, String> {
    let full = resolve(&base.join(path))?;
    match fs::read(&full) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Ok(None)
        }
        Err(error) => Err(format!("cannot read {}: {error}", full.display())),
    }
}

fn post_state(tool: &str, args: &Map<String, Value>, pre: Option<&str>) -> Option<String> {
    match tool {
        "write_file" => {
            let content = args.get("Content")?.as_str()?;
            let append = args.get("Append").and_then(Value::as_bool).unwrap_or(false);
            if append {
                let mut combined = pre.unwrap_or_default().to_owned();
                combined.push_str(content);
                Some(combined)
            } else {
                Some(content.to_owned())
            }
        }
        "edit_file" => {
            let pre_text = pre?;
            if let Some(edits) = args.get("Edits").and_then(Value::as_array) {
                if edits.is_empty() {
                    return None;
                }
                let mut content = pre_text.to_owned();
                for edit in edits {
                    let obj = edit.as_object()?;
                    let target = obj.get("Target")?.as_str()?;
                    let replacement = obj.get("Replacement")?.as_str()?;
                    if target.is_empty() || !pre_text.contains(target) || !content.contains(target)
                    {
                        return None;
                    }
                    content = content.replace(target, replacement);
                }
                Some(content)
            } else {
                let target = args.get("Target")?.as_str()?;
                let replacement = args.get("Replacement")?.as_str()?;
                if target.is_empty() || !pre_text.contains(target) {
                    return None;
                }
                Some(pre_text.replace(target, replacement))
            }
        }
        _ => None,
    }
}
