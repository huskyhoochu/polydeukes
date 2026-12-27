//! Post-hoc state comparison. The session surface judges declared calls, so a write nobody
//! declared leaves no row; this module summarizes the protected entries' on-disk state and the
//! config's locked policy, and on the next call names the ones that moved with no judgment row
//! explaining it. It records and never blocks.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::core::config::{Config, RESERVED_LABELS};
use crate::core::path_text::{on_disk, slashed};
use crate::core::review;
use crate::core::telemetry::{self, Event};
use crate::covenant::mention::join_under;

const LABEL: &str = "baseline";

/// One hash per protected entry, keyed by the entry as configured, in configured order.
type Snapshot = Vec<(String, String)>;

/// One hash per held item of the policy, keyed as `locked_policy` names them.
pub type Policy = BTreeMap<String, String>;

struct Stored {
    entries: BTreeMap<String, String>,
    policy: Policy,
    pending: Option<Pending>,
    cut_at: Option<String>,
}

/// What an edit that was let through makes of the policy. The edit lands after its call ends, or
/// never does.
pub struct Pending {
    policy: Policy,
    /// The config file when the edit was judged, to tell an edit that never landed from one that
    /// landed and was undone.
    stamp: String,
}

impl Pending {
    pub fn new(policy: Policy, config: &Path) -> Self {
        Self {
            policy,
            stamp: stamp(config),
        }
    }
}

/// A value that every write of the file changes, even one that puts the same bytes back.
fn stamp(path: &Path) -> String {
    let Ok(meta) = fs::metadata(path) else {
        return String::new();
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        format!("{} {} {}", meta.ino(), meta.ctime(), meta.ctime_nsec())
    }
    #[cfg(not(unix))]
    {
        format!("{} {:?}", meta.len(), meta.modified().ok())
    }
}

/// Every hash of `expected` is still in `policy`. A key `policy` alone has is a new lock.
fn keeps(expected: &Policy, policy: &Policy) -> bool {
    expected
        .iter()
        .all(|(item, hash)| policy.get(item) == Some(hash))
}

fn baseline_path(root: &Path) -> PathBuf {
    root.join(".polydeukes").join("baseline.json")
}

/// A configured entry may be absolute; it is appended under the root rather than replacing it.
fn under_root(root: &Path, relative: &str) -> PathBuf {
    on_disk(&join_under(
        &slashed(&root.to_string_lossy()),
        &slashed(relative),
    ))
}

/// Fold one file's path and bytes into the hash. The path participates, so a rename with
/// identical content moves the hash. An unreadable file contributes a fixed marker: absence
/// is a state, and a file that vanished mid-walk is what the comparison exists to see.
fn fold_file(hasher: &mut Sha256, absolute: &Path, key: &str) {
    hasher.update(key.as_bytes());
    match fs::read(absolute) {
        Ok(bytes) => hasher.update(bytes),
        Err(_) => hasher.update(b"\0absent"),
    }
}

/// Fold everything under `relative` in byte order of the entry names, so an unchanged tree
/// hashes identically twice. A file, or a path that does not exist, is not a traversal
/// failure: a vanished entry hashes to the absence marker.
fn fold_entry(hasher: &mut Sha256, root: &Path, relative: &str) {
    let Ok(children) = fs::read_dir(under_root(root, relative)) else {
        fold_file(hasher, &under_root(root, relative), relative);
        return;
    };
    let mut names: Vec<OsString> = children
        .filter_map(Result::ok)
        .map(|child| child.file_name())
        .collect();
    names.sort();
    for name in names {
        fold_entry(
            hasher,
            root,
            &format!("{relative}/{}", name.to_string_lossy()),
        );
    }
}

pub(crate) fn hex(digest: &[u8]) -> String {
    digest
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .filter_map(|nibble| char::from_digit(u32::from(nibble), 16))
        .collect()
}

fn snapshot(root: &Path, entries: &[String]) -> Snapshot {
    entries
        .iter()
        .map(|entry| {
            let mut hasher = Sha256::new();
            fold_entry(&mut hasher, root, entry);
            (entry.clone(), hex(&hasher.finalize()))
        })
        .collect()
}

/// One hash per held policy block and discipline, and one key each for its lock and a blocking
/// enforce level. Those are apart from the content so that raising one only adds a key: a key that
/// disappears or changes is a lock that was broken, and a new key is a lock that was added.
pub fn locked_policy(config: &Config) -> Policy {
    let mut hashes = Policy::new();
    let items = review::items(config);
    // A witness that appears beside a lock is a change as well, so its absence has a hash.
    if items.iter().any(|item| item.held) {
        hashes.insert("block witness".to_string(), "absent".to_string());
    }
    for item in items.into_iter().filter(|item| item.held) {
        let list = if item.is_block { "block" } else { "discipline" };
        let mut content = item.content();
        // The hash reads the text, where a reordered key would look like a change.
        content.sort_all_objects();
        hashes.insert(
            format!("{list} {}", item.name),
            hex(&Sha256::digest(content.to_string())),
        );
        if item.locked() {
            hashes.insert(format!("locked {list} {}", item.name), String::new());
        }
        if item.blocks() {
            hashes.insert(format!("enforce {}", item.name), String::new());
        }
    }
    hashes
}

/// The stored baseline, or `None` for a missing, corrupt or wrongly shaped file. Absence and
/// corruption are one signal: re-establish and record.
fn read_baseline(path: &Path) -> Option<Stored> {
    let parsed: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let hashes = |value: &Value| {
        value
            .as_object()?
            .iter()
            .map(|(entry, hash)| Some((entry.clone(), hash.as_str()?.to_string())))
            .collect::<Option<Policy>>()
    };
    let entries = hashes(parsed.get("entries")?)?;
    // A baseline of an older version watched no locked policy.
    let policy = parsed
        .get("policy")
        .map_or_else(|| Some(Policy::new()), hashes)?;
    let pending = parsed.get("pending").and_then(|pending| {
        Some(Pending {
            policy: hashes(pending.get("policy")?)?,
            stamp: pending.get("stamp")?.as_str()?.to_string(),
        })
    });
    let cut_at = parsed
        .get("cutAt")
        .and_then(Value::as_str)
        .map(str::to_string);
    Some(Stored {
        entries,
        policy,
        pending,
        cut_at,
    })
}

/// Compare the protected entries against the stored baseline and record each entry that
/// moved with no judgment explaining it.
///
/// Only a `witnessed` or `advised` row explains a change: those mean a mutation of a
/// protected entry was judged and let through. `passed` on a protected entry is a mention,
/// not a mutation, and admitting it would let a read-only call absolve a tamper; `blocked`
/// stopped the call, so admitting it would make provoking a block a licence for every later
/// write. The window is the rows at or after the stored cut, an absent cut admitting all.
/// An entry the previous baseline did not watch is not compared, so editing one's own policy
/// does not read as a tamper.
///
/// The locked policy leaves one row for the config file. Only a person's witness on a judge's own
/// row explains it: a judged edit is already pending, an `advised` row of the lock comes from a
/// change set and not from an edit, and anyone can add an unlocked discipline that breaks on that
/// file. The pending edit is returned while it has not landed: the host may run this call before
/// that edit.
pub fn compare(
    root: &Path,
    telemetry_path: &Path,
    entries: &[String],
    config_path: &str,
    policy: &Policy,
) -> Option<Pending> {
    let records = telemetry::read_records(telemetry_path);
    let path = baseline_path(root);
    let Some(stored) = read_baseline(&path) else {
        telemetry::append(
            telemetry_path,
            Event::Unattributed,
            LABEL,
            &path.to_string_lossy(),
        );
        return None;
    };
    let explains = |subject: &str, by_person: bool| {
        records.iter().any(|record| {
            let judged = RESERVED_LABELS.contains(&record.label.as_str());
            record.subject == subject
                && match record.event {
                    Event::Witnessed => judged || !by_person,
                    Event::Advised => !by_person && record.label != review::LABEL,
                    _ => false,
                }
                && stored
                    .cut_at
                    .as_ref()
                    .is_none_or(|cut| record.timestamp >= *cut)
        })
    };
    let mut moved: Vec<String> = snapshot(root, entries)
        .into_iter()
        .filter(|(entry, hash)| {
            stored
                .entries
                .get(entry)
                .is_some_and(|previous| previous != hash)
                && !explains(entry, false)
        })
        .map(|(entry, _)| entry)
        .collect();
    // The locks of an edit that landed are the ones to keep, whether it added or dropped some.
    let unlanded = stored
        .pending
        .as_ref()
        .is_none_or(|pending| pending.stamp == stamp(&root.join(config_path)));
    let lock_broken = if unlanded {
        !keeps(&stored.policy, policy)
    } else {
        stored
            .pending
            .as_ref()
            .is_some_and(|pending| !keeps(&pending.policy, policy))
    };
    if lock_broken
        && !explains(config_path, true)
        && !moved.iter().any(|entry| entry == config_path)
    {
        moved.push(config_path.to_string());
    }
    for entry in moved {
        telemetry::append(telemetry_path, Event::Unattributed, LABEL, &entry);
    }
    stored.pending.filter(|_| unlanded)
}

/// Re-establish the baseline at call end, so the writes this call itself judged are folded
/// into the hashes. The cut is stamped here, beside the snapshot: both describe the same
/// instant, and an earlier cut would re-admit this call's own rows into the next window.
/// `policy` is the one this call judged by, so a config written since is still compared.
/// `pending` is the edit that has yet to land.
pub fn update(
    root: &Path,
    entries: &[String],
    policy: &Policy,
    pending: Option<&Pending>,
) -> io::Result<()> {
    let hashes: Map<String, Value> = snapshot(root, entries)
        .into_iter()
        .map(|(entry, hash)| (entry, Value::String(hash)))
        .collect();
    let path = baseline_path(root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut stored = json!({ "entries": hashes, "policy": policy, "cutAt": telemetry::iso_utc(telemetry::now_ms()) });
    if let (Some(pending), Some(fields)) = (pending, stored.as_object_mut()) {
        fields.insert(
            "pending".to_string(),
            json!({ "policy": pending.policy, "stamp": pending.stamp }),
        );
    }
    fs::write(path, stored.to_string())
}
