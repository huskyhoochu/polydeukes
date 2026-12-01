#![expect(
    clippy::indexing_slicing,
    reason = "serde_json::Value and row field indexing fail loudly in test assertions"
)]
// Process-level tests of `subset` and `equal` relations through `pdks covenant check`.

use std::fmt::Write as _;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Value, json};

const PDKS: &str = env!("CARGO_BIN_EXE_pdks");

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct Sandbox {
    dir: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "pdks-relations-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("the sandbox directory is creatable");
        Self { dir }
    }

    fn write(&self, rel_path: &str, content: &str) {
        let path = self.dir.join(rel_path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("parent directory is creatable");
        }
        fs::write(path, content).expect("the sandbox file is writable");
    }

    fn check(&self, stdin: &str) -> Output {
        let mut child = Command::new(PDKS)
            .args(["covenant", "check", "--enforce", "block"])
            .current_dir(&self.dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the pdks executable starts");
        child
            .stdin
            .take()
            .expect("stdin is piped")
            .write_all(stdin.as_bytes())
            .expect("stdin is writable");
        child.wait_with_output().expect("the pdks executable exits")
    }

    fn roi_rows(&self) -> Vec<(String, String, String, Option<Value>)> {
        fs::read_to_string(self.dir.join(".polydeukes/roi.log"))
            .expect("roi.log exists")
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| {
                let cols: Vec<&str> = line.split('\t').collect();
                assert!(cols.len() >= 4, "unexpected telemetry row: {line}");
                let details = cols.get(4).map(|raw| {
                    serde_json::from_str::<Value>(raw).expect("telemetry details are valid JSON")
                });
                (
                    cols[1].to_owned(),
                    cols[2].to_owned(),
                    cols[3].to_owned(),
                    details,
                )
            })
            .collect()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "temp-dir removal is best effort"
        )]
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn out(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn err(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn write_call(path: &str, post: &str) -> String {
    json!({
        "toolCalls": [
            {
                "name": "Write",
                "fileChange": {
                    "kind": "create",
                    "path": path,
                    "post": post,
                }
            }
        ],
        "subagentSpawns": [],
        "userMessages": []
    })
    .to_string()
}

fn subset_lines_config(id: &str) -> String {
    format!(
        "disciplines:\n\
         \x20 - id: \"{id}\"\n\
         \x20   enforce: block\n\
         \x20   declare:\n\
         \x20     mechanism: \"controlled-vocabulary\"\n\
         \x20     sources:\n\
         \x20       vocab: {{ file: \"vocab.txt\" }}\n\
         \x20     extract:\n\
         \x20       used:\n\
         \x20         - {{ op: \"source\", of: \"post\" }}\n\
         \x20         - {{ op: \"lines\" }}\n\
         \x20       allowed:\n\
         \x20         - {{ op: \"source\", of: \"vocab\" }}\n\
         \x20         - {{ op: \"lines\" }}\n\
         \x20     relate:\n\
         \x20       - id: \"in-vocabulary\"\n\
         \x20         relation: {{ op: \"subset\", of: \"used\", in: \"allowed\" }}\n\
         \x20         message: \"'{{value}}' is not allowed\"\n"
    )
}

#[test]
fn subset_preserves_non_alphabetical_input_order_and_duplicate_missing_items() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "polydeukes.config.yaml",
        &subset_lines_config("ordered-subset"),
    );
    sandbox.write("vocab.txt", "gamma\nalpha\nbeta\n");

    let broken = sandbox.check(&write_call(
        "src/check.txt",
        "alpha\nzulu\nbeta\nyankee\nzulu\nxray\n",
    ));
    // Catches: sorting witnesses alphabetically, deduplicating repeated missing entries in `of`,
    // or dropping the `(+N)` count suffix from stderr.
    assert_eq!(broken.status.code(), Some(2), "stderr: {}", err(&broken));
    assert_eq!(out(&broken), "");
    assert!(
        err(&broken).contains(
            "discipline 'ordered-subset' broken on src/check.txt: 'zulu' is not allowed (+3)"
        ),
        "stderr: {}",
        err(&broken)
    );

    let passed = sandbox.check(&write_call("src/held.txt", "beta\nalpha\n"));
    assert_eq!(passed.status.code(), Some(0), "stderr: {}", err(&passed));
    assert_eq!(out(&passed), "");
    assert_eq!(err(&passed), "");

    let rows = sandbox.roi_rows();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, "blocked");
    assert_eq!(rows[0].1, "ordered-subset");
    assert_eq!(rows[0].2, "src/check.txt");
    assert_eq!(
        rows[0].3,
        Some(json!([{
            "id": "in-vocabulary",
            "witnesses": [
                {"key": "2", "value": "zulu"},
                {"key": "4", "value": "yankee"},
                {"key": "5", "value": "zulu"},
                {"key": "6", "value": "xray"}
            ],
            "total": 4
        }]))
    );
    assert_eq!(
        rows[1],
        (
            "passed".to_owned(),
            "ordered-subset".to_owned(),
            "src/held.txt".to_owned(),
            None
        )
    );
}

#[test]
fn equal_orders_all_left_witnesses_before_all_right_witnesses_and_retains_duplicates() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "polydeukes.config.yaml",
        "disciplines:\n\
         \x20 - id: \"line-parity\"\n\
         \x20   enforce: block\n\
         \x20   declare:\n\
         \x20     mechanism: \"pairing\"\n\
         \x20     sources:\n\
         \x20       leftSide: { file: \"left.txt\" }\n\
         \x20       rightSide: { file: \"right.txt\" }\n\
         \x20     extract:\n\
         \x20       leftLines:\n\
         \x20         - { op: \"source\", of: \"leftSide\" }\n\
         \x20         - { op: \"lines\" }\n\
         \x20       rightLines:\n\
         \x20         - { op: \"source\", of: \"rightSide\" }\n\
         \x20         - { op: \"lines\" }\n\
         \x20     relate:\n\
         \x20       - id: \"parity\"\n\
         \x20         relation: { op: \"equal\", of: [\"leftLines\", \"rightLines\"] }\n\
         \x20         messageBySide:\n\
         \x20           left: \"left-only '{value}'\"\n\
         \x20           right: \"right-only '{value}'\"\n",
    );
    sandbox.write(
        "right.txt",
        "shared-2\nright-omega\nshared-1\nright-beta\nright-omega\n",
    );

    let broken = sandbox.check(&write_call(
        "left.txt",
        "shared-1\nleft-zeta\nshared-2\nleft-alpha\nleft-zeta\n",
    ));
    // Catches: interleaving left and right witnesses, reordering either side, dropping duplicate
    // mismatches, or omitting the `side` tag.
    assert_eq!(broken.status.code(), Some(2), "stderr: {}", err(&broken));
    assert_eq!(out(&broken), "");
    assert!(
        err(&broken)
            .contains("discipline 'line-parity' broken on left.txt: left-only 'left-zeta' (+5)"),
        "stderr: {}",
        err(&broken)
    );

    let passed = sandbox.check(&write_call(
        "left.txt",
        "shared-1\nright-beta\nshared-2\nright-omega\nshared-1\n",
    ));
    assert_eq!(passed.status.code(), Some(0), "stderr: {}", err(&passed));
    assert_eq!(out(&passed), "");
    assert_eq!(err(&passed), "");

    let rows = sandbox.roi_rows();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, "blocked");
    assert_eq!(rows[0].1, "line-parity");
    assert_eq!(rows[0].2, "left.txt");
    assert_eq!(
        rows[0].3,
        Some(json!([{
            "id": "parity",
            "witnesses": [
                {"key": "2", "value": "left-zeta", "side": "left"},
                {"key": "4", "value": "left-alpha", "side": "left"},
                {"key": "5", "value": "left-zeta", "side": "left"},
                {"key": "2", "value": "right-omega", "side": "right"},
                {"key": "4", "value": "right-beta", "side": "right"},
                {"key": "5", "value": "right-omega", "side": "right"}
            ],
            "total": 6
        }]))
    );
    assert_eq!(
        rows[1],
        (
            "passed".to_owned(),
            "line-parity".to_owned(),
            "left.txt".to_owned(),
            None
        )
    );
}

#[test]
fn subset_treats_reordered_json_object_keys_as_equivalent_and_rejects_value_diffs() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "polydeukes.config.yaml",
        "disciplines:\n\
         \x20 - id: \"json-subset\"\n\
         \x20   enforce: block\n\
         \x20   declare:\n\
         \x20     mechanism: \"controlled-vocabulary\"\n\
         \x20     sources:\n\
         \x20       allowedObjects: { file: \"allowed.json\" }\n\
         \x20     extract:\n\
         \x20       used:\n\
         \x20         - { op: \"source\", of: \"post\" }\n\
         \x20         - { op: \"json\" }\n\
         \x20         - { op: \"items\" }\n\
         \x20       allowed:\n\
         \x20         - { op: \"source\", of: \"allowedObjects\" }\n\
         \x20         - { op: \"json\" }\n\
         \x20         - { op: \"items\" }\n\
         \x20     relate:\n\
         \x20       - id: \"known-object\"\n\
         \x20         relation: { op: \"subset\", of: \"used\", in: \"allowed\" }\n\
         \x20         message: \"unexpected {value}\"\n",
    );
    sandbox.write(
        "allowed.json",
        r#"[{"a":1,"b":{"x":10,"y":20},"tags":["p","q"]},{"c":true,"d":null}]"#,
    );

    let reordered = sandbox.check(&write_call(
        "src/ok.json",
        r#"[{"b":{"y":20,"x":10},"tags":["p","q"],"a":1},{"d":null,"c":true}]"#,
    ));
    // Catches: comparing JSON objects by insertion-ordered serialization so equivalent objects
    // with different key orders falsely break.
    assert_eq!(
        reordered.status.code(),
        Some(0),
        "stderr: {}",
        err(&reordered)
    );
    assert_eq!(out(&reordered), "");
    assert_eq!(err(&reordered), "");

    let mismatched = sandbox.check(&write_call(
        "src/mismatch.json",
        r#"[{"b":{"y":20,"x":99},"tags":["p","q"],"a":1},{"b":{"y":20,"x":10},"tags":["q","p"],"a":1}]"#,
    ));
    // Catches: flattening arrays or ignoring nested field values during object canonicalization.
    assert_eq!(
        mismatched.status.code(),
        Some(2),
        "stderr: {}",
        err(&mismatched)
    );
    assert_eq!(out(&mismatched), "");

    let rows = sandbox.roi_rows();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        (
            "passed".to_owned(),
            "json-subset".to_owned(),
            "src/ok.json".to_owned(),
            None
        )
    );
    assert_eq!(rows[1].0, "blocked");
    assert_eq!(rows[1].1, "json-subset");
    assert_eq!(rows[1].2, "src/mismatch.json");
    let details = rows[1]
        .3
        .as_ref()
        .expect("blocked row carries witness details");
    assert_eq!(details[0]["total"], json!(2));
    assert_eq!(details[0]["witnesses"][0]["key"], json!("0"));
    assert_eq!(details[0]["witnesses"][1]["key"], json!("1"));
}

#[test]
fn subset_over_large_line_set_preserves_witness_order_and_duplicates() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "polydeukes.config.yaml",
        &subset_lines_config("bulk-subset"),
    );

    let total_entries = 6_500usize;
    let mut vocab = String::new();
    for i in 0..total_entries {
        writeln!(vocab, "entry-{i:04}").expect("writing to String never fails");
    }
    sandbox.write("vocab.txt", &vocab);

    let mut post_broken = String::new();
    for step in 0..total_entries {
        if step == 1000 || step == 6000 {
            post_broken.push_str("missing-zeta\n");
        } else if step == 3500 {
            post_broken.push_str("missing-alpha\n");
        }
        let rev = total_entries - 1 - step;
        writeln!(post_broken, "entry-{rev:04}").expect("writing to String never fails");
    }

    let broken = sandbox.check(&write_call("src/bulk.txt", &post_broken));
    // Catches: losing witness positions, input ordering, or duplicates across multi-digit line
    // keys on a multi-thousand-line input.
    assert_eq!(broken.status.code(), Some(2), "stderr: {}", err(&broken));
    assert_eq!(out(&broken), "");
    assert!(
        err(&broken).contains(
            "discipline 'bulk-subset' broken on src/bulk.txt: 'missing-zeta' is not allowed (+2)"
        ),
        "stderr: {}",
        err(&broken)
    );

    let mut post_ok = String::new();
    for step in 0..total_entries {
        let rev = total_entries - 1 - step;
        writeln!(post_ok, "entry-{rev:04}").expect("writing to String never fails");
    }
    let passed = sandbox.check(&write_call("src/bulk-ok.txt", &post_ok));
    assert_eq!(passed.status.code(), Some(0), "stderr: {}", err(&passed));
    assert_eq!(out(&passed), "");
    assert_eq!(err(&passed), "");

    let rows = sandbox.roi_rows();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, "blocked");
    assert_eq!(rows[0].1, "bulk-subset");
    assert_eq!(rows[0].2, "src/bulk.txt");
    assert_eq!(
        rows[0].3,
        Some(json!([{
            "id": "in-vocabulary",
            "witnesses": [
                {"key": "1001", "value": "missing-zeta"},
                {"key": "3502", "value": "missing-alpha"},
                {"key": "6003", "value": "missing-zeta"}
            ],
            "total": 3
        }]))
    );
    assert_eq!(
        rows[1],
        (
            "passed".to_owned(),
            "bulk-subset".to_owned(),
            "src/bulk-ok.txt".to_owned(),
            None
        )
    );
}

#[test]
fn subset_handles_empty_of_and_empty_within_boundaries() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "polydeukes.config.yaml",
        &subset_lines_config("empty-bounds"),
    );
    sandbox.write("vocab.txt", "alpha\nbeta\n");

    let empty_of = sandbox.check(&write_call("src/empty.txt", ""));
    // Catches: rejecting an empty `of` extraction as a false failure instead of passing vacuously.
    assert_eq!(
        empty_of.status.code(),
        Some(0),
        "stderr: {}",
        err(&empty_of)
    );
    assert_eq!(out(&empty_of), "");
    assert_eq!(err(&empty_of), "");

    sandbox.write("vocab.txt", "");
    let empty_within = sandbox.check(&write_call("src/no-vocab.txt", "zulu\nalpha\nzulu\n"));
    // Catches: short-circuiting when `within` is empty instead of reporting every item of `of` in
    // order with duplicates retained.
    assert_eq!(
        empty_within.status.code(),
        Some(2),
        "stderr: {}",
        err(&empty_within)
    );
    assert_eq!(out(&empty_within), "");
    assert!(
        err(&empty_within).contains(
            "discipline 'empty-bounds' broken on src/no-vocab.txt: 'zulu' is not allowed (+2)"
        ),
        "stderr: {}",
        err(&empty_within)
    );

    let both_empty = sandbox.check(&write_call("src/both-empty.txt", ""));
    assert_eq!(
        both_empty.status.code(),
        Some(0),
        "stderr: {}",
        err(&both_empty)
    );
    assert_eq!(out(&both_empty), "");
    assert_eq!(err(&both_empty), "");

    let rows = sandbox.roi_rows();
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[0],
        (
            "passed".to_owned(),
            "empty-bounds".to_owned(),
            "src/empty.txt".to_owned(),
            None
        )
    );
    assert_eq!(rows[1].0, "blocked");
    assert_eq!(rows[1].1, "empty-bounds");
    assert_eq!(rows[1].2, "src/no-vocab.txt");
    assert_eq!(
        rows[1].3,
        Some(json!([{
            "id": "in-vocabulary",
            "witnesses": [
                {"key": "1", "value": "zulu"},
                {"key": "2", "value": "alpha"},
                {"key": "3", "value": "zulu"}
            ],
            "total": 3
        }]))
    );
    assert_eq!(
        rows[2],
        (
            "passed".to_owned(),
            "empty-bounds".to_owned(),
            "src/both-empty.txt".to_owned(),
            None
        )
    );
}
