//! Run one shared declaration on isolated session edits.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use serde_json::{Map, Value, json};

use crate::core::config::{Entry, Surface};
use crate::core::protocol::ToolCall;
use crate::core::validation::reject_unknown_keys;
use crate::covenant::discipline::{self, Supply, relativize_for_scope};
use crate::covenant::dispatch::ShellCall;
use crate::covenant::run_covenant::{Attendance, Enforce};
use crate::load_config::parse_config_source;

pub enum Outcome {
    Compared { report: String, matched: bool },
    Unavailable,
}

struct Case<'a> {
    name: &'a str,
    path: &'a str,
    pre: &'a str,
    post: &'a str,
    expected: &'a str,
}

impl<'a> Case<'a> {
    fn parse(fields: &'a Map<String, Value>, root: &Path) -> Result<Self, String> {
        reject_unknown_keys(fields, &["name", "path", "pre", "post", "expected"], "case")?;
        let field = |key: &str| {
            fields
                .get(key)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("'{key}' must be a string"))
        };
        let name = field("name")?;
        if name.trim().is_empty() {
            return Err("case name must not be blank".into());
        }
        let path = field("path")?;
        if path.trim().is_empty()
            || path.starts_with('/')
            || path.ends_with('/')
            || path.contains('\0')
            || matches!(path.rsplit('/').next(), Some("." | ".."))
            || relativize_for_scope(path, root).is_none()
        {
            return Err(format!("{name}: expected a repository-relative file path"));
        }
        let expected = field("expected")?;
        if !matches!(
            expected,
            "passed" | "advised" | "blocked" | "witnessed" | "skipped" | "unmatched"
        ) {
            return Err(format!("{name}: unknown expected result '{expected}'"));
        }
        Ok(Self {
            name,
            path,
            pre: field("pre")?,
            post: field("post")?,
            expected,
        })
    }

    fn actual(&self, entry: &Entry, root: &Path) -> &'static str {
        let call = ToolCall {
            name: "Edit".into(),
            args: None,
            cwd: None,
            file_change: Some(
                json!({"kind":"modify","path":self.path,"pre":self.pre,"post":self.post}),
            ),
        };
        let shell = ShellCall {
            is_shell: false,
            lines: Vec::new(),
            command: None,
        };
        let supply = Supply {
            root,
            actor: None,
            files: &HashMap::new(),
            sidecar: None,
            snapshot: None,
            surface: Surface::Session,
            changes: &json!([self.path]),
        };
        let Some((_, judgment)) =
            discipline::judge(entry, &call, &shell, &supply, Attendance::Attended)
        else {
            return "unmatched";
        };
        judgment
            .verdict(Enforce::Block.for_entry(entry.level), None)
            .event
            .as_str()
    }
}

fn read(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))
}

pub fn run(config_path: &str, id: &str, cases_path: &str) -> Result<Outcome, String> {
    if id.is_empty() {
        return Err("discipline id must not be empty".into());
    }
    let root = std::env::current_dir().map_err(|error| error.to_string())?;
    let config = parse_config_source(&root, &read(config_path)?, config_path)?;
    let fields = read_cases(cases_path)?;
    let cases = parse_cases(&fields, &root)?;
    // The change-set roster contains exactly the active entries from disciplines.
    let Some(entry) = config
        .entries(Surface::ChangeSet)
        .iter()
        .find(|entry| entry.id == id)
    else {
        return Ok(Outcome::Unavailable);
    };
    let mut matched = true;
    let mut rows = Vec::new();
    for case in cases {
        let actual = case.actual(entry, &root);
        let same = actual == case.expected;
        matched &= same;
        rows.push(json!({"name":case.name,"expected":case.expected,"actual":actual,"match":same}));
    }
    Ok(Outcome::Compared {
        report: format!("{}\n", Value::Array(rows)),
        matched,
    })
}

fn read_cases(path: &str) -> Result<Vec<Map<String, Value>>, String> {
    serde_json::from_str(&read(path)?).map_err(|error| format!("{path}: {error}"))
}

fn parse_cases<'a>(fields: &'a [Map<String, Value>], root: &Path) -> Result<Vec<Case<'a>>, String> {
    if fields.is_empty() {
        return Err("expected at least one case".into());
    }
    let mut names = HashSet::new();
    let mut cases = Vec::new();
    for (index, fields) in fields.iter().enumerate() {
        let case =
            Case::parse(fields, root).map_err(|error| format!("case {}: {error}", index + 1))?;
        if !names.insert(case.name) {
            return Err(format!("duplicate case name '{}'", case.name));
        }
        cases.push(case);
    }
    Ok(cases)
}

pub(crate) fn compare(
    root: &Path,
    before: &crate::core::config::Config,
    after: &crate::core::config::Config,
    id: &str,
    path: &str,
) -> Result<Value, String> {
    let find = |entry: &&Entry| entry.id == id;
    let old = before.entries(Surface::ChangeSet).iter().find(find);
    let new = after.entries(Surface::ChangeSet).iter().find(find);
    if old.is_none() && new.is_none() {
        return Err("no active shared entry on either side".into());
    }
    let fields = read_cases(path)?;
    let mut rows = Vec::new();
    for case in parse_cases(&fields, root)? {
        let actual = |entry: &Entry| case.actual(entry, root);
        rows.push(json!({"name":case.name,"expected":case.expected,"before":old.map(actual),"after":new.map(actual)}));
    }
    Ok(Value::Array(rows))
}
