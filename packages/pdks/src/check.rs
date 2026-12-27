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
use crate::core::declaration::Binding;
use crate::core::exit_codes::Exit;
use crate::core::protocol::{Input, ToolCall, parse_input};
use crate::core::review;
use crate::core::telemetry::{self, Event, iso_utc};
use crate::core::transcript::{UserMessage, user_messages};
use crate::covenant::discipline::{
    self, Supply, relativize_for_scope, shell_unjudgeable_registration,
};
use crate::covenant::dispatch::{Context, Registration, dispatch};
use crate::covenant::extract::normalize;
use crate::covenant::mention::{mentions_path, string_values};
use crate::covenant::run_covenant::{Attendance, Enforce, Judgment, Verdict, run_covenant};
use crate::covenant::ttl_witness::{TtlSpec, Valve, witness_expired_at};
use crate::covenant::{self_mod, shell_mod, transcript_mod};
use crate::diff::{self, STAGED_DELETE, STAGED_WRITE};
use crate::generated;
use crate::load_config::{self, CONFIG_FILENAMES, LayerSource, discover_config_path};
use crate::staged;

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
    /// The config these files make, with `source` as the text of the root one.
    fn load(&self, source: &str) -> Result<Config, load_config::Fault> {
        load_config::load(source, &self.policy.path, self.layer.as_ref())
    }
}

struct LoadFailure {
    error: String,
    /// The files as read, when a new text for the root config alone can repair the load.
    repair: Option<Sources>,
}

struct Settled {
    telemetry_path: PathBuf,
    config: Config,
    files: Sources,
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

fn conflicts(spec: &CheckSpec, log: &Path) -> bool {
    let mut parents = Vec::new();
    let Some(log) = destination(&spec.root.join(log), &mut 40, &mut parents) else {
        return true;
    };
    for name in CONFIG_FILENAMES.into_iter().chain(spec.config_layer) {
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
    let layer = spec
        .config_layer
        .map(|argument| {
            let file = resolve_from(spec.root, argument);
            read(&file).map_err(failure).map(|source| LayerSource {
                source,
                path: file.to_string_lossy().into_owned(),
            })
        })
        .transpose()?;
    let files = Sources {
        policy: LayerSource { source, path },
        layer,
    };
    match files.load(&files.policy.source) {
        Ok(config) => Ok(Settled {
            telemetry_path: telemetry_path(spec, &config.log_path),
            config,
            files,
        }),
        Err(fault) => Err(Box::new(LoadFailure {
            error: fault.message,
            repair: fault.in_root.then_some(files),
        })),
    }
}

/// The input, with the blocks of a change set that name a config file.
fn read_input(spec: &CheckSpec) -> Result<(Input, Vec<diff::Patch>), String> {
    match spec.mode {
        Mode::Ir => Ok((parse_input(spec.stdin)?, Vec::new())),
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
        Mode::Diff => diff::translate(spec.stdin),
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
/// order of the rows one call leaves. The root config is protected from the shell alone: a file
/// tool shows the result it would write, which the policy lock compares, and a command does not.
pub(crate) fn assemble(
    root: &Path,
    config: &Config,
    config_path: &str,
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
        registrations.push(shell_mod::registration(
            config.protected_paths.clone(),
            config_path.to_string(),
        ));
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

/// The valve needs an attended session, since it reads human messages.
fn attended<'a>(spec: &CheckSpec, session: Option<&'a Session>) -> Option<&'a Session> {
    session.filter(|_| spec.attendance == Attendance::Attended)
}

fn ttl_of(attended: Option<&Session>, config: &Config) -> Result<Option<TtlSpec>, String> {
    match (attended, &config.witness) {
        (Some(_), Some(witness)) => {
            TtlSpec::new(&witness.token, witness.ttl_minutes * 60_000.0).map(Some)
        }
        _ => Ok(None),
    }
}

/// One session edit can remove a lock for every later call, so no posture softens it there.
fn lock_enforce(spec: &CheckSpec) -> Enforce {
    match surface_of(spec.mode) {
        Surface::Session => Enforce::Block,
        Surface::ChangeSet => spec.enforce,
    }
}

/// Judge every tool call as its own unit, so telemetry stays at one row per call. The policy
/// lock is judged once for the whole input.
fn judge_input(
    spec: &CheckSpec,
    settled: &Settled,
    input: &Input,
    tools: Option<&Tools>,
    session: Option<&Session>,
    policy: Option<&Judgment>,
) -> Exit {
    let Settled {
        telemetry_path,
        config,
        files,
        ..
    } = settled;
    let config_path = &files.policy.path;
    // One valve for every registration: a witness is a session-wide permission a human granted.
    let attended = attended(spec, session);
    let ttl = match ttl_of(attended, config) {
        Ok(ttl) => ttl,
        Err(error) => return fail_closed(telemetry_path, &error, "", Exit::Blocked),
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
        config_path,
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
        enforce: spec.enforce,
        attendance: spec.attendance,
        valve: valve.as_ref(),
        telemetry_path,
        shell_tools,
        command_args,
        supply: &supply,
    };
    let policy_verdict = policy.map(|judgment| {
        run_covenant(
            judgment,
            review::LABEL,
            config_path,
            lock_enforce(spec),
            valve.as_ref(),
            telemetry_path,
        )
    });
    let mut blocked = false;
    let mut valve_refused_a_block = false;
    let mut advised_count = 0;
    let mut count = |verdicts: &[Verdict]| {
        blocked |= verdicts.iter().any(Verdict::is_blocked);
        valve_refused_a_block |= verdicts.iter().any(|verdict| verdict.valve_refused);
        advised_count += verdicts
            .iter()
            .filter(|verdict| verdict.event == Event::Advised)
            .count();
    };
    count(policy_verdict.as_slice());
    for call in &input.tool_calls {
        let verdicts = dispatch(call, &registrations, &context);
        count(&verdicts);
        let edits_config = targets_config(call, &settled.files.policy, spec.root, &mutating);
        // A call no registration routed leaves no row of its own, so the runner writes its pass.
        if verdicts.is_empty() && !(edits_config && policy.is_some()) {
            let subject = if edits_config {
                config_path
            } else {
                pass_subject(call)
            };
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
    report_advised(advised_count, blocked);
    if blocked { Exit::Blocked } else { Exit::Uphold }
}

fn report_advised(advised_count: usize, blocked: bool) {
    if advised_count > 0 {
        let outcome = if blocked {
            "blocked by another verdict"
        } else {
            "not blocked"
        };
        eprintln!("covenant advisory: {advised_count} verdict(s) recorded as advised, {outcome}");
    }
}

fn pass_subject(call: &ToolCall) -> &str {
    call.args
        .as_ref()
        .and_then(|args| args.get("file_path"))
        .and_then(Value::as_str)
        .unwrap_or("-")
}

/// Whether a call writes the root config, or creates one under another of its names, which would
/// leave no config that loads. A call without a proven change is read by every string it carries.
fn targets_config(call: &ToolCall, file: &LayerSource, root: &Path, mutating: &[String]) -> bool {
    if let Some(raw) = call
        .file_change
        .as_ref()
        .and_then(|change| change.get("path")?.as_str())
    {
        return reaches_config(raw, file, root);
    }
    let Some(args) = call.args.as_ref().filter(|_| mutating.contains(&call.name)) else {
        return false;
    };
    let base = root.join(call.cwd.as_deref().unwrap_or_default());
    let mut texts = Vec::new();
    string_values(args, &mut texts);
    CONFIG_FILENAMES
        .iter()
        .any(|name| mentions_path(args, name))
        || texts
            .iter()
            .any(|text| reaches_config(&base.join(text).to_string_lossy(), file, root))
}

/// A link or another spelling of a config file's name counts as the file, also when the link's
/// target does not exist yet.
fn reaches_config(raw: &str, file: &LayerSource, root: &Path) -> bool {
    let reached = |path: &str| destination(&root.join(path), &mut 40, &mut Vec::new());
    let target = reached(raw);
    let scoped = relativize_for_scope(raw, root);
    CONFIG_FILENAMES.iter().any(|name| {
        scoped
            .as_ref()
            .is_some_and(|path| Path::new(path) == Path::new(name))
            || (target.is_some() && target == reached(name))
    }) || same_file(&resolve_from(root, raw), &root.join(&file.path))
}

/// The new text of a file, when the change replaces exactly the text that was read.
fn replacement<'a>(change: &'a Value, file: &LayerSource, root: &Path) -> Option<&'a str> {
    if change.get("kind")?.as_str()? != "modify"
        || relativize_for_scope(change.get("path")?.as_str()?, root)? != file.path
        || change.get("pre")?.as_str()? != file.source
    {
        return None;
    }
    change.get("post")?.as_str()
}

/// A break that names every locked item the change would weaken, or `None` when it keeps them.
fn lock_judgment(path: &str, before: &Config, after: &Config) -> Option<Judgment> {
    let broken: Vec<String> = review::policy_diff(before, after)
        .into_iter()
        .filter(|change| change.breaks_lock)
        .map(|change| {
            let what = if change.is_block {
                "block"
            } else {
                "discipline"
            };
            format!("{what} '{}' {}", change.name, change.kind.as_str())
        })
        .collect();
    (!broken.is_empty()).then(|| {
        Judgment::Broken(format!(
            "{path} would change locked policy: {}",
            broken.join(", ")
        ))
    })
}

/// One session call's edit of the root config, compared with the config on disk.
struct ConfigEdit {
    judgment: Option<Judgment>,
    /// The locks of the edited file itself, without an extra layer.
    locks: baseline::Policy,
}

/// An `Err` is a call no witness can open: its result is unknown or would leave no config to judge
/// by, or it mixes the config with files another verdict covers.
fn judge_edit(
    spec: &CheckSpec,
    settled: &Settled,
    input: &Input,
    tools: Option<&Tools>,
) -> Result<Option<ConfigEdit>, String> {
    let file = &settled.files.policy;
    let mutating = tools.map_or(&[][..], |tools| &tools.mutating);
    let mut edits = Vec::new();
    let mut protected = false;
    for call in &input.tool_calls {
        if targets_config(call, file, spec.root, mutating) {
            edits.push(call);
        } else if call.file_change.is_some() || mutating.contains(&call.name) {
            protected |= self_mod::judge(
                call,
                &settled.config.protected_paths,
                &spec.root.to_string_lossy(),
            )
            .is_some();
        }
    }
    let edit = match edits.as_slice() {
        [] => return Ok(None),
        [only] => only,
        _ => {
            return Err(format!(
                "multiple edits of {} require a single result",
                file.path
            ));
        }
    };
    if protected {
        return Err(format!(
            "edit {} separately from protected files",
            file.path
        ));
    }
    let Some(post) = edit
        .file_change
        .as_ref()
        .and_then(|change| replacement(change, file, spec.root))
    else {
        return Err(format!(
            "{} can change only through a complete edit of its current contents",
            file.path
        ));
    };
    let proposed = settled.files.load(post).map_err(|fault| fault.message)?;
    let root_only = load_config::parse_config_source(post, &file.path)?;
    Ok(Some(ConfigEdit {
        judgment: lock_judgment(&file.path, &settled.config, &proposed),
        locks: baseline::locked_policy(&root_only),
    }))
}

/// The config file a change-set path names, `None` for a config of another directory. Git writes
/// paths from its own root, which `prefix` leads down from, unless it was told to write them from
/// the project root.
fn config_name(path: &str, root: &Path, prefix: &str) -> Option<&'static str> {
    let relative = relativize_for_scope(path, root)?;
    CONFIG_FILENAMES
        .into_iter()
        .find(|name| relative == *name || relative.strip_prefix(prefix) == Some(*name))
}

/// The text before a change, when there was one, and the text after it.
type Versions = (Option<LayerSource>, LayerSource);

/// Every pair of root config texts a change set may stand for, empty when it keeps the content.
/// The staged pair is always one of them, since a commit made now stores it whatever the change
/// set shows. A patch adds its own pair unless it is the staged one.
fn config_versions(
    root: &Path,
    file: &LayerSource,
    patches: &[diff::Patch],
) -> Result<Vec<Versions>, String> {
    // A project whose config Git cannot read as text can still commit its other files.
    if patches.is_empty() && !staged::changed(root)? {
        return Ok(Vec::new());
    }
    let removed = || Err("the change set removes the config".to_string());
    let git = staged::texts(root)?;
    let mut pairs: Vec<Versions> = Vec::new();
    if let Some(texts) = git.as_ref().filter(|texts| texts.head != texts.index) {
        let Some(index) = &texts.index else {
            return removed();
        };
        pairs.push((texts.head.clone(), index.clone()));
    }
    let prefix = git.as_ref().map_or("", |texts| &texts.prefix);
    let named = |side: fn(&diff::Patch) -> &Option<String>| -> Vec<(&str, &diff::Patch)> {
        patches
            .iter()
            .filter_map(|patch| Some((config_name(side(patch).as_deref()?, root, prefix)?, patch)))
            .collect()
    };
    let (old, new) = (named(|patch| &patch.from), named(|patch| &patch.to));
    let text = |path: &str, source: String| LayerSource {
        source,
        path: path.to_string(),
    };
    let shown = match (old.as_slice(), new.as_slice()) {
        // Configs of other directories.
        ([], []) => return Ok(pairs),
        (_, []) => return removed(),
        ([(from, patch)], [(to, same)]) if std::ptr::eq(*patch, *same) => {
            // The working tree may hold edits this patch does not, so it is read only when the
            // patch is not the staged change.
            let is_staged = |(before, after): &Versions| {
                before.as_ref().is_some_and(|before| {
                    before.path == *from
                        && after.path == *to
                        && patch.turns(&before.source, &after.source)
                })
            };
            if patch.keeps_content() || pairs.iter().any(is_staged) {
                return Ok(pairs);
            }
            patch
                .versions(&file.source)
                .map(|(pre, post)| (Some(text(from, pre)), text(to, post)))
        }
        ([(from, deleted)], [(to, created)]) => deleted
            .whole()
            .zip(created.whole())
            .map(|(pre, post)| (Some(text(from, pre)), text(to, post))),
        ([], [(to, created)]) => {
            let head = git.as_ref().and_then(|texts| texts.head.as_ref());
            if head.is_some_and(|head| head.path != *to) {
                return Err("the change set adds a second config".to_string());
            }
            created.whole().map(|post| (None, text(to, post)))
        }
        _ => None,
    };
    if shown.is_none() && pairs.is_empty() {
        return Err("neither the change set nor Git gives both versions of the config".to_string());
    }
    pairs.extend(shown);
    Ok(pairs)
}

/// The patch supplies the compared versions. Only the working copy supplies policy for dispatch,
/// even when an entry disappears from the staged file.
fn judge_change_set(root: &Path, file: &LayerSource, patches: &[diff::Patch]) -> Option<Judgment> {
    let parse = |side: &LayerSource| load_config::parse_config_source(&side.source, &side.path);
    let compared = config_versions(root, file, patches).and_then(|pairs| {
        let mut broken = None;
        for (before, after) in pairs {
            // Without a config there is no lock, but the new one still has to load.
            let after = parse(&after)?;
            let before = before.map(|before| parse(&before)).transpose()?;
            broken = broken
                .or_else(|| before.and_then(|before| lock_judgment(&file.path, &before, &after)));
        }
        Ok(broken)
    });
    compared.unwrap_or_else(|reason| {
        Some(Judgment::Broken(format!(
            "{} cannot be compared: {reason}",
            file.path
        )))
    })
}

/// A failed load never dispatches against a partial set of disciplines. One call that repairs the
/// config is let through when the config at HEAD confirms it: the baseline file cannot, since
/// anyone can write it.
fn settle_load_failure(spec: &CheckSpec, failure: &LoadFailure) -> Exit {
    let LoadFailure { error, repair } = failure;
    let blocked = |suffix: &str| {
        let log = telemetry_path(spec, DEFAULT_TELEMETRY_LOG_PATH);
        if conflicts(spec, &log) {
            return unsafe_log();
        }
        fail_closed(&log, error, suffix, Exit::Blocked)
    };
    let Some(files) = repair.as_ref().filter(|_| spec.mode == Mode::Ir) else {
        return blocked("");
    };
    let config_path = &files.policy.path;
    let Ok((input, _)) = read_input(spec) else {
        return blocked("");
    };
    let mut suffix = format!(
        " — fix {config_path} in one Edit or Write whose result loads; every other call stays blocked until it does"
    );
    if let [call] = input.tool_calls.as_slice()
        && let Some(change) = &call.file_change
        && let Some(post) = replacement(change, &files.policy, spec.root)
        && let Ok((_, session)) = assert_judgeable_shape(&input, spec.attendance)
    {
        // The layer has to fit the result, but it cannot stand in for a lock the root file loses.
        let repaired = files
            .load(post)
            .map_err(|fault| fault.message)
            .and_then(|_| load_config::parse_config_source(post, config_path));
        match (repaired, staged::head(spec.root)) {
            (Ok(proposed), Ok(Some(head))) => {
                let root = spec.root.to_string_lossy();
                let (label, judgment) = match self_mod::judge(call, &head.protected_paths, &root) {
                    Some((_, judgment)) => ("self-mod", Some(judgment)),
                    None => (review::LABEL, lock_judgment(config_path, &head, &proposed)),
                };
                let repair = Repair {
                    label,
                    judgment,
                    head,
                    proposed,
                };
                return settle_repair(spec, error, config_path, &repair, session.as_ref());
            }
            (Ok(_), _) => {
                suffix = format!(
                    " — git HEAD holds no config that loads, so nothing can confirm this repair; a person has to fix {config_path}"
                );
            }
            (Err(message), _) => {
                suffix = format!("{suffix} (this call's result does not load: {message})");
            }
        }
    }
    blocked(&suffix)
}

/// One edit that makes the config load again, compared with the config at HEAD.
struct Repair {
    label: &'static str,
    judgment: Option<Judgment>,
    head: Config,
    proposed: Config,
}

/// Any lock at HEAD that the repaired config breaks blocks it in every posture, and so does a HEAD
/// that protects the whole file. The witness that can open that block is the one HEAD declares,
/// since the proposed config is the agent's own.
fn settle_repair(
    spec: &CheckSpec,
    error: &str,
    config_path: &str,
    repair: &Repair,
    session: Option<&Session>,
) -> Exit {
    let Repair {
        label,
        judgment,
        head,
        proposed,
    } = repair;
    let source = if judgment.is_some() { head } else { proposed };
    let log = telemetry_path(spec, &source.log_path);
    if conflicts(spec, &log) {
        return unsafe_log();
    }
    let Some(judgment) = judgment else {
        telemetry::append(&log, Event::Advised, "covenant-check", config_path);
        eprintln!(
            "covenant check: {config_path} does not load ({error}) — this call rewrites it into one that does and keeps every lock at git HEAD; advised, not judged"
        );
        return Exit::Uphold;
    };
    let attended = attended(spec, session);
    let ttl = match ttl_of(attended, head) {
        Ok(ttl) => ttl,
        Err(error) => return fail_closed(&log, &error, "", Exit::Blocked),
    };
    let messages = attended.map_or(&[][..], |session| &session.user_messages);
    let valve = attended.map(|_| Valve {
        ttl: ttl.as_ref(),
        messages,
    });
    let verdict = run_covenant(
        judgment,
        label,
        config_path,
        Enforce::Block,
        valve.as_ref(),
        &log,
    );
    if !verdict.is_blocked() {
        return Exit::Uphold;
    }
    if verdict.valve_refused {
        eprintln!(
            "{}",
            witness_state_line(config_path, head.witness.as_ref(), ttl.as_ref(), messages)
        );
    }
    Exit::Blocked
}

/// Judge one observation of the root exactly as the session surface would. An input with no
/// tool calls is an explicit pass with no rows, unless a change of the config is staged.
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
    if conflicts(spec, telemetry_path) {
        return unsafe_log();
    }
    let policy_file = &settled.files.policy;
    // The copy describes the project's own config, so a run with an extra layer leaves it alone.
    if spec.config_layer.is_none() {
        // Fail-open: a copy that cannot be written never reaches the verdict.
        generated::render(&settled.config, &policy_file.source)
            .ok()
            .and_then(|text| {
                generated::sync(spec.root, &settled.config, telemetry_path, &text).ok()
            });
    }

    let (input, patches) = match read_input(spec) {
        Ok(read) => read,
        Err(error) => return fail_closed(telemetry_path, &error, "", Exit::InputUnreadable),
    };
    let (tools, session) = match assert_judgeable_shape(&input, spec.attendance) {
        Ok(shape) => shape,
        Err(error) => return fail_closed(telemetry_path, &error, "", Exit::InputUnreadable),
    };

    let entries = &settled.config.protected_paths;
    // Locks of an extra layer are left out, since the next call may come without that layer.
    let locked = match &settled.files.layer {
        None => baseline::locked_policy(&settled.config),
        Some(_) => load_config::parse_config_source(&policy_file.source, &policy_file.path)
            .map(|root| baseline::locked_policy(&root))
            .unwrap_or_default(),
    };
    // A session call with nothing judgeable still compares and re-establishes: the window it
    // opens is what the next call reads.
    let mut pending = session.as_ref().and_then(|_| {
        baseline::compare(
            spec.root,
            telemetry_path,
            entries,
            &policy_file.path,
            &locked,
        )
    });
    let judge = |policy: Option<&Judgment>| {
        if input.tool_calls.is_empty() && policy.is_none() {
            return Exit::Uphold;
        }
        judge_input(
            spec,
            &settled,
            &input,
            tools.as_ref(),
            session.as_ref(),
            policy,
        )
    };
    let exit = if spec.mode == Mode::Diff {
        judge(judge_change_set(spec.root, policy_file, &patches).as_ref())
    } else {
        match judge_edit(spec, &settled, &input, tools.as_ref()) {
            Err(error) => fail_closed(telemetry_path, &error, "", Exit::Blocked),
            Ok(None) => judge(None),
            Ok(Some(edit)) => {
                let verdict = judge(edit.judgment.as_ref());
                if verdict == Exit::Uphold {
                    let config = spec.root.join(&policy_file.path);
                    pending = Some(baseline::Pending::new(edit.locks, &config));
                }
                verdict
            }
        }
    };
    if session.is_some() {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "fail-open: an unwritable baseline costs the next call's detection, never this verdict"
        )]
        let _ = baseline::update(spec.root, entries, &locked, pending.as_ref());
    }
    exit
}
