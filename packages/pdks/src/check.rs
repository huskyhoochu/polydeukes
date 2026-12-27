//! `pdks covenant check` — judge one observation of the repository from the input IR.
//!
//! The stages run in this order: settle the telemetry path and load the config, read the
//! input, refuse a shape the judge cannot read, compare the protected state against the
//! last baseline (session input only), judge every tool call, re-establish the baseline.
//! A stage that cannot proceed fails closed with one `blocked` row unless the destination conflicts with config.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use serde_json::{Map, Value};

use crate::baseline;
use crate::core::config::{Config, DEFAULT_TELEMETRY_LOG_PATH, Entry, Surface, Witness};
use crate::core::config::{Delegation, define_config};
use crate::core::declaration::Binding;
use crate::core::exit_codes::Exit;
use crate::core::protocol::{Input, ToolCall, parse_input};
use crate::core::review::{self, Weakening};
use crate::core::telemetry::{self, Event, iso_utc};
use crate::core::transcript::{UserMessage, user_messages};
use crate::covenant::discipline::{
    self, Supply, relativize_for_scope, shell_unjudgeable_registration,
};
use crate::covenant::dispatch::{Context, Registration, dispatch};
use crate::covenant::extract::normalize;
use crate::covenant::mention::mentions_path;
use crate::covenant::run_covenant::{Attendance, Enforce, Verdict};
use crate::covenant::ttl_witness::{TtlSpec, Valve, witness_expired_at};
use crate::covenant::{self_mod, shell_mod, transcript_mod};
use crate::diff::{self, STAGED_DELETE, STAGED_WRITE};
use crate::generated;
use crate::load_config::{self, Broken, LayerSource, discover_config_path};

pub(crate) const TELEMETRY_ENV: &str = "POLYDEUKES_TELEMETRY_PATH";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Ir,
    InputFailure,
    Diff,
}

pub struct CheckSpec<'a> {
    pub root: &'a Path,
    pub mode: Mode,
    pub stdin: &'a str,
    pub enforce: Enforce,
    pub attendance: Attendance,
    pub config_layer: Option<&'a str>,
    pub telemetry_path: Option<&'a Path>,
}

struct Sources {
    policy: LayerSource,
    layer: Option<LayerSource>,
}

impl Sources {
    fn load(
        &self,
        root: &Path,
        post: Option<&str>,
    ) -> Result<load_config::Loaded, load_config::Fault> {
        load_config::load(
            root,
            &self.policy.source,
            &self.policy.path,
            self.layer.as_ref(),
            post,
        )
    }
}

struct LoadFailure {
    error: String,
    declared: Option<String>,
    repair: Option<(Sources, Broken)>,
}

struct Settled {
    telemetry_path: PathBuf,
    config: Config,
    files: Sources,
    delegated: Option<LayerSource>,
}

struct Tools {
    mutating: Vec<String>,
    shell: Vec<String>,
    command_args: Vec<String>,
}

struct Session {
    evidence_path: Option<String>,
    user_messages: Vec<UserMessage>,
    user_message_count: usize,
    sidecar: Option<String>,
    /// The session flattened for a `transcript` binding.
    snapshot: Value,
}

fn fail_closed(telemetry_path: &Path, reason: &str, suffix: &str, exit: Exit) -> Exit {
    eprintln!("covenant check failed closed: {reason}{suffix}");
    telemetry::append(telemetry_path, Event::Blocked, "covenant-check", "-");
    exit
}

/// `path.resolve` against the root: an absolute argument replaces the root, then `.`, `..` and
/// repeated separators are folded lexically, without touching the filesystem.
pub(crate) fn resolve_from(root: &Path, argument: &str) -> PathBuf {
    let mut resolved = PathBuf::new();
    for component in root.join(argument).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                resolved.pop();
            }
            other => resolved.push(other),
        }
    }
    resolved
}

/// Flag, then a non-empty environment variable, then the config's `logPath` against the root.
fn telemetry_path(spec: &CheckSpec, log_path: &str) -> PathBuf {
    spec.telemetry_path
        .map_or_else(|| configured_log(spec.root, log_path), Path::to_path_buf)
}

pub(crate) fn configured_log(root: &Path, log_path: &str) -> PathBuf {
    env::var_os(TELEMETRY_ENV)
        .filter(|path| !path.is_empty())
        .map_or_else(|| resolve_from(root, log_path), PathBuf::from)
}

// Resolve links before subsequent ".." components, including links to a file
// that append would create. canonicalize alone requires the final file to exist.
pub(crate) fn destination(
    path: &Path,
    links: &mut usize,
    parents: &mut Vec<PathBuf>,
) -> Option<PathBuf> {
    let mut resolved = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                // create_dir_all can create this directory even though ".." leaves it.
                parents.push(resolved.clone());
                resolved.pop();
            }
            Component::Normal(name) => {
                resolved.push(name);
                match fs::symlink_metadata(&resolved) {
                    Ok(meta) if meta.is_symlink() => {
                        *links = links.checked_sub(1)?;
                        let target = fs::read_link(&resolved).ok()?;
                        resolved.pop();
                        resolved = destination(&resolved.join(target), links, parents)?;
                    }
                    Ok(_) => {}
                    Err(error) if error.kind() == ErrorKind::NotFound => {}
                    Err(_) => return None,
                }
            }
            other => resolved.push(other),
        }
    }
    Some(resolved)
}

/// Whether two existing paths reach one file, by a hard link or by another spelling of its name.
pub(crate) fn same_file(left: &Path, right: &Path) -> bool {
    #[cfg(unix)]
    if let (Ok(a), Ok(b)) = (fs::metadata(left), fs::metadata(right)) {
        use std::os::unix::fs::MetadataExt;
        return (a.dev(), a.ino()) == (b.dev(), b.ino());
    }
    // Letter case and short names give one Windows file several paths.
    #[cfg(windows)]
    if let (Ok(a), Ok(b)) = (fs::canonicalize(left), fs::canonicalize(right)) {
        return a == b;
    }
    false
}

fn conflicts(spec: &CheckSpec, log: &Path, delegates: &[&str]) -> bool {
    let mut parents = Vec::new();
    let Some(log) = destination(&spec.root.join(log), &mut 40, &mut parents) else {
        return true;
    };
    let inputs = load_config::CONFIG_FILENAMES
        .into_iter()
        .chain(spec.config_layer)
        .chain(delegates.iter().copied());
    for name in inputs {
        let Some(file) = destination(&resolve_from(spec.root, name), &mut 40, &mut Vec::new())
        else {
            return true;
        };
        // An invalid declaration can name an existing directory, even the root.
        // Logging below it does not create or overwrite the declared path.
        if log == file
            || (!file.is_dir()
                && (log.starts_with(&file)
                    || parents.iter().any(|parent| parent.starts_with(&file))))
            || (!log.is_dir() && file.starts_with(&log))
            || same_file(&log, &file)
        {
            return true;
        }
    }
    false
}

fn unsafe_log() -> Exit {
    eprintln!(
        "covenant check failed closed: cannot separate telemetry path from configuration files — choose a distinct log file"
    );
    Exit::Blocked
}

fn settle_config(spec: &CheckSpec) -> Result<Settled, Box<LoadFailure>> {
    let failure = |error: String| {
        Box::new(LoadFailure {
            error,
            declared: None,
            repair: None,
        })
    };
    let path = discover_config_path(spec.root).map_err(failure)?;
    let read = |file: &Path| {
        fs::read(file)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .map_err(|error| error.to_string())
    };
    let source = read(&spec.root.join(&path)).map_err(failure)?;
    let policy_failure = |error| {
        let mut failed = failure(error);
        failed.declared = load_config::declared_path(&source, &path);
        failed
    };
    let layer = spec
        .config_layer
        .map(|argument| {
            let file = resolve_from(spec.root, argument);
            read(&file)
                .map_err(policy_failure)
                .map(|source| LayerSource {
                    source,
                    path: file.to_string_lossy().into_owned(),
                })
        })
        .transpose()?;
    let files = Sources {
        policy: LayerSource { source, path },
        layer,
    };
    match files.load(spec.root, None) {
        Ok(loaded) => Ok(Settled {
            telemetry_path: telemetry_path(spec, &loaded.config.log_path),
            config: loaded.config,
            delegated: loaded.delegated,
            files,
        }),
        Err(fault) => {
            let mut failed = failure(fault.message);
            failed.declared = load_config::declared_path(&files.policy.source, &files.policy.path);
            failed.repair = fault.broken.map(|broken| (files, broken));
            Err(failed)
        }
    }
}

fn read_input(spec: &CheckSpec, patch: Option<&mut diff::Patch>) -> Result<Input, String> {
    match spec.mode {
        Mode::Ir => parse_input(spec.stdin),
        Mode::InputFailure => {
            let failure: Value = serde_json::from_str(spec.stdin)
                .map_err(|error| format!("input failure is not JSON: {error}"))?;
            match failure
                .get("reason")
                .and_then(Value::as_str)
                .filter(|reason| !reason.is_empty())
            {
                Some(reason) => Err(reason.to_string()),
                None => Err("input failure reason must be a non-empty string".to_string()),
            }
        }
        Mode::Diff => diff::translate(spec.stdin, patch),
    }
}

fn string_list(object: &serde_json::Map<String, Value>, key: &str) -> Result<Vec<String>, String> {
    let Some(names) = object.get(key).and_then(Value::as_array) else {
        return Err(format!("input carries no tools.{key} array"));
    };
    names
        .iter()
        .map(|name| name.as_str().map(str::to_string))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| format!("input carries a non-string name in tools.{key}"))
}

/// Refuse a roster or session this runner cannot judge. A shape it cannot read is a block,
/// never a default: folding a missing list into `[]` would judge an input nobody wrote.
fn assert_judgeable_shape(
    input: &Input,
    attendance: Attendance,
) -> Result<(Option<Tools>, Option<Session>), String> {
    if input.has_world {
        return Err("input carries a world key: the world axis is the runner’s".to_string());
    }
    let tools = match &input.tools {
        None => None,
        Some(value) => {
            let Some(object) = value.as_object() else {
                return Err("input carries a tools key that is not an object".to_string());
            };
            let mutating = string_list(object, "mutating")?;
            let shell = string_list(object, "shell")?;
            let command_args = string_list(object, "commandArgs")?;
            for (key, names) in [
                ("mutating", &mutating),
                ("shell", &shell),
                ("commandArgs", &command_args),
            ] {
                if !names.is_empty() && names.iter().all(String::is_empty) {
                    return Err(format!(
                        "input carries a tools.{key} roster with only empty names"
                    ));
                }
            }
            // Every routed call would land unjudgeable, which no posture softens.
            if !shell.is_empty() && command_args.is_empty() {
                return Err(
                    "input carries tools.shell without a tools.commandArgs key to read".to_string(),
                );
            }
            Some(Tools {
                mutating,
                shell,
                command_args,
            })
        }
    };
    let session = match &input.session {
        None => None,
        Some(value) => {
            let Some(object) = value.as_object() else {
                return Err("input carries a session key that is not an object".to_string());
            };
            let mut lists = Vec::new();
            for key in ["userMessages", "toolCalls"] {
                let Some(list) = object.get(key).and_then(Value::as_array) else {
                    return Err(format!("input carries no session.{key} array"));
                };
                lists.push(list);
            }
            let evidence_path = match object.get("evidencePath") {
                None => None,
                Some(Value::String(path)) => Some(path.clone()),
                Some(_) => {
                    return Err(
                        "input carries a session.evidencePath that is not a string".to_string()
                    );
                }
            };
            let mut sidecar = None;
            match object.get("channels") {
                None => {}
                Some(Value::Object(channels)) => match channels.get("sidecar") {
                    None => {}
                    Some(Value::String(text)) => sidecar = Some(text.clone()),
                    Some(_) => {
                        return Err(
                            "input carries a session.channels.sidecar that is not text".to_string()
                        );
                    }
                },
                Some(_) => {
                    return Err(
                        "input carries a session.channels that is not an object".to_string()
                    );
                }
            }
            let messages = lists.first().copied().map_or(&[][..], Vec::as_slice);
            let calls = lists.get(1).copied().map_or(&[][..], Vec::as_slice);
            let snapshot_messages = match attendance {
                Attendance::Attended => messages,
                Attendance::Unattended => &[],
            };
            Some(Session {
                evidence_path,
                user_messages: user_messages(messages),
                user_message_count: messages.len(),
                sidecar,
                snapshot: session_snapshot(snapshot_messages, calls),
            })
        }
    };
    Ok((tools, session))
}

/// The session as plain data for a declaration: each observation carries its ordinal in its
/// own list, and the clock is the moment the snapshot is taken.
fn session_snapshot(messages: &[Value], calls: &[Value]) -> Value {
    let turns: Vec<Value> = messages
        .iter()
        .enumerate()
        .filter_map(|(index, message)| {
            let mut turn = Map::new();
            turn.insert("index".to_string(), Value::from(index));
            turn.insert("text".to_string(), message.get("text")?.clone());
            if let Some(stamp) = message.get("timestampMs").filter(|stamp| stamp.is_number()) {
                turn.insert("timestampMs".to_string(), normalize(stamp.clone()));
            }
            Some(Value::Object(turn))
        })
        .collect();
    let tool_calls: Vec<Value> = calls
        .iter()
        .enumerate()
        .filter_map(|(index, call)| {
            let mut entry = Map::new();
            entry.insert("index".to_string(), Value::from(index));
            entry.insert("name".to_string(), call.get("name")?.clone());
            let args = call.get("args").filter(|args| !args.is_null());
            entry.insert(
                "args".to_string(),
                args.map_or_else(|| Value::Object(Map::new()), Clone::clone),
            );
            if let Some(succeeded) = call.get("succeeded").filter(|flag| flag.is_boolean()) {
                entry.insert("succeeded".to_string(), succeeded.clone());
            }
            for key in ["action", "command", "paths", "role"] {
                let Some(value) = call.get(key) else {
                    continue;
                };
                let valid = if key == "paths" {
                    value
                        .as_array()
                        .is_some_and(|items| items.iter().all(Value::is_string))
                } else {
                    value.is_string()
                };
                if valid {
                    entry.insert(key.to_string(), value.clone());
                }
            }
            Some(Value::Object(entry))
        })
        .collect();
    let mut snapshot = Map::new();
    snapshot.insert("observedAtMs".to_string(), Value::from(telemetry::now_ms()));
    snapshot.insert("userMessages".to_string(), Value::Array(turns));
    snapshot.insert("toolCalls".to_string(), Value::Array(tool_calls));
    Value::Object(snapshot)
}

/// The working-tree text of every `file` source the entries bind. A path the tree holds but
/// cannot give as text (absent, a directory, or bytes carrying a NUL) is left out.
fn read_file_sources(root: &Path, entries: &[Entry]) -> Result<HashMap<String, String>, String> {
    let mut files = HashMap::new();
    let mut read: Vec<&str> = Vec::new();
    for entry in entries {
        for (_, binding) in &entry.declaration.sources {
            let Binding::File(path) = binding else {
                continue;
            };
            if read.contains(&path.as_str()) {
                continue;
            }
            read.push(path);
            match fs::read(root.join(path)) {
                Ok(bytes) if !bytes.contains(&0) => {
                    files.insert(path.clone(), String::from_utf8_lossy(&bytes).into_owned());
                }
                Ok(_) => {}
                Err(error)
                    if matches!(
                        error.kind(),
                        ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::IsADirectory
                    ) => {}
                Err(error) => return Err(format!("cannot read {path}: {error}")),
            }
        }
    }
    Ok(files)
}

/// The environment's `HOME` when set, even empty, since that is what the judged shell expands
/// `~` from; otherwise the passwd entry bash falls back to.
fn home_dir() -> Option<String> {
    env::var_os("HOME")
        .map(PathBuf::from)
        .or_else(env::home_dir)
        .map(|home| home.to_string_lossy().into_owned())
}

fn witness_state_line(
    config_path: &str,
    witness: Option<&Witness>,
    ttl: Option<&TtlSpec>,
    messages: &[UserMessage],
) -> String {
    let (Some(witness), Some(ttl)) = (witness, ttl) else {
        return format!(
            "no witness is configured; a person can add witness: {{ token, ttlMinutes }} to {config_path}, or make this change themselves"
        );
    };
    let open = format!(
        "a person can open this for {} minutes by sending the witness token alone on the first line of a message",
        witness.ttl_minutes
    );
    match witness_expired_at(ttl, messages) {
        Some(expired_at) => format!(
            "{open}; the last witness expired at {}",
            iso_utc(expired_at)
        ),
        None => open,
    }
}

/// The tool names a change set's file changes carry.
pub(crate) fn staged_roster() -> Vec<String> {
    vec![STAGED_WRITE.to_string(), STAGED_DELETE.to_string()]
}

/// An empty list is an axis the host does not have, so it registers nothing. The order is the
/// order of the rows one call leaves.
pub(crate) fn assemble(
    root: &Path,
    config: &Config,
    entries: &[Entry],
    mutating: &[String],
    shell_tools: &[String],
    evidence_path: Option<&str>,
) -> Vec<Registration> {
    let mut registrations: Vec<Registration> = Vec::new();
    if !mutating.is_empty() {
        registrations.push(self_mod::registration(
            config.protected_paths.clone(),
            mutating.to_vec(),
        ));
    }
    if !shell_tools.is_empty() {
        registrations.push(shell_mod::registration(config.protected_paths.clone()));
    }
    if let Some(path) = evidence_path {
        let root = root.to_string_lossy();
        registrations.extend(transcript_mod::registration(
            path,
            &root,
            home_dir().as_deref(),
            mutating,
        ));
    }
    registrations.extend(discipline::registrations(entries));
    registrations.push(shell_unjudgeable_registration());
    registrations
}

/// The input mode is the surface: a diff is a finished change set, anything else is one call
/// the caller observed.
fn surface_of(mode: Mode) -> Surface {
    if mode == Mode::Diff {
        Surface::ChangeSet
    } else {
        Surface::Session
    }
}

/// The path of every file change in the input, in input order, as the input spells it.
fn changed_paths(input: &Input) -> Value {
    Value::Array(
        input
            .tool_calls
            .iter()
            .filter_map(|call| call.file_change.as_ref()?.get("path")?.as_str())
            .map(|path| Value::String(path.to_string()))
            .collect(),
    )
}

/// Judge every tool call as its own unit, so telemetry stays at one row per call.
fn judge_input(
    spec: &CheckSpec,
    settled: &Settled,
    input: &Input,
    tools: Option<&Tools>,
    session: Option<&Session>,
    changes_to_review: &[Weakening],
) -> Exit {
    let Settled {
        telemetry_path,
        config,
        files,
        ..
    } = settled;
    let config_path = &files.policy.path;
    // One valve for every registration: a witness is a session-wide permission a human
    // granted. It needs an attended session, since the valve reads human messages.
    let attended = session.filter(|_| spec.attendance == Attendance::Attended);
    let ttl = match (attended, &config.witness) {
        (Some(_), Some(witness)) => {
            match TtlSpec::new(&witness.token, witness.ttl_minutes * 60_000.0) {
                Ok(ttl) => Some(ttl),
                Err(error) => return fail_closed(telemetry_path, &error, "", Exit::Blocked),
            }
        }
        _ => None,
    };
    let messages: &[UserMessage] = session.map_or(&[], |session| &session.user_messages);
    let valve = attended.map(|_| Valve {
        ttl: ttl.as_ref(),
        messages,
    });

    let mutating = tools.map_or_else(staged_roster, |tools| tools.mutating.clone());
    let no_names: &[String] = &[];
    let (shell_tools, command_args) = tools.map_or((no_names, no_names), |tools| {
        (tools.shell.as_slice(), tools.command_args.as_slice())
    });
    let evidence_path = session.and_then(|session| session.evidence_path.as_deref());
    let surface = surface_of(spec.mode);
    let entries = config.entries(surface);
    let registrations = assemble(
        spec.root,
        config,
        entries,
        &mutating,
        shell_tools,
        evidence_path,
    );
    let files = match read_file_sources(spec.root, entries) {
        Ok(files) => files,
        Err(error) => return fail_closed(telemetry_path, &error, "", Exit::Blocked),
    };
    let changes = changed_paths(input);
    let supply = Supply {
        root: spec.root,
        actor: input.actor.as_ref(),
        files: &files,
        sidecar: session.and_then(|session| session.sidecar.as_deref()),
        snapshot: session.map(|session| &session.snapshot),
        surface,
        changes: &changes,
    };

    let context = Context {
        delegated_path: settled.delegated.as_ref().map(|file| file.path.as_str()),
        enforce: spec.enforce,
        attendance: spec.attendance,
        valve: valve.as_ref(),
        telemetry_path,
        shell_tools,
        command_args,
        supply: &supply,
    };
    let mut blocked = false;
    let mut valve_refused_a_block = false;
    let mut advised_count = 0;
    for call in &input.tool_calls {
        let verdicts = dispatch(call, &registrations, &context);
        blocked |= verdicts.iter().any(Verdict::is_blocked);
        valve_refused_a_block |= verdicts.iter().any(|verdict| verdict.valve_refused);
        advised_count += verdicts
            .iter()
            .filter(|verdict| verdict.event == Event::Advised)
            .count();
        // A call no registration routed leaves no row of its own, so the runner writes its pass.
        let subject = pass_subject(call, &context);
        if !changes_to_review.is_empty()
            && call.file_change.is_some()
            && Some(subject) == context.delegated_path
        {
            record_review(telemetry_path, subject, changes_to_review);
        } else if verdicts.is_empty() {
            telemetry::append(telemetry_path, Event::Passed, "covenant-check", subject);
        }
    }

    // The token itself is never written: stderr reaches the agent the valve defends against.
    // A session with no human message is a host whose message evidence is not arriving, so
    // no token typed now would reach the valve and the line would mislead.
    if valve_refused_a_block && session.is_some_and(|session| session.user_message_count > 0) {
        eprintln!(
            "{}",
            witness_state_line(config_path, config.witness.as_ref(), ttl.as_ref(), messages)
        );
    }
    if advised_count > 0 {
        let outcome = if blocked {
            "blocked by another verdict"
        } else {
            "not blocked"
        };
        eprintln!("covenant advisory: {advised_count} verdict(s) recorded as advised, {outcome}");
    }
    if blocked { Exit::Blocked } else { Exit::Uphold }
}

fn record_review(log: &Path, subject: &str, changes: &[Weakening]) {
    let detail = Value::Array(
        changes
            .iter()
            .map(|change| serde_json::json!({"id": change.id, "kind": change.kind.as_str()}))
            .collect(),
    )
    .to_string();
    telemetry::append_witnesses(log, Event::Advised, review::LABEL, subject, &detail);
    eprintln!("{} {subject} {detail}", review::LABEL);
}

fn pass_subject<'a>(call: &'a ToolCall, context: &Context<'a>) -> &'a str {
    // Some adapters supply only fileChange. Both forms must identify the same file.
    if let Some(path) = context.delegated_path
        && let Some(raw) = call
            .file_change
            .as_ref()
            .and_then(|change| change.get("path"))
            .and_then(Value::as_str)
        && relativize_for_scope(raw, context.supply.root).as_deref() == Some(path)
    {
        return path;
    }
    call.args
        .as_ref()
        .and_then(|args| args.get("file_path"))
        .and_then(Value::as_str)
        .unwrap_or("-")
}

/// Both preflight and recovery require the full replacement of the observed file.
fn replacement<'a>(change: &'a Value, file: &LayerSource, root: &Path) -> Option<&'a str> {
    if change.get("kind")?.as_str()? != "modify"
        || relativize_for_scope(change.get("path")?.as_str()?, root)? != file.path
        || change.get("pre")?.as_str()? != file.source
    {
        return None;
    }
    change.get("post")?.as_str()
}

/// Session edits are checked against the policy on disk, before dispatch can
/// consult a witness or record a pass for any part of the call.
fn validate_edits(
    spec: &CheckSpec,
    settled: &Settled,
    input: &Input,
    tools: Option<&Tools>,
) -> Result<Vec<Weakening>, String> {
    let Some(file) = &settled.delegated else {
        return Ok(Vec::new());
    };
    let mut post = None;
    let mut protected = false;
    for call in &input.tool_calls {
        if let Some(change) = &call.file_change
            && let Some(raw) = change.get("path").and_then(Value::as_str)
        {
            if let Some(path) = relativize_for_scope(raw, spec.root)
                && Path::new(&file.path).starts_with(&path)
            {
                if post.is_some() {
                    return Err(format!(
                        "multiple edits of {} require a single result",
                        file.path
                    ));
                }
                post = Some(replacement(change, file, spec.root).ok_or_else(|| {
                    format!(
                        "{} requires a complete edit from its current contents",
                        file.path
                    )
                })?);
            }
        } else if tools.is_some_and(|tools| tools.mutating.contains(&call.name))
            && call
                .args
                .as_ref()
                .is_some_and(|args| mentions_path(args, &file.path))
        {
            return Err(format!("{} requires file-change evidence", file.path));
        }
        if call.file_change.is_some()
            || tools.is_some_and(|tools| tools.mutating.contains(&call.name))
        {
            protected |= self_mod::judge(
                call,
                &settled.config.protected_paths,
                &spec.root.to_string_lossy(),
            )
            .is_some();
        }
    }
    if let Some(post) = post {
        if protected {
            return Err(format!(
                "edit {} separately from protected files",
                file.path
            ));
        }
        let proposed = settled
            .files
            .load(spec.root, Some(post))
            .map_err(|fault| fault.message)?;
        if matches!(settled.config.delegation, Some(Delegation::Review(_))) {
            return Ok(review::weakenings(&settled.config, &proposed.config));
        }
    }
    Ok(Vec::new())
}

/// The patch supplies the compared versions. Only the working copy supplies policy
/// for dispatch, even when an entry disappears from the staged file.
fn review_diff(
    spec: &CheckSpec,
    settled: &Settled,
    patch: &diff::Patch,
) -> Result<Vec<Weakening>, String> {
    let Some(file) = &settled.delegated else {
        return Ok(Vec::new());
    };
    let Some((pre, post)) = patch.versions(&file.source) else {
        if patch.has_edits() {
            return Err("patch context differs from both sides of the working copy".into());
        }
        return Ok(Vec::new());
    };
    let lists = load_config::parse_layer_source(&LayerSource {
        source: pre,
        path: file.path.clone(),
    })?;
    let before = define_config(&Value::Object(lists))?;
    let after = settled
        .files
        .load(spec.root, Some(if post.is_empty() { "{}" } else { &post }))
        .map_err(|fault| fault.message)?;
    Ok(review::weakenings(&before, &after.config))
}

/// A failed assembly never dispatches against a partial set of disciplines.
fn settle_load_failure(spec: &CheckSpec, failure: &LoadFailure) -> Exit {
    let LoadFailure {
        error,
        declared,
        repair,
    } = failure;
    let mut delegates: Vec<&str> = declared.as_deref().into_iter().collect();
    let blocked = |suffix: &str, names: &[&str]| {
        let log = telemetry_path(spec, DEFAULT_TELEMETRY_LOG_PATH);
        if conflicts(spec, &log, names) {
            return unsafe_log();
        }
        fail_closed(&log, error, suffix, Exit::Blocked)
    };
    let Some((files, broken)) = repair.as_ref().filter(|_| spec.mode == Mode::Ir) else {
        return blocked("", &delegates);
    };
    let target = match broken {
        Broken::Root => &files.policy,
        Broken::Delegated(file) => file,
    };
    let config_path = &target.path;
    let Ok(input) = read_input(spec, None) else {
        return blocked("", &delegates);
    };
    let mut suffix = format!(
        " — fix {config_path} in one Edit or Write whose result loads; every other call stays blocked until it does"
    );
    if let [call] = input.tool_calls.as_slice()
        && let Some(change) = &call.file_change
        && let Some(post) = replacement(change, target, spec.root)
        && assert_judgeable_shape(&input, spec.attendance).is_ok()
    {
        let proposed = matches!(broken, Broken::Root)
            .then(|| load_config::declared_path(post, config_path))
            .flatten();
        delegates.extend(proposed.as_deref());
        let result = match broken {
            Broken::Root => {
                load_config::load(spec.root, post, config_path, files.layer.as_ref(), None)
            }
            Broken::Delegated(_) => files.load(spec.root, Some(post)),
        };
        match result {
            Ok(loaded) => {
                let log = telemetry_path(spec, &loaded.config.log_path);
                if conflicts(spec, &log, &delegates) {
                    return unsafe_log();
                }
                telemetry::append(&log, Event::Advised, "covenant-check", config_path);
                eprintln!(
                    "covenant check: {config_path} does not load ({error}) — this call rewrites it into one that does; advised, not judged"
                );
                return Exit::Uphold;
            }
            Err(fault) => {
                suffix = format!(
                    "{suffix} (this call's result does not load: {})",
                    fault.message
                );
                return blocked(&suffix, &delegates);
            }
        }
    }
    blocked(&suffix, &delegates)
}

/// Judge one observation of the root exactly as the session surface would. An input with no
/// tool calls is an explicit pass with no rows.
///
/// An input carrying a session is one call of a live agent session, so the baseline
/// comparison wraps the judgment: it runs first, reading the window the previous call left,
/// and the re-establishment runs last. Both are fail-open, because a mechanism whose purpose
/// is to record may never reach an exit code.
pub fn run_covenant_check(spec: &CheckSpec) -> Exit {
    let settled = match settle_config(spec) {
        Ok(settled) => settled,
        Err(failure) => return settle_load_failure(spec, &failure),
    };
    let telemetry_path = &settled.telemetry_path;
    let delegate = settled.delegated.as_ref().map(|file| file.path.as_str());
    if conflicts(spec, telemetry_path, delegate.as_slice()) {
        return unsafe_log();
    }
    // The copy describes the project's own config, so a run with an extra layer leaves it alone.
    if spec.config_layer.is_none() {
        let files = &settled.files.policy;
        // Fail-open: a copy that cannot be written never reaches the verdict.
        generated::render(&settled.config, &files.source)
            .ok()
            .and_then(|text| {
                generated::sync(spec.root, &settled.config, telemetry_path, &text).ok()
            });
    }

    let mut patch = match &settled.config.delegation {
        Some(Delegation::Review(path)) if spec.mode == Mode::Diff => Some(diff::Patch::new(path)),
        _ => None,
    };
    let input = match read_input(spec, patch.as_mut()) {
        Ok(input) => input,
        Err(error) => return fail_closed(telemetry_path, &error, "", Exit::InputUnreadable),
    };
    let (tools, session) = match assert_judgeable_shape(&input, spec.attendance) {
        Ok(shape) => shape,
        Err(error) => return fail_closed(telemetry_path, &error, "", Exit::InputUnreadable),
    };

    let entries = &settled.config.protected_paths;
    // A session call with nothing judgeable still compares and re-establishes: the window it
    // opens is what the next call reads.
    if session.is_some() {
        baseline::compare(spec.root, telemetry_path, entries);
    }
    let review = if spec.mode == Mode::Ir {
        validate_edits(spec, &settled, &input, tools.as_ref())
    } else if let Some(patch) = patch {
        Ok(review_diff(spec, &settled, &patch).unwrap_or_else(|error| {
            eprintln!(
                "delegation-review unavailable: {}",
                error.lines().next().unwrap_or_default()
            );
            Vec::new()
        }))
    } else {
        Ok(Vec::new())
    };
    let exit = match review {
        Err(error) => fail_closed(telemetry_path, &error, "", Exit::Blocked),
        Ok(_) if input.tool_calls.is_empty() => Exit::Uphold,
        Ok(changes) => judge_input(
            spec,
            &settled,
            &input,
            tools.as_ref(),
            session.as_ref(),
            &changes,
        ),
    };
    if session.is_some() {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "fail-open: an unwritable baseline costs the next call's detection, never this verdict"
        )]
        let _ = baseline::update(spec.root, entries);
    }
    exit
}
