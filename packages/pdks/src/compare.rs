//! Compare validated discipline snapshots without running a session or writing telemetry.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::core::config::{Config, DISCIPLINE_LISTS, define_config};
use crate::core::review::{self, Kind};
use crate::load_config::{CONFIG_FILENAMES, parse_config_source};
use crate::{cases, staged};

struct Discipline {
    list: &'static str,
    fields: Value,
}

struct Side {
    config: Config,
    entries: BTreeMap<String, Discipline>,
}

impl Side {
    fn disk(root: &Path) -> Result<Option<Self>, String> {
        let mut found = None;
        for name in CONFIG_FILENAMES {
            let file = root.join(name);
            match fs::symlink_metadata(&file) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Ok(meta) if meta.is_file() && found.is_none() => (),
                _ => return Err("expected one regular config file".into()),
            }
            let source = fs::read_to_string(file).map_err(|e| e.to_string())?;
            found = Some(Self::new(parse_config_source(&source, name)?));
        }
        Ok(found)
    }

    // Compiled declarations discard their expressions and draft descriptions. Read those
    // fields in declaration form, so rewriting an entry in another surface form is not a change.
    fn new(config: Config) -> Self {
        let mut entries = BTreeMap::new();
        for list in DISCIPLINE_LISTS {
            let items = config.ir.get(list).and_then(Value::as_array);
            for item in items.into_iter().flatten() {
                let id = item
                    .get("id")
                    .and_then(Value::as_str)
                    .expect("validated id");
                let fields = item.clone();
                entries.insert(id.to_owned(), Discipline { list, fields });
            }
        }
        Self { config, entries }
    }

    fn empty() -> Result<Self, String> {
        Ok(Self::new(define_config(&json!({}))?))
    }
}

fn keys(value: &Value) -> impl Iterator<Item = &String> {
    value.as_object().expect("validated declaration").keys()
}

fn changes(before: &Side, after: &Side) -> Vec<Value> {
    let found = review::policy_diff(&before.config, &after.config);
    let ids: BTreeSet<_> = before.entries.keys().chain(after.entries.keys()).collect();
    let mut rows = Vec::new();
    for id in ids {
        let old = before.entries.get(id);
        let new = after.entries.get(id);
        // A modified declaration is reported by the names of its changed fields instead.
        let mut kinds: Vec<&str> = found
            .iter()
            .filter(|change| {
                !change.is_block && change.name == *id && change.kind != Kind::Modified
            })
            .map(|change| change.kind.as_str())
            .collect();
        if let (Some(a), Some(b)) = (old, new) {
            let mut unknown = a.list != b.list;
            if unknown {
                kinds.push("list");
            }
            let left = &a.fields;
            let right = &b.fields;
            if left.get("draft").is_some() && right.get("draft").is_none() {
                kinds.push("activated");
            }
            if let (Some(first), Some(second)) = (left.get("declare"), right.get("declare")) {
                if left.get("enforce").and_then(Value::as_str) != Some("block")
                    && right.get("enforce").and_then(Value::as_str) == Some("block")
                {
                    kinds.push("raised");
                }
                unknown |= first != second;
                let fields: BTreeSet<_> = keys(first).chain(keys(second)).collect();
                kinds.extend(
                    fields
                        .into_iter()
                        .filter(|key| first.get(*key) != second.get(*key))
                        .map(String::as_str),
                );
            }
            if unknown {
                kinds.push("unknown-impact");
            }
            if left.get("why") != right.get("why") {
                kinds.push("why");
            }
        }
        if !kinds.is_empty() {
            rows.push(json!({"id":id,"kinds":kinds}));
        }
    }
    rows
}

/// The changed policy blocks by name. No value is printed: a block can hold the witness token.
fn policy_changes(before: &Side, after: &Side) -> Vec<Value> {
    let mut blocks: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for change in review::policy_diff(&before.config, &after.config) {
        if change.is_block {
            blocks
                .entry(change.name)
                .or_default()
                .push(if change.kind == Kind::Modified {
                    "policy-modified"
                } else {
                    change.kind.as_str()
                });
        }
    }
    blocks
        .into_iter()
        .map(|(block, kinds)| json!({"block":block,"kinds":kinds}))
        .collect()
}

pub(crate) fn run(args: &[String]) -> Result<String, String> {
    let usage = "expected --staged or --worktree and optional --cases <id> <cases.json>";
    let (flag, rest) = args.split_first().ok_or(usage)?;
    let cases = match rest {
        [] => None,
        [option, id, path] if option == "--cases" => Some((id, path)),
        _ => return Err(usage.into()),
    };
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    let git = |config: Option<Config>| config.map(Side::new);
    // Parser diagnostics can quote arbitrary source lines, including the witness token.
    let index = staged::index(&root)
        .map(git)
        .map_err(|_private| "cannot read valid index config at Git root")?;
    let (from, to, before, after) = match flag.as_str() {
        "--staged" => (
            "HEAD",
            "index",
            staged::head(&root)
                .map(git)
                .map_err(|_private| "cannot read valid HEAD config")?,
            index,
        ),
        "--worktree" => (
            "index",
            "worktree",
            index,
            Side::disk(&root).map_err(|_private| "cannot read valid worktree config")?,
        ),
        _ => return Err(usage.into()),
    };
    if before.is_none() && after.is_none() {
        return Err("no config on either side".into());
    }
    let before = before.map_or_else(Side::empty, Ok)?;
    let after = after.map_or_else(Side::empty, Ok)?;
    let mut report = json!({"before":from,"after":to,"changes":changes(&before,&after)});
    let policy = policy_changes(&before, &after);
    if !policy.is_empty() {
        report
            .as_object_mut()
            .expect("report object")
            .insert("policy".into(), Value::Array(policy));
    }
    if let Some((id, path)) = cases {
        let rows = cases::compare(&root, &before.config, &after.config, id, path).map_err(
            |_private| "expected valid cases and an active shared id on at least one side",
        )?;
        report
            .as_object_mut()
            .expect("report object")
            .insert("cases".into(), rows);
    }
    // Free text on either side can contain the other side's witness token.
    for witness in [&before.config, &after.config]
        .into_iter()
        .filter_map(|c| c.witness.as_ref())
    {
        for (section, key) in [("changes", "id"), ("cases", "name")] {
            if let Some(rows) = report.get(section).and_then(Value::as_array)
                && rows
                    .iter()
                    .filter_map(|r| r.get(key)?.as_str())
                    .any(|s| s.contains(&witness.token))
            {
                return Err("a reported name contains a witness token".into());
            }
        }
    }
    Ok(format!("{report}\n"))
}
