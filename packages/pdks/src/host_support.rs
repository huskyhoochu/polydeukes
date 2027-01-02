//! Measured host capability table and static declaration requirement matching for `pdks explain`.
//!
//! Host capabilities are loaded as data from `data/host-support.json`, keyed by exact
//! `<host>@<version>` measurements. Unmeasured hosts or versions always report `unverified`.

use std::sync::OnceLock;

use serde_json::Value;

use crate::core::declaration::{Declaration, Step};

const MEASURED_JSON: &str = include_str!("../data/host-support.json");

struct CapabilityEntry {
    status: String,
    reason: Option<String>,
}

struct HostProfileData {
    host: String,
    version: String,
    known_tools: Vec<String>,
    call_success: CapabilityEntry,
    read_action: CapabilityEntry,
    spawn_action: CapabilityEntry,
    actor: CapabilityEntry,
    human_evidence: CapabilityEntry,
}

impl HostProfileData {
    fn spec(&self) -> String {
        format!("{}@{}", self.host, self.version)
    }

    fn entry_for(&self, kind: EvidenceKind) -> &CapabilityEntry {
        match kind {
            EvidenceKind::CallSuccess => &self.call_success,
            EvidenceKind::ReadAction | EvidenceKind::ReadOrShellAction => &self.read_action,
            EvidenceKind::SpawnAction => &self.spawn_action,
            EvidenceKind::Actor => &self.actor,
            EvidenceKind::HumanEvidence => &self.human_evidence,
        }
    }
}

fn parse_capability(caps: &Value, key: &str) -> Option<CapabilityEntry> {
    let entry = caps.get(key)?;
    let status = entry.get("status")?.as_str()?.to_owned();
    let reason = entry
        .get("reason")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Some(CapabilityEntry { status, reason })
}

fn parse_profiles(json_text: &str) -> Vec<HostProfileData> {
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(json_text) else {
        return Vec::new();
    };
    items
        .into_iter()
        .filter_map(|item| {
            let host = item.get("host")?.as_str()?.to_owned();
            let version = item.get("version")?.as_str()?.to_owned();
            let known_tools = item
                .get("known_tools")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let caps = item.get("capabilities")?;
            Some(HostProfileData {
                host,
                version,
                known_tools,
                call_success: parse_capability(caps, "call_success")?,
                read_action: parse_capability(caps, "read_action")?,
                spawn_action: parse_capability(caps, "spawn_action")?,
                actor: parse_capability(caps, "actor")?,
                human_evidence: parse_capability(caps, "human_evidence")?,
            })
        })
        .collect()
}

fn measured_hosts() -> &'static [HostProfileData] {
    static PROFILES: OnceLock<Vec<HostProfileData>> = OnceLock::new();
    PROFILES.get_or_init(|| parse_profiles(MEASURED_JSON))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EvidenceKind {
    CallSuccess,
    ReadAction,
    ReadOrShellAction,
    SpawnAction,
    Actor,
    HumanEvidence,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Requirements {
    pub kinds: Vec<EvidenceKind>,
    pub tool_name_groups: Vec<Vec<String>>,
}

impl Requirements {
    pub fn any(&self) -> bool {
        !self.kinds.is_empty() || !self.tool_name_groups.is_empty()
    }

    fn require_field(&mut self, field: &str, tool_calls: bool) {
        match field {
            "succeeded" => self.require(EvidenceKind::CallSuccess),
            "role" if tool_calls => self.require(EvidenceKind::SpawnAction),
            _ => {}
        }
    }

    fn require(&mut self, kind: EvidenceKind) {
        if !self.kinds.contains(&kind) {
            self.kinds.push(kind);
        }
    }
}

/// Statically inspect a compiled declaration for host-dependent evidence requirements.
pub fn requirements_of(declaration: &Declaration) -> Requirements {
    let mut req = Requirements::default();
    if declaration.shape().0.contains(&"actor") {
        req.require(EvidenceKind::Actor);
    }
    if declaration.body_reads_user_texts() || declaration.witness_reads_user_texts() {
        req.require(EvidenceKind::HumanEvidence);
    }
    for pipeline in &declaration.pipelines {
        let mut tool_calls = false;
        for step in &pipeline.steps {
            match step {
                Step::Filter(predicates) | Step::AfterLast(predicates) => {
                    for predicate in predicates {
                        req.require_field(&predicate.field, tool_calls);
                    }
                }
                Step::KeyBy(field) | Step::Field(field) | Step::Select(field) => {
                    req.require_field(field, tool_calls);
                }
                Step::ToolUses { names, actions } => {
                    tool_calls = true;
                    if let Some(names) = names {
                        let group: Vec<String> = names
                            .iter()
                            .filter_map(|v| v.as_str().map(str::to_owned))
                            .collect();
                        if !group.is_empty() && !req.tool_name_groups.contains(&group) {
                            req.tool_name_groups.push(group);
                        }
                    }
                    if let Some(actions) = actions {
                        let has_read = actions.iter().any(|a| a == "read");
                        let has_shell = actions.iter().any(|a| a == "shell");
                        if has_read {
                            if has_shell {
                                req.require(EvidenceKind::ReadOrShellAction);
                            } else {
                                req.require(EvidenceKind::ReadAction);
                            }
                        }
                        if actions.iter().any(|a| a == "spawn") {
                            req.require(EvidenceKind::SpawnAction);
                        }
                    }
                }
                Step::AgentType(_) => {
                    req.require(EvidenceKind::Actor);
                }
                _ => {}
            }
        }
    }
    req
}

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Supported,
    Partial(Vec<String>),
    Unsupported(Vec<String>),
    Unverified(String),
}

impl Verdict {
    pub fn format(&self) -> String {
        match self {
            Self::Supported => "supported".to_owned(),
            Self::Partial(reasons) => format!("partial ({})", reasons.join("; ")),
            Self::Unsupported(reasons) => format!("unsupported ({})", reasons.join("; ")),
            Self::Unverified(spec) => format!("unverified (no measurement for {spec})"),
        }
    }
}

/// Look up an exact `<host>@<version>` in the measured table. Host names without an exact
/// measured version are never guessed and return `None`.
fn lookup_measured(spec: &str) -> Option<&'static HostProfileData> {
    let (host, version) = spec.split_once('@')?;
    let host_norm = host.trim().to_ascii_lowercase();
    let version_norm = version.trim();
    measured_hosts()
        .iter()
        .find(|profile| profile.host == host_norm && profile.version == version_norm)
}

pub fn evaluate(req: &Requirements, spec: &str) -> Verdict {
    let Some(profile) = lookup_measured(spec) else {
        return Verdict::Unverified(spec.to_owned());
    };
    let mut unsupported = Vec::new();
    let mut partial = Vec::new();
    for kind in &req.kinds {
        let entry = profile.entry_for(*kind);
        match entry.status.as_str() {
            "supported" => {}
            "partial" => partial.push(
                entry
                    .reason
                    .clone()
                    .unwrap_or_else(|| "partially supplied".to_owned()),
            ),
            _ => {
                let reason = entry
                    .reason
                    .clone()
                    .unwrap_or_else(|| "not supplied".to_owned());
                if *kind == EvidenceKind::ReadOrShellAction {
                    partial.push(format!("{reason}; shell fallback available"));
                } else {
                    unsupported.push(reason);
                }
            }
        }
    }
    for group in &req.tool_name_groups {
        let matched = group
            .iter()
            .filter(|name| profile.known_tools.iter().any(|known| known == *name))
            .count();
        if matched == 0 {
            unsupported.push(format!("tool names not supplied: {}", group.join(", ")));
        } else if matched < group.len() {
            let missing: Vec<&str> = group
                .iter()
                .filter(|name| !profile.known_tools.iter().any(|known| known == *name))
                .map(String::as_str)
                .collect();
            partial.push(format!(
                "some tool names not supplied: {}",
                missing.join(", ")
            ));
        }
    }
    if !unsupported.is_empty() {
        unsupported.extend(partial);
        Verdict::Unsupported(unsupported)
    } else if !partial.is_empty() {
        Verdict::Partial(partial)
    } else {
        Verdict::Supported
    }
}

/// Render the host-support summary line for one session-surface declaration.
pub fn format_hosts_line(declaration: &Declaration, specs: &[String]) -> Option<String> {
    let req = requirements_of(declaration);
    if specs.is_empty() && !req.any() {
        return None;
    }
    let targets: Vec<String> = if specs.is_empty() {
        measured_hosts().iter().map(HostProfileData::spec).collect()
    } else {
        specs.to_vec()
    };
    let parts: Vec<String> = targets
        .iter()
        .map(|spec| format!("{spec}: {}", evaluate(&req, spec).format()))
        .collect();
    Some(format!("    hosts: {}", parts.join(" · ")))
}
