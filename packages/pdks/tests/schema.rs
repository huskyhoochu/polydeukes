//! Contract between `schema/polydeukes.schema.json` and the config loader of the built `pdks`.
//! Both sides are compared with the same constants, and both judge the same configs. A key or
//! reserved id that only the runtime gains is not detected, because no test here lists the
//! runtime's own set.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

use regress::Regex;
use serde_json::{Map, Value, json};

const RESERVED_IDS: [&str; 7] = [
    "self-mod",
    "shell-mod",
    "transcript-mod",
    "covenant-check",
    "shell-unjudgeable",
    "baseline",
    "policy-lock",
];

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// Every top-level config key with a minimal valid value.
fn top_level_samples() -> Value {
    json!({
        "$schema": "./polydeukes.schema.json",
        "protectedPaths": ["gate"],
        "adapters": { "team": {} },
        "memory": { "include": ["notes/*.md"] },
        "telemetry": { "logPath": "rows.log" },
        "disciplines": [draft("ordinary")],
        "sessionDisciplines": [session_entry("ordinary")],
        "witness": { "token": "open", "ttlMinutes": 1 },
    })
}

fn draft(id: &str) -> Value {
    json!({ "id": id, "why": "fixture", "draft": true })
}

/// A judged entry: the session list takes no drafts and needs an evidence channel such as `actor`.
fn session_entry(id: &str) -> Value {
    json!({
        "id": id,
        "declare": {
            "mechanism": "actor-scope",
            "scope": { "source": "command" },
            "extract": {
                "sub": [{ "op": "source", "of": "actor" }, { "op": "select", "path": "agentType" }],
            },
            "relate": [
                { "id": "main", "relation": { "op": "empty", "of": "sub" }, "message": "main only" },
            ],
        },
    })
}

fn schema() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schema/polydeukes.schema.json");
    let text = fs::read_to_string(path).expect("the config schema is readable");
    serde_json::from_str(&text).expect("the config schema is JSON")
}

struct Sandbox {
    dir: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "pdks-schema-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("the sandbox directory is creatable");
        Self { dir }
    }

    /// Loads `{ key: value }` as the whole config through `pdks explain`.
    fn load(&self, key: &str, value: &Value) -> Output {
        self.load_config(&json!({ key: value }))
    }

    fn load_config(&self, config: &Value) -> Output {
        fs::write(self.dir.join("polydeukes.config.json"), config.to_string())
            .expect("the config is writable");
        Command::new(env!("CARGO_BIN_EXE_pdks"))
            .arg("explain")
            .current_dir(&self.dir)
            .output()
            .expect("the pdks executable starts")
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).ok();
    }
}

fn assert_accepted(output: &Output, case: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{case}: {stderr}");
}

/// The refusal must name `subject`; exit 2 alone could come from an unrelated config error.
fn assert_refused(output: &Output, subject: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{subject}: {stderr}");
    assert!(stderr.contains(subject), "{subject}: {stderr}");
}

#[test]
fn schema_top_level_keys_are_exactly_the_runtime_keys() {
    // Catches: a key added to or dropped from the schema alone, or a schema that lets an editor
    // accept an unknown top-level key.
    let schema = schema();
    let properties: BTreeSet<&str> = schema
        .get("properties")
        .and_then(Value::as_object)
        .expect("the schema has top-level properties")
        .keys()
        .map(String::as_str)
        .collect();
    let samples = top_level_samples();
    let expected: BTreeSet<&str> = samples
        .as_object()
        .expect("the samples are an object")
        .keys()
        .map(String::as_str)
        .collect();

    assert_eq!(properties, expected);
    assert_eq!(schema.get("additionalProperties"), Some(&json!(false)));
}

#[test]
fn pdks_accepts_every_top_level_key() {
    // Catches: a key dropped from the runtime's accepted set.
    let sandbox = Sandbox::new();
    let samples = top_level_samples();
    for (key, value) in samples.as_object().expect("the samples are an object") {
        assert_accepted(&sandbox.load(key, value), key);
    }
}

#[test]
fn schema_reserves_exactly_the_runtime_discipline_ids() {
    // Catches: an id an editor accepts through the schema and `pdks` then refuses.
    let schema = schema();
    let reserved: BTreeSet<&str> = schema
        .pointer("/$defs/disciplineId/not/enum")
        .and_then(Value::as_array)
        .expect("the discipline id definition excludes an enum")
        .iter()
        .map(|id| id.as_str().expect("a reserved id is a string"))
        .collect();

    assert_eq!(reserved, BTreeSet::from(RESERVED_IDS));
}

#[test]
fn pdks_refuses_every_reserved_discipline_id_in_both_lists() {
    // Catches: a label dropped from the reserved set, or one list skipping the check. The
    // ordinary id proves that the entry's shape is not what the runtime refuses.
    let sandbox = Sandbox::new();
    let lists = [
        ("disciplines", draft as fn(&str) -> Value),
        ("sessionDisciplines", session_entry),
    ];
    for (list, entry) in lists {
        assert_accepted(&sandbox.load(list, &json!([entry("ordinary")])), list);
        for id in RESERVED_IDS {
            assert_refused(&sandbox.load(list, &json!([entry(id)])), id);
        }
    }
}

/// Whether `value` satisfies `schema` under JSON Schema Draft 2020-12, for the keywords the config
/// schema uses. Another keyword fails the test instead of being ignored.
#[expect(
    clippy::panic,
    reason = "a keyword this function cannot evaluate must fail the test"
)]
fn admits(root: &Value, schema: &Value, value: &Value) -> bool {
    let empty = Map::new();
    let schema = match schema {
        Value::Bool(admitted) => return *admitted,
        schema => schema
            .as_object()
            .expect("a schema is a boolean or an object"),
    };
    let named = schema
        .get("properties")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let fields = value.as_object();
    let items = value.as_array();
    schema.iter().all(|(keyword, rule)| {
        let rules = || rule.as_array().expect("the keyword takes a list").iter();
        let limit = || rule.as_f64().expect("the keyword takes a number");
        let at_least = |size: usize| u64::try_from(size).ok() >= rule.as_u64();
        match keyword.as_str() {
            "$schema" | "$defs" | "title" | "description" | "format" => true,
            "$ref" => {
                let pointer = rule.as_str().and_then(|target| target.strip_prefix('#'));
                let target = pointer.and_then(|pointer| root.pointer(pointer));
                admits(root, target.expect("the reference resolves"), value)
            }
            "type" => match rule.as_str().expect("the type is one name") {
                "object" => value.is_object(),
                "array" => value.is_array(),
                "string" => value.is_string(),
                "number" => value.is_number(),
                "boolean" => value.is_boolean(),
                other => panic!("the type {other} is not evaluated here"),
            },
            "const" => value == rule,
            "enum" => rules().any(|allowed| allowed == value),
            "not" => !admits(root, rule, value),
            "oneOf" => rules().filter(|rule| admits(root, rule, value)).count() == 1,
            "anyOf" => rules().any(|rule| admits(root, rule, value)),
            "required" => fields.is_none_or(|fields| {
                rules().all(|key| fields.contains_key(key.as_str().expect("a key is a string")))
            }),
            "properties" => fields.is_none_or(|fields| {
                named.iter().all(|(key, rule)| {
                    fields
                        .get(key)
                        .is_none_or(|value| admits(root, rule, value))
                })
            }),
            "additionalProperties" => fields.is_none_or(|fields| {
                fields
                    .iter()
                    .all(|(key, value)| named.contains_key(key) || admits(root, rule, value))
            }),
            "minProperties" => fields.is_none_or(|fields| at_least(fields.len())),
            "items" => items.is_none_or(|items| items.iter().all(|item| admits(root, rule, item))),
            "minItems" => items.is_none_or(|items| at_least(items.len())),
            "uniqueItems" => {
                let mut seen = Vec::new();
                !rule.as_bool().expect("the keyword takes a boolean")
                    || items.is_none_or(|items| {
                        items.iter().all(|item| {
                            let new = !seen.contains(&item);
                            seen.push(item);
                            new
                        })
                    })
            }
            "minLength" => value
                .as_str()
                .is_none_or(|text| at_least(text.chars().count())),
            "pattern" => {
                let source = rule.as_str().expect("a pattern is a string");
                let pattern = Regex::new(source).expect("the pattern compiles");
                value
                    .as_str()
                    .is_none_or(|text| pattern.find(text).is_some())
            }
            "minimum" => value.as_f64().is_none_or(|number| number >= limit()),
            "exclusiveMinimum" => value.as_f64().is_none_or(|number| number > limit()),
            other => panic!("the schema keyword {other} is not evaluated here"),
        }
    })
}

/// The schema and the built `pdks` both accept the config, or both refuse it.
fn assert_both(sandbox: &Sandbox, schema: &Value, config: &Value, accepted: bool) {
    let output = sandbox.load_config(config);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let expected = if accepted { 0 } else { 2 };
    assert_eq!(output.status.code(), Some(expected), "{config}: {stderr}");
    assert_eq!(admits(schema, schema, config), accepted, "schema: {config}");
}

/// A config of one entry with the id `probe` and the given keys.
fn entry(keys: &Value) -> Value {
    let mut fields = keys.as_object().expect("the entry is an object").clone();
    fields.insert("id".to_string(), json!("probe"));
    json!({ "disciplines": [fields] })
}

fn fixture(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(name);
    let text = fs::read_to_string(path).expect("the fixture is readable");
    serde_saphyr::from_str(&text).expect("the fixture is YAML")
}

#[test]
fn the_schema_and_pdks_accept_every_surface_recipe() {
    // Catches: a keyword, target or field an editor underlines although `pdks` judges by it. Each
    // recipe stands alone, so a failure names the entry.
    let (sandbox, schema) = (Sandbox::new(), schema());
    let recipes = fixture("surface/recipes.yaml");
    let entries = recipes
        .get("disciplines")
        .and_then(Value::as_array)
        .expect("the recipes are a discipline list");
    assert_eq!(entries.len(), 19);
    for recipe in entries {
        assert_both(&sandbox, &schema, &json!({ "disciplines": [recipe] }), true);
    }
    for case in ["minimal", "branches", "repo"] {
        let config = fixture(&format!("explain/{case}/polydeukes.config.yml"));
        assert_both(&sandbox, &schema, &config, true);
    }
}

#[test]
fn the_schema_and_pdks_accept_the_optional_forms_of_each_keyword() {
    // Catches: a form no recipe uses that only one side takes.
    let (sandbox, schema) = (Sandbox::new(), schema());
    let declared = session_entry("probe");
    for keys in [
        json!({ "forbid": { "command": { "pattern": ["a", "b"], "message": "m" } } }),
        json!({ "forbid": { "added": { "files": ["a"], "exclude": ["b"], "patterns": ["x"],
            "multiline": false, "ignoreComments": true, "message": "m" } } }),
        json!({ "forbid": { "added": { "files": "a", "patterns": "x", "message": "m" } } }),
        json!({ "forbid": { "path": { "files": "a", "exclude": "b", "pattern": "x", "message": "m" } } }),
        json!({ "forbid": { "actor": { "onCommand": "a", "actor": "*", "message": "m" } } }),
        json!({ "forbid": { "edit": { "files": "a", "exclude": "b", "message": "m" } } }),
        json!({ "requireBefore": { "onCommand": ["a"], "require": [
            { "anyOf": [{ "command": "x" }, { "read": "y" }, { "tool": "z" }], "message": "m" },
            { "read": r"price\$", "message": "m" },
        ] } }),
        json!({ "keepLines": { "files": "a", "exclude": ["b"], "pattern": "x", "message": "m" } }),
        json!({ "requireCompanion": { "files": "a", "exclude": "b",
            "pair": { "left": "(a)", "right": "(b)" } } }),
        json!({ "requireCompanion": { "files": "a", "message": "m",
            "pair": { "left": "(a)", "right": "(b)" } } }),
        json!({ "matchJson": { "files": ["a"], "message": "m",
            "left": { "file": "a", "path": "x" }, "right": { "file": "b", "path": "y" } } }),
        json!({ "declare": declared.get("declare"), "locked": true }),
        json!({ "why": "w", "draft": true, "locked": true }),
    ] {
        assert_both(&sandbox, &schema, &entry(&keys), true);
    }
}

#[test]
fn the_schema_and_pdks_refuse_a_malformed_surface_entry() {
    // Catches: a constraint of the surface compiler the schema misses, so an editor shows no fault
    // in a config that `pdks` refuses to load.
    let (sandbox, schema) = (Sandbox::new(), schema());
    let keep = json!({ "files": "a", "pattern": "x", "message": "m" });
    let command = json!({ "pattern": "x", "message": "m" });
    let sides = json!({ "left": "(a)", "right": "(b)" });
    for keys in [
        json!({}),
        json!({ "why": "w" }),
        json!({ "keepLines": keep, "forbid": { "command": command } }),
        json!({ "keepLines": keep, "declare": session_entry("probe").get("declare") }),
        json!({ "keepLines": keep, "draft": true, "why": "w" }),
        json!({ "keepLines": keep, "enforce": "warn" }),
        json!({ "forbid": {} }),
        json!({ "forbid": { "command": command, "path": keep } }),
        json!({ "forbid": { "commands": command } }),
        json!({ "forbid": { "command": { "pattern": "x" } } }),
        json!({ "forbid": { "command": { "pattern": [], "message": "m" } } }),
        json!({ "forbid": { "command": { "pattern": ["x", ""], "message": "m" } } }),
        json!({ "forbid": { "command": { "files": "a", "pattern": "x", "message": "m" } } }),
        json!({ "forbid": { "added": { "files": "a", "message": "m" } } }),
        json!({ "forbid": { "added": { "files": "a", "pattern": "x", "patterns": "y", "message": "m" } } }),
        json!({ "forbid": { "added": { "files": "a", "pattern": "x", "multiline": true,
            "ignoreComments": true, "message": "m" } } }),
        json!({ "forbid": { "added": { "files": "a", "pattern": "x", "multiline": "yes", "message": "m" } } }),
        json!({ "forbid": { "path": { "files": "a", "pattern": ["x"], "message": "m" } } }),
        json!({ "forbid": { "actor": { "actor": "*", "message": "m" } } }),
        json!({ "forbid": { "actor": { "files": "a", "onCommand": "b", "actor": "*", "message": "m" } } }),
        json!({ "forbid": { "actor": { "files": "a", "exclude": "b", "actor": "*", "message": "m" } } }),
        json!({ "forbid": { "edit": { "files": "a", "allowActor": "", "message": "m" } } }),
        json!({ "requireBefore": { "files": "a", "require": [], "message": "m" } }),
        json!({ "requireBefore": { "require": [{ "tool": "x" }], "message": "m" } }),
        json!({ "requireBefore": { "files": "a", "onCommand": "b", "require": [{ "tool": "x" }], "message": "m" } }),
        json!({ "requireBefore": { "files": "a", "require": [{ "message": "m" }], "message": "m" } }),
        json!({ "requireBefore": { "files": "a", "require": [{ "tool": "x", "read": "y" }], "message": "m" } }),
        json!({ "requireBefore": { "files": "a", "require": [{ "tool": "x", "message": "m" }, { "tool": "y" }] } }),
        json!({ "requireBefore": { "files": "a", "require": [{ "read": "^x" }], "message": "m" } }),
        json!({ "requireBefore": { "files": "a", "require": [{ "read": "x$" }], "message": "m" } }),
        json!({ "requireBefore": { "files": "a", "message": "m",
            "require": [{ "anyOf": [{ "tool": "x", "message": "m" }] }] } }),
        json!({ "requireBefore": { "files": "a", "message": "m",
            "require": [{ "anyOf": [{ "anyOf": [{ "tool": "x" }] }] }] } }),
        json!({ "keepLines": { "files": "a", "message": "m" } }),
        json!({ "requireCompanion": { "files": "a" } }),
        json!({ "requireCompanion": { "files": "a", "pair": { "left": "(a)" } } }),
        json!({ "requireCompanion": { "files": "a", "pair": sides, "message": { "left": "m" } } }),
        json!({ "requireCompanion": { "files": "a", "pair": sides, "message": ["m"] } }),
        json!({ "matchJson": { "left": { "file": "a", "path": "x" }, "message": "m" } }),
        json!({ "matchJson": { "left": { "file": "a" }, "right": { "file": "b", "path": "y" }, "message": "m" } }),
        json!({ "matchJson": { "exclude": "c", "message": "m",
            "left": { "file": "a", "path": "x" }, "right": { "file": "b", "path": "y" } } }),
    ] {
        assert_both(&sandbox, &schema, &entry(&keys), false);
    }
}

#[test]
fn the_schema_and_pdks_take_only_session_entries_in_the_session_list() {
    // Catches: a keyword without session evidence that an editor lets through in the session
    // list, or one that reads session evidence and is underlined there. Each refused entry loads
    // from `disciplines`, so its list is what is refused.
    let (sandbox, schema) = (Sandbox::new(), schema());
    let command = json!({ "pattern": "x", "message": "m" });
    let lines = json!({ "files": "a", "pattern": "x", "message": "m" });
    let require = json!([{ "tool": "x" }]);
    let cases = [
        (
            json!({ "declare": session_entry("probe").get("declare") }),
            true,
        ),
        (json!({ "forbid": { "command": command } }), true),
        (
            json!({ "forbid": { "actor": { "files": "a", "actor": "*", "message": "m" } } }),
            true,
        ),
        (
            json!({ "forbid": { "actor": { "onCommand": "a", "actor": "x", "message": "m" } } }),
            true,
        ),
        (
            json!({ "forbid": { "edit": { "files": "a", "message": "m" } } }),
            true,
        ),
        (
            json!({ "forbid": { "edit": { "files": "a", "allowActor": "x", "message": "m" } } }),
            true,
        ),
        (
            json!({ "requireBefore": { "files": "a", "require": require, "message": "m" } }),
            true,
        ),
        (
            json!({ "requireBefore": { "onCommand": "a", "require": require, "message": "m" } }),
            true,
        ),
        (json!({ "forbid": { "added": lines } }), false),
        (json!({ "forbid": { "path": lines } }), false),
        (json!({ "keepLines": lines }), false),
        (
            json!({ "requireCompanion": { "files": "a", "pair": { "left": "(a)", "right": "(b)" } } }),
            false,
        ),
        (
            json!({ "matchJson": { "message": "m",
            "left": { "file": "a", "path": "x" }, "right": { "file": "b", "path": "y" } } }),
            false,
        ),
        (json!({ "why": "w", "draft": true }), false),
    ];
    for (keys, accepted) in cases {
        let config = entry(&keys);
        assert_both(&sandbox, &schema, &config, true);
        let moved = json!({ "sessionDisciplines": config.get("disciplines") });
        assert_both(&sandbox, &schema, &moved, accepted);
    }
}

#[test]
fn the_schema_and_pdks_take_a_boolean_lock_on_each_item() {
    // Catches: a block or entry kind that lacks the lock on one side, or a lock of another type
    // that an editor lets through.
    let (sandbox, schema) = (Sandbox::new(), schema());
    let keep = json!({ "files": "a", "pattern": "x", "message": "m" });
    let configs = |locked: &Value| {
        [
            entry(&json!({ "keepLines": keep, "locked": locked })),
            entry(&json!({ "draft": true, "why": "w", "locked": locked })),
            json!({ "witness": { "token": "open", "ttlMinutes": 1, "locked": locked } }),
            json!({ "protectedPaths": { "paths": ["gate"], "locked": locked } }),
            json!({ "telemetry": { "locked": locked } }),
            json!({ "adapters": { "team": {}, "locked": locked } }),
            json!({ "memory": { "include": ["notes/*.md"], "locked": locked } }),
        ]
    };
    for locked in [json!(true), json!(false)] {
        for config in configs(&locked) {
            assert_both(&sandbox, &schema, &config, true);
        }
    }
    for locked in [json!("true"), json!(1), json!(null), json!({})] {
        for config in configs(&locked) {
            assert_both(&sandbox, &schema, &config, false);
        }
    }
    for config in [
        json!({ "protectedPaths": { "paths": ["gate"] } }),
        json!({ "protectedPaths": ["gate"] }),
    ] {
        assert_both(&sandbox, &schema, &config, true);
    }
    for config in [
        json!({ "protectedPaths": { "locked": true } }),
        json!({ "protectedPaths": { "paths": ["gate"], "reason": "r" } }),
        json!({ "protectedPaths": { "paths": [""] } }),
        json!({ "adapters": { "team": true } }),
        json!({ "delegation": { "path": "disciplines.yaml" } }),
    ] {
        assert_both(&sandbox, &schema, &config, false);
    }
}
