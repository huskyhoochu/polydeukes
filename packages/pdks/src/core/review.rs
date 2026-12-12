//! Compare validated discipline lists by ID across both surfaces.

use super::config::{Config, Level, Surface};

pub const LABEL: &str = "delegation-review";

pub enum Kind {
    Deleted,
    Draft,
    Lowered,
}

impl Kind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Deleted => "deleted",
            Self::Draft => "draft",
            Self::Lowered => "lowered",
        }
    }
}

pub struct Weakening {
    pub id: String,
    pub kind: Kind,
}

/// A draft conversion takes precedence over losing the active entry's enforce level.
/// A change of list alone keeps the same ID.
pub fn weakenings(before: &Config, after: &Config) -> Vec<Weakening> {
    let active = |id: &str| {
        after
            .entries(Surface::Session)
            .iter()
            .find(|entry| entry.id == id)
    };
    let mut changes = Vec::new();
    for entry in before.entries(Surface::Session) {
        let kind = match active(&entry.id) {
            None if after.drafts.contains(&entry.id) => Kind::Draft,
            None => Kind::Deleted,
            Some(next) if entry.level == Level::Block && next.level == Level::Advise => {
                Kind::Lowered
            }
            Some(_) => continue,
        };
        changes.push(Weakening {
            id: entry.id.clone(),
            kind,
        });
    }
    for id in &before.drafts {
        if !after.drafts.contains(id) && active(id).is_none() {
            changes.push(Weakening {
                id: id.clone(),
                kind: Kind::Deleted,
            });
        }
    }
    changes
}
