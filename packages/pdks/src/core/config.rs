use regress::Regex;
use serde_json::{Map, Value};

use super::declaration::{Declaration, compile_declaration};
use super::protected_paths::normalize_protected_paths;
use super::surface;
use super::validation::{is_non_empty_string, js_trim, reject_unknown_keys};

pub const DEFAULT_TELEMETRY_LOG_PATH: &str = ".polydeukes/roi.log";

pub const DISCIPLINE_LISTS: [&str; 2] = ["disciplines", "sessionDisciplines"];

const LAYER_LISTS: &str = "a config layer carries only disciplines, sessionDisciplines";

const TOP_LEVEL_KEYS: [&str; 9] = [
    "delegation",
    "$schema",
    "protectedPaths",
    "adapters",
    "memory",
    "telemetry",
    "disciplines",
    "sessionDisciplines",
    "witness",
];

/// The absence of this declaration keeps all disciplines in the protected root.
pub enum Delegation {
    Review(String),
    Open(String),
}

impl Delegation {
    pub fn path(&self) -> &str {
        match self {
            Self::Review(path) | Self::Open(path) => path,
        }
    }
}

fn validate_delegation(value: &Value) -> Result<Delegation, String> {
    let fields = value.as_object().ok_or("delegation must be an object")?;
    reject_unknown_keys(fields, &["mode", "path"], "delegation")?;
    let path = fields
        .get("path")
        .and_then(Value::as_str)
        .ok_or("delegation.path must be a string")?;
    if js_trim(path) != path
        || path.contains(['\\', ':'])
        || path.chars().any(char::is_control)
        || path
            .split('/')
            .any(|part| matches!(part, "" | "." | ".." | ".git"))
    {
        return Err("delegation.path must name a project-relative file without empty, dot or .git components".into());
    }
    match fields.get("mode").and_then(Value::as_str) {
        Some("review") => Ok(Delegation::Review(path.to_owned())),
        Some("open") => Ok(Delegation::Open(path.to_owned())),
        _ => Err("delegation.mode must be 'review' or 'open'".into()),
    }
}

pub struct Witness {
    pub token: String,
    pub ttl_minutes: f64,
}

/// An entry's own rung: `Advise` records a break without stopping it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Advise,
    Block,
}

/// One judged discipline entry with its declaration compiled.
#[derive(Clone)]
pub struct Entry {
    pub id: String,
    pub why: Option<String>,
    pub level: Level,
    pub declaration: Declaration,
}

/// Which observation a judgment is: one call of a live session, or a finished change set.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Session,
    ChangeSet,
}

/// A validated config. `memory` and `adapters` are checked and not kept: this judge reads
/// neither. The session's entries are the compiled `disciplines` then `sessionDisciplines`; the
/// change-set surface's are the compiled `disciplines`.
pub struct Config {
    pub delegation: Option<Delegation>,
    pub protected_paths: Vec<String>,
    pub log_path: String,
    pub witness: Option<Witness>,
    /// The ids of the `draft: true` entries.
    pub drafts: Vec<String>,
    /// How many judged entries the compiled `disciplines` list holds.
    pub shared_count: usize,
    /// The input with every entry as a declaration in the list that judges it. `delegation` is
    /// left out: the lists already hold the delegated entries, and a loader given both would
    /// read them twice.
    pub ir: Value,
    session_entries: Vec<Entry>,
    change_set_entries: Vec<Entry>,
}

impl Config {
    /// The entries a surface judges, in config order.
    pub fn entries(&self, surface: Surface) -> &[Entry] {
        match surface {
            Surface::Session => &self.session_entries,
            Surface::ChangeSet => &self.change_set_entries,
        }
    }
}

/// The labels the judging chain's own registrations write rows under.
const RESERVED_LABELS: [&str; 6] = [
    "self-mod",
    "shell-mod",
    "transcript-mod",
    "covenant-check",
    "shell-unjudgeable",
    "baseline",
];

/// One problem as its own text; several as a count and one indented line each.
fn list_problems(problems: &[String]) -> String {
    match problems {
        [only] => only.clone(),
        _ => format!(
            "{} problems\n{}",
            problems.len(),
            problems
                .iter()
                .map(|problem| format!("  - {problem}"))
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

pub fn define_config(config: &Value) -> Result<Config, String> {
    let Some(config) = config.as_object() else {
        return Err("config must be a plain object".to_string());
    };
    reject_unknown_keys(config, &TOP_LEVEL_KEYS, "config")?;
    if config
        .get("$schema")
        .is_some_and(|schema| !schema.is_string())
    {
        return Err("$schema must be a string".to_string());
    }

    let protected_paths = match config.get("protectedPaths") {
        Some(value) => validate_protected_paths(value)?,
        None => Vec::new(),
    };
    if let Some(adapters) = config.get("adapters") {
        validate_adapters(adapters)?;
    }
    if let Some(memory) = config.get("memory") {
        validate_memory(memory)?;
    }
    let mut compiled = Compiled::default();
    for list in DISCIPLINE_LISTS {
        if let Some(value) = config.get(list) {
            validate_entries(value, list, &mut compiled)?;
        }
    }
    let log_path = match config.get("telemetry") {
        Some(value) => validate_telemetry(value)?,
        None => None,
    };
    let witness = match config.get("witness") {
        Some(value) => Some(validate_witness(value)?),
        None => None,
    };

    if !compiled.problems.is_empty() {
        return Err(list_problems(&compiled.problems));
    }
    let delegation = config
        .get("delegation")
        .map(validate_delegation)
        .transpose()?;
    if matches!(delegation, Some(Delegation::Review(_)))
        && compiled
            .seen_ids
            .iter()
            .any(|id| id == super::review::LABEL)
    {
        return Err(format!(
            "{} is reserved in review mode",
            super::review::LABEL
        ));
    }
    let mut ir = config.clone();
    ir.shift_remove("delegation");
    for (list, entries) in DISCIPLINE_LISTS
        .into_iter()
        .zip([compiled.shared_ir, compiled.session_ir])
    {
        if !entries.is_empty() || ir.contains_key(list) {
            ir.insert(list.to_string(), Value::Array(entries));
        }
    }
    let mut session_entries = compiled.shared.clone();
    session_entries.extend(compiled.session);
    Ok(Config {
        delegation,
        protected_paths,
        log_path: log_path.unwrap_or_else(|| DEFAULT_TELEMETRY_LOG_PATH.to_string()),
        witness,
        drafts: compiled.drafts,
        shared_count: compiled.shared.len(),
        ir: Value::Object(ir),
        session_entries,
        change_set_entries: compiled.shared,
    })
}

/// A second discipline file: its two lists only, as given and only those present.
pub fn define_config_layer(layer: &Value) -> Result<Map<String, Value>, String> {
    let Some(layer) = layer.as_object() else {
        return Err(format!(
            "config layer must be a plain object: {LAYER_LISTS}"
        ));
    };
    for key in layer.keys() {
        if key != "$schema" && !DISCIPLINE_LISTS.contains(&key.as_str()) {
            return Err(format!(
                "unknown key '{key}' in config layer: {LAYER_LISTS}"
            ));
        }
    }
    if layer
        .get("$schema")
        .is_some_and(|schema| !schema.is_string())
    {
        return Err("$schema must be a string".to_string());
    }
    // The layer's own entries are checked here so a fault in one is reported against the layer
    // file, not against the merged config.
    let mut lists = Map::new();
    let mut compiled = Compiled::default();
    for list in DISCIPLINE_LISTS {
        if let Some(entries) = layer.get(list) {
            validate_entries(entries, list, &mut compiled)?;
            lists.insert(list.to_string(), entries.clone());
        }
    }
    if !compiled.problems.is_empty() {
        return Err(list_problems(&compiled.problems));
    }
    Ok(lists)
}

fn validate_array<'a>(entries: &'a Value, list: &str) -> Result<&'a Vec<Value>, String> {
    entries
        .as_array()
        .ok_or_else(|| format!("{list} must be an array"))
}

/// What both discipline lists compile into, in config order.
#[derive(Default)]
struct Compiled {
    seen_ids: Vec<String>,
    problems: Vec<String>,
    drafts: Vec<String>,
    shared: Vec<Entry>,
    session: Vec<Entry>,
    shared_ir: Vec<Value>,
    session_ir: Vec<Value>,
}

/// Validate one discipline list and compile its judged entries. An entry that does not lower or
/// compile is a problem collected for the one invalid-config message; a malformed entry head
/// stops the load.
fn validate_entries(value: &Value, list: &str, compiled: &mut Compiled) -> Result<(), String> {
    for (index, entry) in validate_array(value, list)?.iter().enumerate() {
        let Some(entry) = entry.as_object() else {
            return Err(format!("{list}[{index}] must be an object"));
        };
        let Some(id) = entry
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
        else {
            return Err(format!("{list}[{index}].id must be a non-empty string"));
        };
        let location = format!("{list}[{index}] ('{id}')");
        if compiled.seen_ids.iter().any(|seen| seen == id) {
            return Err(format!("{location} duplicates the id of an earlier entry"));
        }
        if RESERVED_LABELS.contains(&id) {
            return Err(format!("{location} id collides with a meta-covenant label"));
        }
        compiled.seen_ids.push(id.to_string());
        if entry
            .get("locked")
            .is_some_and(|locked| !locked.is_boolean())
        {
            return Err(format!("{location} locked must be true or false"));
        }
        if entry.contains_key("draft") {
            validate_draft(entry, list, &location)?;
            compiled.drafts.push(id.to_string());
            compiled.shared_ir.push(Value::Object(entry.clone()));
            continue;
        }
        let known = [&["id", "why", "enforce", "locked"], &surface::KEYWORDS[..]].concat();
        reject_unknown_keys(entry, &known, &location)?;
        if entry.get("why").is_some_and(|why| !why.is_string()) {
            return Err(format!("{location} why must be a string"));
        }
        let level = match entry.get("enforce").map(Value::as_str) {
            None | Some(Some("advise")) => Level::Advise,
            Some(Some("block")) => Level::Block,
            Some(_) => return Err(format!("{location} enforce must be 'block' or 'advise'")),
        };
        let lowered = match surface::lower(entry, &location) {
            Ok(lowered) => lowered,
            Err(problem) => {
                compiled.problems.push(problem);
                continue;
            }
        };
        let Some(block) = lowered.get("declare").and_then(Value::as_object) else {
            return Err(format!("{location} declare must be an object"));
        };
        let declaration = match compile_declaration(id, block) {
            Ok(declaration) => declaration,
            Err(fault) => {
                compiled.problems.push(fault.to_string());
                continue;
            }
        };
        let destination = match check_placement(&declaration, list, &location) {
            Ok(destination) => destination,
            Err(problem) => {
                compiled.problems.push(problem);
                continue;
            }
        };
        let (judged, ir) = match destination {
            SurfaceList::Disciplines => (&mut compiled.shared, &mut compiled.shared_ir),
            SurfaceList::SessionDisciplines => (&mut compiled.session, &mut compiled.session_ir),
        };
        judged.push(Entry {
            id: id.to_string(),
            why: entry.get("why").and_then(Value::as_str).map(str::to_string),
            level,
            declaration,
        });
        ir.push(Value::Object(lowered));
    }
    Ok(())
}

fn validate_draft(entry: &Map<String, Value>, list: &str, location: &str) -> Result<(), String> {
    if list != "disciplines" {
        return Err(format!("{location} a draft belongs in disciplines"));
    }
    if let Some(key) = entry
        .keys()
        .find(|key| !["id", "why", "locked", "draft"].contains(&key.as_str()))
    {
        return Err(format!(
            "{location} allows only id, why, locked, draft on a draft entry (found '{key}')"
        ));
    }
    if entry.get("draft") != Some(&Value::Bool(true)) {
        return Err(format!("{location} draft must be the literal true"));
    }
    if !entry.get("why").is_some_and(is_non_empty_string) {
        return Err(format!(
            "{location} why must be a non-empty string on a draft entry"
        ));
    }
    Ok(())
}

/// The compiled list an entry is judged from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SurfaceList {
    /// Judged on both surfaces.
    Disciplines,
    /// Judged on the session surface alone.
    SessionDisciplines,
}

/// The list a declaration belongs in follows from the channels it binds.
pub fn classify_surface(declaration: &Declaration) -> Result<SurfaceList, String> {
    let channels = declaration.channels();
    let reads_changes = channels.contains(&"changes");
    let reads_session = channels.iter().any(|channel| *channel != "changes");
    match (reads_changes, reads_session) {
        (true, true) => Err(format!(
            "reads {}: no surface observes both changes and a session channel",
            channels.join(", ")
        )),
        (_, true) => Ok(SurfaceList::SessionDisciplines),
        (_, false) => Ok(SurfaceList::Disciplines),
    }
}

/// `disciplines` takes every declaration and routes it; `sessionDisciplines` takes only the
/// session's own.
fn check_placement(
    declaration: &Declaration,
    list: &str,
    location: &str,
) -> Result<SurfaceList, String> {
    let destination =
        classify_surface(declaration).map_err(|reason| format!("{location} {reason}"))?;
    if destination == SurfaceList::Disciplines && list == "sessionDisciplines" {
        let channels = declaration.channels();
        let reads = if channels.is_empty() {
            "no evidence channel".to_string()
        } else {
            channels.join(", ")
        };
        return Err(format!(
            "{location} reads {reads}: it belongs in disciplines"
        ));
    }
    Ok(destination)
}

fn validate_protected_paths(value: &Value) -> Result<Vec<String>, String> {
    let entries: Option<Vec<&str>> = value
        .as_array()
        .and_then(|entries| entries.iter().map(Value::as_str).collect());
    let Some(entries) = entries else {
        return Err("protectedPaths must be an array of strings".to_string());
    };
    normalize_protected_paths(&entries)
        .ok_or_else(|| "protectedPaths must not contain an empty string".to_string())
}

fn validate_adapters(value: &Value) -> Result<(), String> {
    let Some(adapters) = value.as_object() else {
        return Err(
            "adapters must be an object map of adapter namespaces — the directory-list \
            form was removed; move directories to protectedPaths"
                .to_string(),
        );
    };
    for (name, namespace) in adapters {
        if !namespace.is_object() {
            return Err(format!("adapters.{name} must be an object"));
        }
    }
    Ok(())
}

fn validate_telemetry(value: &Value) -> Result<Option<String>, String> {
    let Some(telemetry) = value.as_object() else {
        return Err("telemetry must be an object".to_string());
    };
    reject_unknown_keys(telemetry, &["logPath"], "telemetry")?;
    let Some(log_path) = telemetry.get("logPath") else {
        return Ok(None);
    };
    let Some(log_path) = log_path.as_str() else {
        return Err("telemetry.logPath must be a string".to_string());
    };
    if js_trim(log_path).is_empty() {
        return Err("telemetry.logPath must be a non-empty string after trimming".to_string());
    }
    Ok(Some(log_path.to_string()))
}

fn validate_witness(value: &Value) -> Result<Witness, String> {
    let Some(witness) = value.as_object() else {
        return Err("witness must be an object".to_string());
    };
    reject_unknown_keys(witness, &["token", "ttlMinutes"], "witness")?;
    let Some(token) = witness
        .get("token")
        .and_then(Value::as_str)
        .filter(|token| !js_trim(token).is_empty())
    else {
        return Err("witness.token must be a non-empty string after trimming".to_string());
    };
    let Some(ttl_minutes) = witness
        .get("ttlMinutes")
        .and_then(Value::as_f64)
        .filter(|minutes| minutes.is_finite() && *minutes > 0.0)
    else {
        return Err("witness.ttlMinutes must be a finite number greater than 0".to_string());
    };
    Ok(Witness {
        token: token.to_string(),
        ttl_minutes,
    })
}

fn validate_memory(value: &Value) -> Result<(), String> {
    let Some(memory) = value.as_object() else {
        return Err("memory must be an object".to_string());
    };
    reject_unknown_keys(
        memory,
        &[
            "include",
            "exclude",
            "typeMap",
            "ticket",
            "weights",
            "obligations",
            "supersedes",
        ],
        "memory",
    )?;
    let include_ok = memory
        .get("include")
        .and_then(Value::as_array)
        .is_some_and(|globs| !globs.is_empty() && globs.iter().all(is_non_empty_string));
    if !include_ok {
        return Err("memory.include must be a non-empty array of non-empty strings".to_string());
    }
    if let Some(exclude) = memory.get("exclude")
        && !exclude
            .as_array()
            .is_some_and(|globs| globs.iter().all(is_non_empty_string))
    {
        return Err("memory.exclude must be an array of non-empty strings".to_string());
    }
    for name in ["typeMap", "weights"] {
        if let Some(mapping) = memory.get(name) {
            validate_mapping(mapping, name)?;
        }
    }
    if let Some(tickets) = memory.get("ticket") {
        let Some(rules) = tickets.as_array() else {
            return Err("memory.ticket must be an array".to_string());
        };
        for (index, rule) in rules.iter().enumerate() {
            validate_ticket(rule, index)?;
        }
    }
    if let Some(obligations) = memory.get("obligations") {
        let Some(rules) = obligations.as_array() else {
            return Err("memory.obligations must be an array".to_string());
        };
        for (index, rule) in rules.iter().enumerate() {
            validate_obligation(rule, index)?;
        }
    }
    if let Some(supersedes) = memory.get("supersedes") {
        let Some(rules) = supersedes.as_array() else {
            return Err("memory.supersedes must be an array".to_string());
        };
        for (index, rule) in rules.iter().enumerate() {
            validate_supersedes(rule, index)?;
        }
    }
    Ok(())
}

fn validate_mapping(mapping: &Value, name: &str) -> Result<(), String> {
    let Some(mapping) = mapping.as_object() else {
        return Err(format!("memory.{name} must be an object"));
    };
    for (key, item) in mapping {
        let valid = if name == "typeMap" {
            is_non_empty_string(item)
        } else {
            item.as_f64()
                .is_some_and(|weight| weight.is_finite() && weight >= 0.0)
        };
        if !valid {
            return Err(format!("memory.{name}.{key} has an invalid value"));
        }
    }
    Ok(())
}

fn validate_ticket(rule: &Value, index: usize) -> Result<(), String> {
    let location = format!("memory.ticket[{index}]");
    let Some(rule) = rule.as_object() else {
        return Err(format!("{location} must be an object"));
    };
    reject_unknown_keys(rule, &["type", "from", "key", "pattern"], &location)?;
    let from = rule
        .get("from")
        .and_then(Value::as_str)
        .filter(|from| ["title", "frontmatter", "path"].contains(from));
    let Some(from) = from else {
        return Err(format!("{location}.from is invalid"));
    };
    if rule
        .get("type")
        .is_some_and(|kind| !is_non_empty_string(kind))
    {
        return Err(format!("{location}.type is invalid"));
    }
    let key = rule.get("key");
    let key_invalid = if from == "frontmatter" {
        !key.is_some_and(is_non_empty_string)
    } else {
        key.is_some()
    };
    if key_invalid {
        return Err(format!("{location}.key is invalid"));
    }
    if rule.contains_key("pattern") {
        check_pattern(rule, "pattern", &location)?;
    }
    Ok(())
}

fn validate_obligation(rule: &Value, index: usize) -> Result<(), String> {
    let location = format!("memory.obligations[{index}]");
    let Some(rule) = rule.as_object() else {
        return Err(format!("{location} must be an object"));
    };
    let fields: &[&str] = if rule.contains_key("section") {
        &["section"]
    } else {
        &["line", "key"]
    };
    reject_unknown_keys(rule, fields, &location)?;
    for field in fields {
        check_pattern(rule, field, &location)?;
    }
    Ok(())
}

fn validate_supersedes(rule: &Value, index: usize) -> Result<(), String> {
    let location = format!("memory.supersedes[{index}]");
    let Some(rule) = rule.as_object() else {
        return Err(format!("{location} must be an object"));
    };
    reject_unknown_keys(rule, &["line", "key", "direction"], &location)?;
    for field in ["line", "key"] {
        check_pattern(rule, field, &location)?;
    }
    if !["supersedes", "superseded-by"]
        .iter()
        .any(|direction| rule.get("direction").and_then(Value::as_str) == Some(direction))
    {
        return Err(format!("{location}.direction is invalid"));
    }
    Ok(())
}

/// The pattern is JavaScript `RegExp` source, so it compiles with an ECMAScript engine.
fn check_pattern(rule: &Map<String, Value>, field: &str, location: &str) -> Result<(), String> {
    let Some(pattern) = rule.get(field).and_then(Value::as_str) else {
        return Err(format!("{location}.{field} must be a string"));
    };
    match Regex::new(pattern) {
        Ok(_) => Ok(()),
        Err(_) => Err(format!("{location}.{field} is invalid")),
    }
}
