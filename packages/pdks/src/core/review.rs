//! What changed between two validated configs, one policy block or discipline at a time.

use serde_json::Value;

use super::config::{Config, DISCIPLINE_LISTS, POLICY_BLOCKS};

pub const LABEL: &str = "policy-lock";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Added,
    Deleted,
    Draft,
    Lowered,
    Locked,
    Unlocked,
    Modified,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Deleted => "deleted",
            Self::Draft => "draft",
            Self::Lowered => "lowered",
            Self::Locked => "locked",
            Self::Unlocked => "unlocked",
            Self::Modified => "modified",
        }
    }
}

/// One policy block or discipline of a config. A discipline may be named like a block.
#[derive(Clone, Copy)]
pub struct Item<'a> {
    pub is_block: bool,
    pub name: &'a str,
    /// Locked, or the witness block of a config that locks anything: whoever sets the token can
    /// open every lock.
    pub held: bool,
    fields: &'a Value,
}

impl Item<'_> {
    pub fn locked(&self) -> bool {
        self.fields.get("locked") == Some(&Value::Bool(true))
    }

    pub fn blocks(&self) -> bool {
        self.fields.get("enforce").and_then(Value::as_str) == Some("block")
    }

    pub fn is_witness(&self) -> bool {
        self.is_block && self.name == "witness"
    }

    pub fn is_draft(&self) -> bool {
        self.fields.get("draft").is_some()
    }

    /// What a lock keeps as it is: a block without its `locked` key, or the compiled form of a
    /// discipline's declaration. A draft has none, so filling in a locked draft is a change.
    pub fn content(&self) -> Value {
        if !self.is_block {
            return self.fields.get("declare").cloned().unwrap_or_default();
        }
        let mut content = self.fields.clone();
        if let Value::Object(fields) = &mut content {
            fields.shift_remove("locked");
            if self.name == "protectedPaths" {
                return fields.shift_remove("paths").unwrap_or_default();
            }
        }
        content
    }
}

pub fn items(config: &Config) -> Vec<Item<'_>> {
    let blocks = POLICY_BLOCKS.into_iter().filter_map(|name| {
        Some(Item {
            is_block: true,
            name,
            held: false,
            fields: config.ir.get(name)?,
        })
    });
    let disciplines = DISCIPLINE_LISTS
        .into_iter()
        .filter_map(|list| config.ir.get(list)?.as_array())
        .flatten()
        .filter_map(|fields| {
            Some(Item {
                is_block: false,
                name: fields.get("id")?.as_str()?,
                held: false,
                fields,
            })
        });
    let mut items: Vec<_> = blocks.chain(disciplines).collect();
    let any_locked = items.iter().any(Item::locked);
    for item in &mut items {
        item.held = item.locked() || (any_locked && item.is_witness());
    }
    items
}

pub struct Change {
    pub is_block: bool,
    pub name: String,
    pub kind: Kind,
    /// The item was held before the change, so the change needs a person. Locking an item,
    /// raising its enforce level and adding one are never such a change, except that a config
    /// with a lock and no witness cannot be given a witness.
    pub breaks_lock: bool,
}

/// Every change that a lock can forbid, plus the added and newly locked items. A renamed
/// discipline is a deleted one and an added one.
pub fn policy_diff(before: &Config, after: &Config) -> Vec<Change> {
    let (old, new) = (items(before), items(after));
    let find = |list: &[Item<'_>], item: &Item<'_>| {
        list.iter()
            .position(|other| other.is_block == item.is_block && other.name == item.name)
    };
    let any_held = old.iter().any(|item| item.held);
    let mut changes = Vec::new();
    let mut push = |item: &Item<'_>, kind, breaks_lock| {
        changes.push(Change {
            is_block: item.is_block,
            name: item.name.to_string(),
            kind,
            breaks_lock,
        });
    };
    for item in &old {
        let Some(next) = find(&new, item).and_then(|at| new.get(at)) else {
            push(item, Kind::Deleted, item.held);
            continue;
        };
        // Losing the declaration already says that the enforce level is gone too.
        let drafted = next.is_draft() && !item.is_draft();
        for (kind, holds) in [
            (Kind::Draft, drafted),
            (Kind::Lowered, !drafted && item.blocks() && !next.blocks()),
            (Kind::Modified, !drafted && item.content() != next.content()),
            (Kind::Unlocked, item.locked() && !next.locked()),
        ] {
            if holds {
                push(item, kind, item.held);
            }
        }
        if !item.locked() && next.locked() {
            push(item, Kind::Locked, false);
        }
    }
    for item in new.iter().filter(|item| find(&old, item).is_none()) {
        push(item, Kind::Added, any_held && item.is_witness());
        if item.locked() {
            push(item, Kind::Locked, false);
        }
    }
    changes
}
