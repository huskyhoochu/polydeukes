//! Compare validated discipline snapshots without running a session or writing telemetry.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::core::config::{Config, DISCIPLINE_LISTS, Delegation, define_config};
use crate::core::review;
use crate::load_config::{self, CONFIG_FILENAMES, Loaded, parse_text};
use crate::{cases, staged};

struct Discipline {
    authority: &'static str,
    list: &'static str,
    fields: Value,
}

struct Side {
    config: Config,
    entries: BTreeMap<String, Discipline>,
}

fn mode(layer: &Delegation) -> &'static str {
    match layer {
        Delegation::Review(_) => "review",
        Delegation::Open(_) => "open",
    }
}

impl Side {
    fn authority(&self) -> Option<Value> {
        let layer = self.config.delegation.as_ref()?;
        Some(json!({"mode":mode(layer),"path":layer.path()}))
    }

    fn git(snapshot: Option<staged::Snapshot>) -> Result<Option<Self>, String> {
        snapshot
            .map(|s| Self::new(s.loaded, &s.source, &s.path))
            .transpose()
    }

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
            let loaded =
                load_config::load(root, &source, name, None, None).map_err(|e| e.message)?;
            found = Some(Self::new(loaded, &source, name)?);
        }
        Ok(found)
    }

    // Compiled declarations discard their expressions and draft descriptions. Read those
    // fields from the same validated bytes, never a second filesystem read, and in declaration
    // form, so rewriting an entry in another surface form is not a change.
    fn new(loaded: Loaded, source: &str, path: &str) -> Result<Self, String> {
        let mut entries = BTreeMap::new();
        let mut collect = |data: Value, authority| -> Result<(), String> {
            let data = define_config(&data)?.ir;
            for list in DISCIPLINE_LISTS {
                if let Some(items) = data.get(list).and_then(Value::as_array) {
                    for item in items {
                        let id = item
                            .get("id")
                            .and_then(Value::as_str)
                            .expect("validated id");
                        entries.insert(
                            id.to_owned(),
                            Discipline {
                                authority,
                                list,
                                fields: item.clone(),
                            },
                        );
                    }
                }
            }
            Ok(())
        };
        collect(parse_text(source, path)?, "root")?;
        if let Some(layer) = loaded.delegated {
            let delegation = loaded
                .config
                .delegation
                .as_ref()
                .expect("loaded delegation");
            collect(parse_text(&layer.source, &layer.path)?, mode(delegation))?;
        }
        Ok(Self {
            config: loaded.config,
            entries,
        })
    }

    fn empty() -> Result<Self, String> {
        Ok(Self {
            config: define_config(&json!({}))?,
            entries: BTreeMap::new(),
        })
    }
}

fn keys(value: &Value) -> impl Iterator<Item = &String> {
    value.as_object().expect("validated declaration").keys()
}

fn changes(before: &Side, after: &Side) -> Vec<Value> {
    let weakenings = review::weakenings(&before.config, &after.config);
    let ids: BTreeSet<_> = before.entries.keys().chain(after.entries.keys()).collect();
    let mut rows = Vec::new();
    for id in ids {
        let old = before.entries.get(id);
        let new = after.entries.get(id);
        let mut kinds = Vec::new();
        let mut authority = None;
        if let Some(change) = weakenings.iter().find(|w| w.id == *id) {
            kinds.push(change.kind.as_str());
        }
        if old.is_none() {
            kinds.push("added");
        }
        if let (Some(a), Some(b)) = (old, new) {
            if a.authority != b.authority {
                authority = Some([a.authority, b.authority]);
            }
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
        if let Some(pair) = authority {
            rows.push(json!({"id":id,"kinds":kinds,"authority":pair}));
        } else if !kinds.is_empty() {
            rows.push(json!({"id":id,"kinds":kinds}));
        }
    }
    rows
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
    // Parser diagnostics can quote arbitrary source lines, including the witness token.
    let index = staged::index(&root)
        .and_then(Side::git)
        .map_err(|_private| "cannot read valid index config at Git root")?;
    let (from, to, before, after) = match flag.as_str() {
        "--staged" => (
            "HEAD",
            "index",
            staged::head(&root)
                .and_then(Side::git)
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
    let old = before.authority();
    let new = after.authority();
    if old != new {
        report
            .as_object_mut()
            .expect("report object")
            .insert("authority".into(), json!({"before":old,"after":new}));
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
        if ["/authority/before/path", "/authority/after/path"]
            .into_iter()
            .filter_map(|path| report.pointer(path)?.as_str())
            .any(|path| path.contains(&witness.token))
        {
            return Err("a reported path contains a witness token".into());
        }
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
