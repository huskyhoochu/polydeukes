//! Config discovery and loading: the one place that parses the config file's text.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use serde_saphyr::options::MergeKeyPolicy;

use crate::check::resolve_from;
use crate::core::config::{Config, DEFAULT_TELEMETRY_LOG_PATH, define_config, define_config_layer};
use crate::covenant::mention::path_matches_protected;
use crate::generated;

pub(crate) const CONFIG_FILENAMES: [&str; 3] = [
    "polydeukes.config.yaml",
    "polydeukes.config.yml",
    "polydeukes.config.json",
];

/// A config layer's text and the path it was read from.
pub struct LayerSource {
    pub source: String,
    pub path: String,
}

/// The config candidates present directly under `root`, in discovery order.
pub(crate) fn present_config_names(root: &Path) -> Vec<&'static str> {
    CONFIG_FILENAMES
        .into_iter()
        .filter(|name| root.join(name).exists())
        .collect()
}

/// The one candidate present directly under `root`; there is no upward walk.
pub fn discover_config_path(root: &Path) -> Result<String, String> {
    let found = present_config_names(root);
    match found.as_slice() {
        [only] => Ok((*only).to_string()),
        [] => Err(format!(
            "no Polydeukes config found in {} — expected one of: {}",
            root.display(),
            CONFIG_FILENAMES.join(", ")
        )),
        _ => Err(format!(
            "ambiguous Polydeukes config in {} — found {}; keep exactly one",
            root.display(),
            found.join(" and ")
        )),
    }
}

/// Only a file that fails on its own can be replaced during recovery.
pub enum Broken {
    Root,
    Delegated(LayerSource),
}

pub struct Fault {
    pub message: String,
    pub broken: Option<Broken>,
}

impl From<String> for Fault {
    fn from(message: String) -> Self {
        Self {
            message,
            broken: None,
        }
    }
}

pub struct Loaded {
    pub config: Config,
    pub delegated: Option<LayerSource>,
}

/// Read-only commands use the same working-tree assembly as the session.
pub fn parse_config_source(root: &Path, source: &str, config_path: &str) -> Result<Config, String> {
    load(root, source, config_path, None, None)
        .map(|loaded| loaded.config)
        .map_err(|fault| fault.message)
}

/// Where the delegated file's text comes from.
enum Origin<'a> {
    /// The working tree, or a proposed replacement for it.
    Disk(Option<&'a str>),
    /// Git index blobs: no filesystem inspection of the delegated path.
    Index(&'a dyn Fn(&str) -> Result<String, String>),
}

/// The assembly of root and delegated text that `read` supplies from the Git index. The
/// delegated path is judged by its lexical overlaps only.
pub(crate) fn load_staged(
    root: &Path,
    source: &str,
    config_path: &str,
    read: &dyn Fn(&str) -> Result<String, String>,
) -> Result<Loaded, String> {
    assemble(root, source, config_path, None, &Origin::Index(read)).map_err(|fault| fault.message)
}

/// A proposed replacement supplies only the delegated text. The root and external
/// layer are the snapshots read before the call.
pub fn load(
    root: &Path,
    source: &str,
    config_path: &str,
    layer: Option<&LayerSource>,
    replacement: Option<&str>,
) -> Result<Loaded, Fault> {
    assemble(root, source, config_path, layer, &Origin::Disk(replacement))
}

fn assemble(
    root: &Path,
    source: &str,
    config_path: &str,
    layer: Option<&LayerSource>,
    origin: &Origin,
) -> Result<Loaded, Fault> {
    let external = layer.map(parse_layer_source).transpose()?;
    let root_fault = |message| Fault {
        message,
        broken: Some(Broken::Root),
    };
    let mut input = parse_text(source, config_path).map_err(root_fault)?;
    if let Value::Object(fields) = &mut input {
        fields.shift_remove("$schema");
    }
    let mut config = validate(&input, config_path).map_err(root_fault)?;
    let mut context = config_path.to_string();
    let mut delegated = None;
    if let Some(declaration) = &config.delegation {
        let path = declaration.path();
        let file = delegated_file(root, path, &config, config_path, layer, origin)?;
        let source = match origin {
            Origin::Index(read) => read(path)?,
            Origin::Disk(Some(post)) => (*post).to_owned(),
            Origin::Disk(None) => {
                fs::read_to_string(file).map_err(|error| format!("{path}: {error}"))?
            }
        };
        let candidate = LayerSource {
            source,
            path: path.to_owned(),
        };
        let lists = match parse_layer_source(&candidate) {
            Ok(lists) => lists,
            Err(message) => {
                // Even a broken delegate grants no repair if the other two layers clash.
                if let Some(external) = external {
                    merge(&mut input, external);
                    validate(&input, config_path)?;
                }
                return Err(Fault {
                    message,
                    broken: Some(Broken::Delegated(candidate)),
                });
            }
        };
        merge(&mut input, lists);
        context = format!("{config_path} with delegated file {path}");
        delegated = Some(candidate);
    }
    if let (Some(layer), Some(lists)) = (layer, external) {
        merge(&mut input, lists);
        context = format!("{context} with layer {}", layer.path);
    }
    if delegated.is_some() || layer.is_some() {
        config = validate(&input, &context)?;
    }
    if !config
        .protected_paths
        .iter()
        .any(|path| path == config_path)
    {
        config.protected_paths.push(config_path.to_string());
    }
    Ok(Loaded { config, delegated })
}

fn validate(input: &Value, context: &str) -> Result<Config, String> {
    define_config(input).map_err(|message| format!("invalid config in {context}: {message}"))
}

fn delegated_file(
    root: &Path,
    path: &str,
    config: &Config,
    config_path: &str,
    layer: Option<&LayerSource>,
    origin: &Origin,
) -> Result<PathBuf, String> {
    let staged = matches!(origin, Origin::Index(_));
    let mut file = root.to_path_buf();
    for part in path.split('/') {
        file.push(part);
        if staged {
            continue;
        }
        let meta = fs::symlink_metadata(&file)
            .map_err(|error| format!("delegation.path {path}: {error}"))?;
        if meta.is_symlink() {
            return Err(format!("delegation.path {path} contains a symbolic link"));
        }
    }
    if !staged {
        let meta = fs::metadata(&file).map_err(|error| format!("{path}: {error}"))?;
        if !meta.is_file() {
            return Err(format!("delegation.path {path} must name a regular file"));
        }
        #[cfg(unix)]
        if std::os::unix::fs::MetadataExt::nlink(&meta) != 1 {
            return Err(format!("delegation.path {path} has multiple links"));
        }
    }
    let real = if staged {
        None
    } else {
        file.canonicalize().ok()
    };
    // Every comparison of an edited path uses the name on disk.
    if cfg!(windows) && real.as_ref().is_some_and(|real| !real.ends_with(path)) {
        return Err(format!(
            "delegation.path {path} differs from the file's name on disk"
        ));
    }
    let overlaps = |entry: &str| {
        let nested = |left: &Path, right: &Path| left.starts_with(right) || right.starts_with(left);
        let other = resolve_from(root, entry);
        nested(&file, &other)
            || real
                .as_ref()
                .zip(other.canonicalize().ok())
                .is_some_and(|(real, other)| nested(real, &other))
    };
    if CONFIG_FILENAMES.contains(&path)
        || path_matches_protected(path, config_path)
        || overlaps(config_path)
        || overlaps(".polydeukes/baseline.json")
        // By name only: a link left at the copy's path must not refuse a valid config.
        || Path::new(path).starts_with(generated::PATH)
        || Path::new(generated::PATH).starts_with(path)
        || overlaps(DEFAULT_TELEMETRY_LOG_PATH)
        || overlaps(&config.log_path)
        || layer.is_some_and(|layer| overlaps(&layer.path))
        || config
            .protected_paths
            .iter()
            .any(|entry| path_matches_protected(path, entry) || overlaps(entry))
    {
        return Err(format!(
            "delegation.path {path} overlaps a protected or operational file"
        ));
    }
    Ok(file)
}

/// A layer's text parsed and validated on its own, the layer's path on any error.
pub(crate) fn parse_layer_source(layer: &LayerSource) -> Result<Map<String, Value>, String> {
    let parsed = parse_text(&layer.source, &layer.path)?;
    define_config_layer(&parsed)
        .map_err(|message| format!("invalid config layer in {}: {message}", layer.path))
}

/// YAML 1.2 core schema semantics, as config data: `on` and `yes` stay strings, a duplicate
/// key and an unrecognized tag are errors, and `<<` is an ordinary key.
pub(crate) fn parse_text(source: &str, path: &str) -> Result<Value, String> {
    let options = serde_saphyr::options! {
        strict_booleans: true,
        reject_unsupported_tags: true,
        merge_keys: MergeKeyPolicy::AsOrdinary,
    };
    serde_saphyr::from_str_with_options(source, options)
        .map_err(|error| format!("failed to parse {path}: {error}"))
}

/// The layer's lists appended after the source's, list by list. A source list that is not an
/// array is left for validation to refuse.
fn merge(input: &mut Value, lists: Map<String, Value>) {
    let fields = input
        .as_object_mut()
        .expect("the root was validated as an object");
    for (list, entries) in lists {
        match fields.get_mut(&list) {
            None => {
                fields.insert(list, entries);
            }
            Some(Value::Array(own)) => {
                if let Value::Array(added) = entries {
                    own.extend(added);
                }
            }
            Some(_) => {}
        }
    }
}

/// A failed load may still name a file that telemetry must leave untouched.
/// This lookup grants no authority to use the policy or its log settings.
pub(crate) fn declared_path(source: &str, path: &str) -> Option<String> {
    let input = parse_text(source, path).ok()?;
    let name = input.pointer("/delegation/path")?.as_str()?;
    (!name.is_empty()).then(|| name.to_owned())
}
