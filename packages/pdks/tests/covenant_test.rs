use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Value, json};

const CONFIG: &str = "polydeukes.config.yaml";
const CANDIDATE: &str = "candidate.yaml";
const CASES: &str = "cases.json";
const ID: &str = "no-new-todo-lines";
const PATH: &str = "src/example.rs";
const PRE: &str = "// TODO: existing\n";
const SET_CONFIG: &str = r#"
disciplines:
  - id: "no-new-todo-lines"
    why: "Resolve TODOs before adding source lines."
    enforce: advise
    declare:
      mechanism: "added-only"
      scope: { source: "target.path", include: ["^src/"] }
      supply: { pre: "empty", post: "empty" }
      extract:
        before:
          - { op: "source", of: "pre" }
          - { op: "lines" }
          - { op: "keyByPattern", re: "(.*TODO.*)" }
        after:
          - { op: "source", of: "post" }
          - { op: "lines" }
          - { op: "keyByPattern", re: "(.*TODO.*)" }
        added:
          - { op: "onlyIn", of: "after", notIn: "before" }
      relate:
        - id: "nothing-added"
          relation: { op: "empty", of: "added" }
          message: "Resolve this TODO: {value}"
"#;

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "pdks-covenant-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).expect("the sandbox directory is creatable");
        Self(dir)
    }

    fn write(&self, path: &str, content: &str) {
        fs::write(self.0.join(path), content).expect("the sandbox file is writable");
    }

    fn run(&self, config: &str, id: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_pdks"))
            .args(["covenant", "test", config, id, CASES])
            .current_dir(&self.0)
            .env_remove("POLYDEUKES_TELEMETRY_PATH")
            .output()
            .expect("the pdks executable starts")
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "temp-dir removal is best effort"
        )]
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn edit(name: &str, path: &str, post: &str, expected: &str) -> Value {
    json!({"name": name, "path": path, "pre": PRE, "post": post, "expected": expected})
}

fn row(name: &str, expected: &str, actual: &str, matched: bool) -> Value {
    json!({"name": name, "expected": expected, "actual": actual, "match": matched})
}

fn assert_rows(output: &Output, code: i32, expected: &Value) {
    assert_eq!(
        output.status.code(),
        Some(code),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty(), "{output:?}");
    let actual: Value = serde_json::from_slice(&output.stdout).expect("stdout is a JSON report");
    assert_eq!(&actual, expected);
}

fn assert_error(output: &Output, code: i32, input: &str) {
    assert_eq!(output.status.code(), Some(code), "{input}: {output:?}");
    assert!(output.stdout.is_empty(), "{input}: {output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .lines()
            .any(|line| !line.trim().is_empty() && !line.trim_start().starts_with("usage:")),
        "{input}: {output:?}"
    );
}

#[test]
fn compares_full_edits_against_live_and_candidate_configs() {
    for name in ["covenant-check.md", "covenant-check.ko.md"] {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/reference/cli")
            .join(name);
        let guide = fs::read_to_string(path).expect("CLI guide exists");
        let section = guide
            .split_once("<a id=\"covenant-test\"></a>")
            .expect("local cases section")
            .1;
        let block = |fence: &str| {
            section
                .split_once(fence)
                .and_then(|(_, text)| text.split_once("```"))
                .expect("complete example")
                .0
        };
        compare_configs(block("```yaml\n"), block("```json\n"));
    }
}

fn compare_configs(config: &str, cases: &str) {
    let repo = Sandbox::new();
    let candidate = config.replace("enforce: advise", "enforce: block");
    repo.write(CONFIG, config);
    repo.write(CANDIDATE, &candidate);
    fs::create_dir(repo.0.join(".polydeukes")).expect("local state directory is creatable");
    let log = "2026-01-01T00:00:00.000Z\tpassed\tno-new-todo-lines\tsrc/example.rs\n";
    let baseline = "{\"entries\":{}}\n";
    repo.write(".polydeukes/roi.log", log);
    repo.write(".polydeukes/baseline.json", baseline);
    repo.write(CASES, cases);
    assert_rows(
        &repo.run(CONFIG, ID),
        0,
        &json!([
            row("keep", "passed", "passed", true),
            row("repeat", "advised", "advised", true),
            row("replace", "advised", "advised", true),
            row("add", "advised", "advised", true)
        ]),
    );
    assert_rows(
        &repo.run(CANDIDATE, ID),
        1,
        &json!([
            row("keep", "passed", "passed", true),
            row("repeat", "advised", "blocked", false),
            row("replace", "advised", "blocked", false),
            row("add", "advised", "blocked", false)
        ]),
    );
    for (path, original) in [
        (CONFIG, config),
        (CANDIDATE, candidate.as_str()),
        (".polydeukes/roi.log", log),
        (".polydeukes/baseline.json", baseline),
    ] {
        assert_eq!(
            fs::read(repo.0.join(path)).expect(path),
            original.as_bytes()
        );
    }
}

#[test]
fn without_count_a_repeat_passes_only_when_the_original_is_in_the_input() {
    let repo = Sandbox::new();
    repo.write(CONFIG, SET_CONFIG);
    repo.write(
        CASES,
        &json!([edit("repeat", PATH, &PRE.repeat(2), "passed")]).to_string(),
    );
    assert_rows(
        &repo.run(CONFIG, ID),
        0,
        &json!([row("repeat", "passed", "passed", true)]),
    );

    // The original is context, so the diff supplies only the added copy.
    repo.write(
        "change.diff",
        &format!(
            "diff --git a/{PATH} b/{PATH}\n--- a/{PATH}\n+++ b/{PATH}\n@@ -1 +1,2 @@\n {PRE}+{PRE}"
        ),
    );
    let output = Command::new(env!("CARGO_BIN_EXE_pdks"))
        .args(["covenant", "check", "--diff"])
        .current_dir(&repo.0)
        .env_remove("POLYDEUKES_TELEMETRY_PATH")
        .stdin(fs::File::open(repo.0.join("change.diff")).expect("diff exists"))
        .output()
        .expect("the pdks executable starts");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let log = fs::read_to_string(repo.0.join(".polydeukes/roi.log")).expect("diff judgment");
    assert!(log.contains(&format!("\tadvised\t{ID}\t{PATH}\t")), "{log}");
}

#[test]
fn reports_an_out_of_scope_edit_as_unmatched() {
    // Treating a scope miss as passed hides whether the declaration ran.
    let repo = Sandbox::new();
    let unrelated = SET_CONFIG.replace(ID, "other").replace("^src/", "^docs/");
    let config = format!(
        "{}{}\nprotectedPaths: [docs/example.md]\n",
        unrelated,
        SET_CONFIG
            .split_once("disciplines:")
            .expect("fixture list")
            .1
    );
    repo.write(CONFIG, &config);
    repo.write(
        CASES,
        &json!([edit(
            "outside",
            "docs/example.md",
            "// TODO: new\n",
            "unmatched"
        )])
        .to_string(),
    );
    assert_rows(
        &repo.run(CONFIG, ID),
        0,
        &json!([row("outside", "unmatched", "unmatched", true)]),
    );
}

#[test]
fn rejects_invalid_input_without_a_report() {
    // A malformed later case must fail validation before any row is published.
    let repo = Sandbox::new();
    repo.write(CONFIG, SET_CONFIG);
    assert_error(&repo.run(CONFIG, ID), 2, "missing cases file");
    for cases in ["[", "[]", "{}", "[{}]"] {
        repo.write(CASES, cases);
        assert_error(&repo.run(CONFIG, ID), 2, cases);
    }
    let valid = edit("valid", PATH, PRE, "passed");
    for invalid in [
        valid.clone(),
        edit(" ", PATH, PRE, "passed"),
        edit("escape", "../example.rs", PRE, "passed"),
        edit("absolute", "/src/example.rs", PRE, "passed"),
        edit("directory", "src/", PRE, "passed"),
        edit("empty", "", PRE, "passed"),
        json!({"name":"type","path":PATH,"pre":null,"post":PRE,"expected":"passed"}),
        edit("unknown", PATH, PRE, "pass"),
        json!({"name": "extra", "path": PATH, "pre": PRE, "post": PRE, "expected": "passed", "other": true}),
    ] {
        repo.write(CASES, &json!([valid, invalid]).to_string());
        assert_error(&repo.run(CONFIG, ID), 2, &invalid.to_string());
    }

    assert_error(
        &repo.run(CONFIG, "missing"),
        2,
        "invalid cases precede lookup",
    );
    assert!(!repo.0.join(".polydeukes").exists());
    repo.write(CASES, &json!([valid]).to_string());
    assert_error(&repo.run(CONFIG, ""), 2, "empty id");
    assert_error(&repo.run(CANDIDATE, ID), 2, "missing explicit config");
    repo.write(CANDIDATE, "disciplines: [");
    assert_error(&repo.run(CANDIDATE, ID), 2, "invalid explicit config");
}

#[test]
fn reports_missing_and_draft_ids_as_unavailable() {
    // A valid case with an inactive ID takes the lookup error path.
    let repo = Sandbox::new();
    repo.write(
        CONFIG,
        &format!(
            "{SET_CONFIG}  - id: planned\n    why: \"A future discipline.\"\n    draft: true\n"
        ),
    );
    repo.write(
        CASES,
        &json!([edit("keep", PATH, PRE, "passed")]).to_string(),
    );
    for id in ["missing", "planned"] {
        assert_error(&repo.run(CONFIG, id), 3, id);
    }
}

fn fixture_config(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/covenant/declare")
        .join(name);
    let fixture: Value =
        serde_json::from_slice(&fs::read(path).expect("fixture exists")).expect("fixture is JSON");
    fixture
        .get("tree")
        .and_then(|tree| tree.get(CONFIG))
        .expect("fixture supplies a config")
        .to_string()
}

#[test]
fn only_the_selected_shared_declaration_can_answer() {
    let repo = Sandbox::new();
    repo.write(
        CONFIG,
        &fixture_config("unattended-witness-reads-change.json"),
    );
    repo.write(
        CASES,
        &json!([
            edit("open", "lib/a", "TODO allow-todo", "witnessed"),
            edit("closed", "lib/a", "TODO", "blocked")
        ])
        .to_string(),
    );
    assert_rows(
        &repo.run(CONFIG, "no-todo"),
        0,
        &json!([
            row("open", "witnessed", "witnessed", true),
            row("closed", "blocked", "blocked", true)
        ]),
    );
    repo.write(CONFIG, &fixture_config("source-command.json"));
    assert_error(&repo.run(CONFIG, "no-hard-reset"), 3, "session entry");
    assert!(!repo.0.join(".polydeukes").exists());
}

#[test]
fn file_bindings_use_the_edit_without_reading_the_tree() {
    let repo = Sandbox::new();
    repo.write("cfg.txt", "on");
    repo.write(
        CASES,
        &json!([
            edit("target", "cfg.txt", "off", "unmatched"),
            edit("other", PATH, "TODO", "blocked")
        ])
        .to_string(),
    );
    repo.write(
        CONFIG,
        &fixture_config("scope-source-absent-error-blocks.json"),
    );
    assert_rows(
        &repo.run(CONFIG, "scoped-by-file"),
        0,
        &json!([
            row("target", "unmatched", "unmatched", true),
            row("other", "blocked", "blocked", true)
        ]),
    );
    repo.write(
        CONFIG,
        &fixture_config("scope-source-absent-supply-pass-skips.json"),
    );
    repo.write(
        CASES,
        &json!([edit("other", PATH, "TODO", "skipped")]).to_string(),
    );
    assert_rows(
        &repo.run(CONFIG, "scoped-by-file"),
        0,
        &json!([row("other", "skipped", "skipped", true)]),
    );
}

impl Sandbox {
    fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
            ])
            .args(args)
            .current_dir(&self.0)
            .env_remove("GIT_INDEX_FILE")
            .output()
            .expect("git starts");
        assert!(out.status.success(), "{out:?}");
    }

    fn compare(&self, args: &[&str], code: i32) -> Value {
        let out = Command::new(env!("CARGO_BIN_EXE_pdks"))
            .args(["covenant", "compare"])
            .args(args)
            .current_dir(&self.0)
            .env_remove("GIT_INDEX_FILE")
            .output()
            .expect("pdks starts");
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        assert!(!String::from_utf8_lossy(&out.stderr).contains("private-token"));
        if code == 2 {
            assert_error(&out, 2, "compare");
            return Value::Null;
        }
        assert!(out.stderr.is_empty(), "{out:?}");
        serde_json::from_slice(&out.stdout).expect("JSON summary")
    }
}

#[test]
fn compares_only_the_selected_git_states_without_writing_or_echoing_config() {
    let repo = Sandbox::new();
    repo.compare(&["--staged"], 2);
    repo.git(&["init"]);
    repo.compare(&["--worktree"], 2);
    let root = format!("witness: {{token: private-token, ttlMinutes: 3}}\n{SET_CONFIG}");
    repo.write(CONFIG, &root);
    repo.git(&["add", CONFIG]);
    assert_eq!(
        repo.compare(&["--staged"], 0),
        json!({"before":"HEAD","after":"index","changes":[{"id":ID,"kinds":["added"]}]})
    );
    repo.git(&["commit", "-m", "initial"]);
    assert_eq!(
        repo.compare(&["--staged"], 0)
            .get("changes")
            .expect("changes"),
        &json!([])
    );
    repo.write(CONFIG, &root.replace("enforce: advise", "enforce: block"));
    repo.git(&["add", CONFIG]);
    repo.write(CONFIG, "witness: { token: private-token,");
    repo.compare(&["--worktree"], 2);
    fs::create_dir(repo.0.join(".polydeukes")).expect("state");
    repo.write(".polydeukes/roi.log", "original");
    let read = |path: &str| fs::read(repo.0.join(path)).expect("fixture");
    let index = read(".git/index");
    let cases = ["--staged", "--cases", ID, CASES];
    repo.write(CASES, "[]");
    repo.compare(&cases, 2);
    repo.write(
        CASES,
        &json!([
            edit("keep", PATH, PRE, "passed"),
            edit("add", PATH, "// TODO: new", "advised")
        ])
        .to_string(),
    );
    assert_eq!(
        repo.compare(&cases, 0),
        json!({"before":"HEAD","after":"index","changes":[{"id":ID,"kinds":["raised"]}],"cases":[
            {"name":"keep","expected":"passed","before":"passed","after":"passed"},
            {"name":"add","expected":"advised","before":"advised","after":"blocked"}
        ]})
    );
    repo.write(CONFIG, &root);
    assert_eq!(
        repo.compare(&["--worktree"], 0),
        json!({"before":"index","after":"worktree","changes":[{"id":ID,"kinds":["lowered"]}]})
    );
    assert_eq!(read(CONFIG), root.as_bytes());
    assert_eq!(read(".git/index"), index);
    assert_eq!(read(".polydeukes/roi.log"), b"original");
    repo.write(CONFIG, "[");
    repo.git(&["add", CONFIG]);
    repo.write(CONFIG, &root);
    repo.compare(&["--staged"], 2);
    repo.compare(&["--worktree"], 2);
}

#[test]
fn separates_authority_from_content_and_preserves_review_categories() {
    let repo = Sandbox::new();
    repo.git(&["init"]);
    repo.write(CONFIG, SET_CONFIG);
    repo.git(&["add", CONFIG]);
    let delegated = "delegation: {mode: review, path: entries.yaml}";
    repo.write(CONFIG, delegated);
    repo.write("entries.yaml", SET_CONFIG);
    let changes = || {
        repo.compare(&["--worktree"], 0)
            .get("changes")
            .expect("changes")
            .clone()
    };
    assert_eq!(
        changes(),
        json!([{"id":ID,"kinds":[],"authority":["root","review"]}])
    );
    repo.git(&["add", CONFIG, "entries.yaml"]);
    repo.write(CONFIG, SET_CONFIG);
    assert_eq!(
        changes(),
        json!([{"id":ID,"kinds":[],"authority":["review","root"]}])
    );
    repo.write(CONFIG, delegated);
    for (updated, expected) in [
        (
            SET_CONFIG.replace("Resolve TODOs", "Explain"),
            json!(["why"]),
        ),
        (SET_CONFIG.replace("enforce: advise", ""), json!([])),
        (
            format!(
                "disciplines: [{{id: {ID}, draft: true, why: Resolve TODOs before adding source lines.}}]"
            ),
            json!(["draft"]),
        ),
        (
            SET_CONFIG.replace("^src/", "^app/"),
            json!(["scope", "unknown-impact"]),
        ),
        (
            SET_CONFIG.replace(".*TODO.*", ".*FIXME.*"),
            json!(["extract", "unknown-impact"]),
        ),
        (
            SET_CONFIG
                .replace("disciplines:", "sessionDisciplines:")
                .replace("target.path", "command"),
            json!(["list", "scope", "unknown-impact"]),
        ),
    ] {
        repo.write("entries.yaml", &updated);
        let want = if expected == json!([]) {
            json!([])
        } else {
            json!([{"id":ID,"kinds":expected}])
        };
        assert_eq!(changes(), want, "{updated}");
    }
    repo.write("entries.yaml", &SET_CONFIG.replace(ID, "renamed"));
    assert_eq!(
        changes(),
        json!([{"id":ID,"kinds":["deleted"]},{"id":"renamed","kinds":["added"]}])
    );
    repo.write("entries.yaml", "[");
    repo.compare(&["--worktree"], 2);
}

#[test]
fn resolves_each_git_delegation_and_runs_cases_only_on_active_entries() {
    let repo = Sandbox::new();
    repo.git(&["init"]);
    repo.write(CONFIG, "delegation: {mode: review, path: one.yaml}");
    repo.write(
        "one.yaml",
        &format!("disciplines: [{{id: {ID}, draft: true, why: later}}]"),
    );
    repo.git(&["add", CONFIG, "one.yaml"]);
    repo.git(&["commit", "-m", "draft"]);
    repo.write(CONFIG, "delegation: {mode: open, path: two.yaml}");
    repo.write("two.yaml", SET_CONFIG);
    repo.git(&["add", CONFIG, "two.yaml"]);
    repo.write("one.yaml", "[");
    repo.write("two.yaml", "[");
    repo.write(
        CASES,
        &json!([edit("keep", PATH, PRE, "passed")]).to_string(),
    );
    assert_eq!(
        repo.compare(&["--staged", "--cases", ID, CASES], 0),
        json!({
            "before":"HEAD","after":"index",
            "authority":{"before":{"mode":"review","path":"one.yaml"},"after":{"mode":"open","path":"two.yaml"}},
            "changes":[{"id":ID,"kinds":["activated","why"],"authority":["review","open"]}],
            "cases":[{"name":"keep","expected":"passed","before":null,"after":"passed"}]
        })
    );
    repo.compare(&["--staged", "--cases", "missing", CASES], 2);
    fs::remove_file(repo.0.join(CONFIG)).expect("remove root");
    assert_eq!(
        repo.compare(&["--worktree", "--cases", ID, CASES], 0),
        json!({
            "before":"index","after":"worktree","changes":[{"id":ID,"kinds":["deleted"]}],
            "authority":{"before":{"mode":"open","path":"two.yaml"},"after":null},
            "cases":[{"name":"keep","expected":"passed","before":"passed","after":null}]
        })
    );
}

#[test]
fn refuses_to_print_a_witness_token_reused_as_an_id_or_case_name() {
    let repo = Sandbox::new();
    repo.git(&["init"]);
    let config = format!("witness: {{token: private-token, ttlMinutes: 3}}\n{SET_CONFIG}");
    repo.write(CONFIG, &config.replace(ID, "private-token"));
    repo.compare(&["--worktree"], 2);
    repo.write(CONFIG, &config);
    repo.write(
        CASES,
        &json!([edit("private-token", PATH, PRE, "passed")]).to_string(),
    );
    repo.compare(&["--worktree", "--cases", ID, CASES], 2);
}

#[test]
fn reports_delegation_paths_without_inventing_discipline_changes() {
    let repo = Sandbox::new();
    repo.git(&["init"]);
    let root = |path: &str| format!("delegation: {{mode: review, path: {path}}}");
    repo.write(CONFIG, &root("one.yaml"));
    repo.write("one.yaml", SET_CONFIG);
    repo.git(&["add", CONFIG, "one.yaml"]);
    repo.git(&["commit", "-m", "first"]);
    repo.write(CONFIG, &root("two.yaml"));
    repo.write("two.yaml", SET_CONFIG);
    repo.git(&["add", CONFIG, "two.yaml"]);
    repo.write(CONFIG, &root("one.yaml"));
    let read = |path: &str| fs::read(repo.0.join(path)).expect("fixture");
    let files = || [CONFIG, "one.yaml", "two.yaml", ".git/index"].map(read);
    let original = files();
    for (flag, from, to, old, new) in [
        ("--staged", "HEAD", "index", "one.yaml", "two.yaml"),
        ("--worktree", "index", "worktree", "two.yaml", "one.yaml"),
    ] {
        assert_eq!(
            repo.compare(&[flag], 0),
            json!({
                "before":from,"after":to,"changes":[],
                "authority":{"before":{"mode":"review","path":old},"after":{"mode":"review","path":new}}
            })
        );
    }
    assert_eq!(files(), original);
    assert!(!repo.0.join(".polydeukes/roi.log").exists());
}

#[test]
fn compares_empty_delegations_even_without_ids() {
    let repo = Sandbox::new();
    repo.git(&["init"]);
    repo.write("empty.yaml", "disciplines: []");
    let review = json!({"mode":"review","path":"empty.yaml"});
    let open = json!({"mode":"open","path":"empty.yaml"});
    for (before, after) in [
        (Value::Null, review.clone()),
        (review, open.clone()),
        (open, Value::Null),
    ] {
        let root = |layer: &Value| {
            if layer.is_null() {
                "{}".into()
            } else {
                format!("delegation: {layer}")
            }
        };
        repo.write(CONFIG, &root(&before));
        repo.git(&["add", CONFIG, "empty.yaml"]);
        assert_eq!(
            repo.compare(&["--worktree"], 0),
            json!({"before":"index","after":"worktree","changes":[]})
        );
        repo.write(CONFIG, &root(&after));
        assert_eq!(
            repo.compare(&["--worktree"], 0),
            json!({
                "before":"index","after":"worktree","changes":[],
                "authority":{"before":before,"after":after}
            })
        );
    }
}

#[test]
fn refuses_either_witness_in_the_opposite_delegation_path() {
    let repo = Sandbox::new();
    repo.git(&["init"]);
    let secret = "witness: {token: private-token, ttlMinutes: 3}";
    let path = "delegation: {mode: review, path: prefix-private-token.yaml}";
    repo.write("prefix-private-token.yaml", "disciplines: []");
    repo.write(CONFIG, secret);
    repo.git(&["add", CONFIG]);
    repo.git(&["commit", "-m", "initial"]);
    repo.write(CONFIG, path);
    repo.git(&["add", CONFIG, "prefix-private-token.yaml"]);
    repo.write(CONFIG, secret);
    repo.compare(&["--staged"], 2);
    repo.compare(&["--worktree"], 2);
    assert!(!repo.0.join(".polydeukes/roi.log").exists());
}
