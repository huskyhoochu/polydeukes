//! Config discovery and loading: the one place that parses the config file's text.

use std::path::Path;

use serde_json::{Map, Value};
use serde_saphyr::options::MergeKeyPolicy;

use crate::core::config::{Config, define_config, define_config_layer};

pub(crate) const CONFIG_FILENAMES: [&str; 3] = [
    "polydeukes.config.yaml",
    "polydeukes.config.yml",
    "polydeukes.config.json",
];

/// A config file's text and the path it was read from.
#[derive(Clone, PartialEq, Eq)]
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

pub struct Fault {
    pub message: String,
    /// The root config fails on its own, so replacing its text alone can repair the load.
    pub in_root: bool,
}

impl From<String> for Fault {
    fn from(message: String) -> Self {
        Self {
            message,
            in_root: false,
        }
    }
}

/// The root config on its own.
pub fn parse_config_source(source: &str, config_path: &str) -> Result<Config, String> {
    load(source, config_path, None).map_err(|fault| fault.message)
}

/// The root config with the layer's lists appended.
pub fn load(source: &str, config_path: &str, layer: Option<&LayerSource>) -> Result<Config, Fault> {
    let external = layer.map(parse_layer_source).transpose()?;
    let root_fault = |message| Fault {
        message,
        in_root: true,
    };
    let mut input = parse_text(source, config_path).map_err(root_fault)?;
    if let Value::Object(fields) = &mut input {
        fields.shift_remove("$schema");
    }
    let config = validate(&input, config_path).map_err(root_fault)?;
    let (Some(layer), Some(lists)) = (layer, external) else {
        return Ok(config);
    };
    merge(&mut input, lists);
    let context = format!("{config_path} with layer {}", layer.path);
    Ok(validate(&input, &context)?)
}

fn validate(input: &Value, context: &str) -> Result<Config, String> {
    define_config(input).map_err(|message| format!("invalid config in {context}: {message}"))
}

/// A layer's text parsed and validated on its own, the layer's path on any error.
fn parse_layer_source(layer: &LayerSource) -> Result<Map<String, Value>, String> {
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
