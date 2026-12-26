//! Contract between `schema/polydeukes.schema.json` and the config loader of the built `pdks`.
//! Both sides are compared with the same constants. A key or reserved id that only the runtime
//! gains is not detected, because no test here lists the runtime's own set.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Value, json};

const RESERVED_IDS: [&str; 6] = [
    "self-mod",
    "shell-mod",
    "transcript-mod",
    "covenant-check",
    "shell-unjudgeable",
    "baseline",
];

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// Every top-level config key with a minimal valid value.
fn top_level_samples() -> Value {
    json!({
        "$schema": "./polydeukes.schema.json",
        "delegation": { "mode": "review", "path": "layer.yaml" },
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
        fs::write(dir.join("layer.yaml"), "disciplines: []\n").expect("the layer is writable");
        Self { dir }
    }

    /// Loads `{ key: value }` as the whole config through `pdks explain`.
    fn load(&self, key: &str, value: &Value) -> Output {
        fs::write(
            self.dir.join("polydeukes.config.json"),
            json!({ key: value }).to_string(),
        )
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
