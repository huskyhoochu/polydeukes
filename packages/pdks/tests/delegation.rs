use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

const ROOT: &str = "polydeukes.config.yaml";
const DELEGATE: &str = "disciplines.yaml";
const EXTERNAL: &str = "external.json";
const LOG: &str = ".polydeukes/roi.log";
const BROKEN: &str = "{";
const DIFF: &str = "diff --git a/data.db b/data.db\nnew file mode 100644\n--- /dev/null\n+++ b/data.db\n@@ -0,0 +1 @@\n+x\n";
static COUNTER: AtomicU32 = AtomicU32::new(0);

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "pdks-delegation-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).expect("create sandbox");
        let repo = Self(dir);
        repo.write(".polydeukes/baseline.json", r#"{"entries":{}}"#);
        repo
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().expect("sandbox path has a parent"))
            .expect("create parent");
        fs::write(path, content).expect("write sandbox file");
    }

    fn root(&self, mode: &str, path: &str) -> Value {
        let root = json!({
            "delegation": {"mode": mode, "path": path},
            "protectedPaths": ["gate"],
            "witness": {"token": "agreed-token", "ttlMinutes": 10}
        });
        self.write(ROOT, &root.to_string());
        root
    }

    fn run(&self, args: &[&str], input: &str, exit: i32) -> String {
        self.invoke(args, input, exit, None).0
    }

    fn invoke(&self, args: &[&str], input: &str, exit: i32, log: Option<&str>) -> (String, String) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pdks"));
        command
            .args(args)
            .current_dir(&self.0)
            .env_remove("POLYDEUKES_TELEMETRY_PATH");
        if let Some(path) = log {
            command.env("POLYDEUKES_TELEMETRY_PATH", path);
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start pdks");
        child
            .stdin
            .take()
            .expect("piped stdin")
            .write_all(input.as_bytes())
            .expect("write stdin");
        let output = child.wait_with_output().expect("pdks exits");
        assert_eq!(
            output.status.code(),
            Some(exit),
            "{args:?} for {input}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        (
            String::from_utf8(output.stdout).expect("UTF-8 stdout"),
            String::from_utf8(output.stderr).expect("UTF-8 stderr"),
        )
    }

    fn check(&self, flags: &[&str], input: &str, exit: i32) -> Vec<[String; 3]> {
        self.check_with_stderr(flags, input, exit).0
    }

    fn check_with_stderr(
        &self,
        flags: &[&str],
        input: &str,
        exit: i32,
    ) -> (Vec<[String; 3]>, String) {
        let log = self.0.join(LOG);
        if log.exists() {
            fs::remove_file(&log).expect("clear previous telemetry");
        }
        let mut args = vec!["covenant", "check", "--enforce", "block"];
        args.extend_from_slice(flags);
        let (stdout, stderr) = self.invoke(&args, input, exit, None);
        assert!(stdout.is_empty(), "{stdout}");
        let contents = match fs::read_to_string(log) {
            Ok(contents) => contents,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => unreachable!("read telemetry: {error}"),
        };
        let rows = contents
            .lines()
            .map(|line| {
                let mut fields = line.split('\t').skip(1);
                std::array::from_fn(|_| fields.next().expect("telemetry field").to_owned())
            })
            .collect();
        (rows, stderr)
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.com",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .current_dir(&self.0)
            .output()
            .expect("start Git");
        assert_eq!(
            output.status.code(),
            Some(0),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).expect("UTF-8 Git output")
    }

    fn assert_review(&self, path: &str, stderr: &str, expected: &[(&str, &str)]) {
        let log = fs::read_to_string(self.0.join(LOG)).expect("read telemetry");
        let prefix = format!("\tadvised\tdelegation-review\t{path}\t");
        let mut details = log.lines().filter_map(|line| line.split_once(&prefix));
        let first = details.next();
        assert!(
            first.is_some(),
            "missing delegation-review telemetry in {log}"
        );
        let (_, detail) = first.expect("delegation-review telemetry");
        assert!(details.next().is_none(), "{log}");
        let detail: Vec<Value> =
            serde_json::from_str(detail).expect("review detail is a JSON array");
        assert_eq!(detail.len(), expected.len(), "{detail:?}");

        let mut lines = stderr
            .lines()
            .filter(|line| line.contains("delegation-review"));
        let line = lines.next().expect("delegation-review stderr line");
        assert!(line.contains(path) && lines.next().is_none(), "{stderr}");
        for (id, kind) in expected {
            assert!(
                detail.contains(&json!({"id": id, "kind": kind})),
                "{detail:?}"
            );
            assert!(line.contains(id) && line.contains(kind), "{line}");
        }
    }

    fn load_fault(&self, flags: &[&str], input: &str) {
        let rows = self.check(flags, input, 2);
        assert_eq!(rows, [["blocked", "covenant-check", "-"]], "{input}");
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "sandbox cleanup is best effort"
        )]
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn layer(id: &str) -> Value {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../conformance/covenant/entry/config-layer.json"
    ))
    .expect("read layer fixture");
    let mut layer = fixture
        .pointer("/tree/layer.json")
        .expect("fixture layer")
        .clone();
    *layer
        .pointer_mut("/disciplines/0/id")
        .expect("fixture discipline ID") = json!(id);
    layer
}

fn session(calls: &[Value]) -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_millis();
    json!({
        "toolCalls": calls, "subagentSpawns": [], "userMessages": [],
        "tools": {"mutating": ["Edit"], "shell": ["Bash"], "commandArgs": ["command"]},
        "session": {"toolCalls": [], "userMessages": [{"text": "agreed-token", "timestampMs": timestamp}]}
    }).to_string()
}

fn edit(path: &str, pre: &str, post: &str) -> Value {
    json!({"name": "Edit", "args": {"file_path": path},
        "fileChange": {"kind": "modify", "path": path, "pre": pre, "post": post}})
}

fn blocking_discipline(id: &str) -> Value {
    let mut entry = layer(id)
        .pointer("/disciplines/0")
        .expect("fixture discipline")
        .clone();
    entry
        .as_object_mut()
        .expect("discipline object")
        .insert("enforce".into(), json!("block"));
    entry
}

#[test]
fn session_review_reports_each_weakened_id_once_and_open_passes() {
    // The draft also loses block enforcement, so its single detail tests priority.
    let path = "team/checks.yaml";
    let mut explicit = blocking_discipline("explicit");
    explicit
        .as_object_mut()
        .expect("discipline object")
        .insert("enforce".into(), json!("advise"));
    let implicit = layer("implicit");
    let implicit = implicit
        .pointer("/disciplines/0")
        .expect("fixture discipline");
    let before = json!({"disciplines": [
        blocking_discipline("deleted"), blocking_discipline("drafted"),
        blocking_discipline("explicit"), blocking_discipline("implicit"),
        {"id": "retained", "why": "review later", "draft": true}
    ]})
    .to_string();
    let after = json!({"disciplines": [
        {"id": "drafted", "why": "retained as a draft", "draft": true}, explicit, implicit,
        {"id": "retained", "why": "reworded", "draft": true}
    ]})
    .to_string();

    for mode in ["open", "review"] {
        let repo = Sandbox::new();
        repo.root(mode, path);
        repo.write(path, &before);
        let input = session(&[edit(path, &before, &after)]);
        let (rows, stderr) = repo.check_with_stderr(&[], &input, 0);
        if mode == "review" {
            assert_eq!(rows, [["advised", "delegation-review", path]]);
            repo.assert_review(
                path,
                &stderr,
                &[
                    ("deleted", "deleted"),
                    ("drafted", "draft"),
                    ("explicit", "lowered"),
                    ("implicit", "lowered"),
                ],
            );
        } else {
            assert_eq!(rows, [["passed", "covenant-check", path]]);
            assert!(!stderr.contains("delegation-review"), "{stderr}");
        }
    }
}

#[test]
fn diff_reviews_staged_deletion_and_judges_sources_using_the_worktree() {
    // The same patch reports the same deletion with either worktree version, but only the
    // original worktree discipline blocks the staged source. The third version tests full context.
    let repo = Sandbox::new();
    repo.git(&["init", "-q"]);
    repo.root("review", DELEGATE);
    let before =
        serde_json::to_string_pretty(&json!({"disciplines": [blocking_discipline("no-db-files")]}))
            .expect("serialize delegate fixture")
            + "\n";
    let after = "{\"disciplines\":[]}\n";
    repo.write(DELEGATE, &before);
    repo.git(&["add", "--", ROOT, DELEGATE]);
    repo.git(&["commit", "-qm", "baseline"]);
    repo.write(DELEGATE, after);
    repo.write("data.db", "x\n");
    repo.git(&["add", "--", DELEGATE, "data.db"]);
    let diff = repo.git(&["diff", "--cached", "--no-ext-diff", "--unified=999"]);
    let diverged = before.replace("no-db-files", "worktree-db-files");

    for (worktree, expected_block) in [
        (before.as_str(), Some("no-db-files")),
        (after, None),
        (diverged.as_str(), Some("worktree-db-files")),
    ] {
        repo.write(DELEGATE, worktree);
        let (rows, stderr) = repo.check_with_stderr(
            &["--diff"],
            &diff,
            if expected_block.is_some() { 2 } else { 0 },
        );
        repo.assert_review(DELEGATE, &stderr, &[("no-db-files", "deleted")]);
        let mut expected = vec![["advised", "delegation-review", DELEGATE]];
        if let Some(id) = expected_block {
            expected.push(["blocked", id, "data.db"]);
        } else {
            expected.push(["passed", "covenant-check", "data.db"]);
        }
        assert_eq!(rows.len(), expected.len(), "{rows:?}");
        for row in expected {
            assert!(rows.contains(&row.map(str::to_owned)), "{rows:?}");
        }
    }
}

#[test]
fn both_surfaces_and_queries_read_the_delegate_in_order() {
    // A missing or prepended layer changes the ordered judgment rows.
    for mode in ["review", "open"] {
        let repo = Sandbox::new();
        let mut root = repo.root(mode, DELEGATE);
        root.as_object_mut().expect("root object").extend(
            layer("from-root")
                .as_object()
                .expect("layer object")
                .clone(),
        );
        repo.write(ROOT, &root.to_string());
        repo.write(DELEGATE, &layer("from-delegate").to_string());
        repo.write(EXTERNAL, &layer("from-external").to_string());

        let explain = repo.run(&["explain"], "", 0);
        assert!(
            explain.find("from-root").expect("root discipline")
                < explain.find("from-delegate").expect("delegated discipline")
        );
        repo.write(
            "cases.json",
            r#"[{"name":"database","path":"data.db","pre":"","post":"x","expected":"advised"}]"#,
        );
        repo.run(
            &["covenant", "test", ROOT, "from-delegate", "cases.json"],
            "",
            0,
        );
        let gain: Value =
            serde_json::from_str(&repo.run(&["gain", "--json"], "", 0)).expect("gain JSON");
        let dead = gain
            .get("deadDisciplines")
            .expect("gain field")
            .as_array()
            .expect("dead disciplines");
        assert_eq!(dead.len(), 2);
        assert!(dead.contains(&json!("from-root")) && dead.contains(&json!("from-delegate")));

        let expected =
            ["from-root", "from-delegate", "from-external"].map(|id| ["advised", id, "data.db"]);
        let input = session(&[edit("data.db", "old", "new")]);
        assert_eq!(
            repo.check(&["--config-layer", EXTERNAL], &input, 0),
            expected
        );
        assert_eq!(
            repo.check(&["--diff", "--config-layer", EXTERNAL], DIFF, 0),
            expected
        );
    }
}

#[test]
fn every_pair_of_layers_rejects_shared_ids_across_lists() {
    // Validating each layer by itself misses duplicates split across the two lists.
    for ids in [
        ["same", "same", "extra"],
        ["same", "extra", "same"],
        ["extra", "same", "same"],
    ] {
        let [root_id, delegate_id, external_id] = ids;
        let repo = Sandbox::new();
        let mut root = repo.root("review", DELEGATE);
        root.as_object_mut()
            .expect("root object")
            .extend(layer(root_id).as_object().expect("layer object").clone());
        repo.write(ROOT, &root.to_string());
        let mut delegated = json!({"sessionDisciplines":[{
            "id":delegate_id,"declare":{"mechanism":"forbidden-command","scope":{"source":"command"},
            "extract":{"hits":[{"op":"source","of":"command"}]},
            "relate":[{"id":"hit","relation":{"op":"empty","of":"hits"},"message":"command"}]}}]});
        repo.write(DELEGATE, &delegated.to_string());
        repo.write(EXTERNAL, &layer(external_id).to_string());
        repo.load_fault(&["--config-layer", EXTERNAL], &session(&[]));
        repo.load_fault(&["--diff", "--config-layer", EXTERNAL], DIFF);
        *delegated
            .pointer_mut("/sessionDisciplines/0/id")
            .expect("fixture id") = json!("unique");
        if root_id == delegate_id {
            repo.run(&["explain"], "", 2);
            repo.run(&["gain", "--json"], "", 2);
        }
        repo.write(DELEGATE, &delegated.to_string());
        repo.write(EXTERNAL, &layer("other").to_string());
        let shell = session(&[json!({"name":"Bash","args":{"command":"echo hi"}})]);
        assert_eq!(
            repo.check(&["--config-layer", EXTERNAL], &shell, 0),
            [["advised", "unique", "-"]]
        );
    }
}

#[test]
fn malformed_declarations_and_uncontained_paths_fail_closed() {
    // Each malformed declaration points at an otherwise usable file when it has a path.
    let repo = Sandbox::new();
    let idle = session(&[]);
    repo.write(DELEGATE, "{}");
    repo.write("gate/child.yaml", "{}");
    repo.write("sub/child.yaml", "{}");
    #[cfg(unix)]
    repo.write("sub\\child.yaml", "{}");
    repo.root("review", "sub/child.yaml");
    repo.check(&[], &idle, 0);
    repo.write(".git/config", "{}");
    repo.write(".polydeukes/team.yaml", "{}");
    repo.root("review", ".polydeukes/team.yaml");
    repo.check(&[], &idle, 0);
    repo.root("review", DELEGATE);
    repo.load_fault(&["--config-layer", DELEGATE], &idle);
    let absolute = repo.0.join(DELEGATE);
    for declaration in [
        json!(null),
        json!({"path": DELEGATE}),
        json!({"mode": "review"}),
        json!({"mode": "strict", "path": DELEGATE}),
        json!({"mode": "review", "path": DELEGATE, "extra": true}),
    ] {
        repo.write(ROOT, &json!({"delegation": declaration}).to_string());
        repo.load_fault(&[], &idle);
    }
    for path in [
        "",
        ".",
        "./disciplines.yaml",
        "sub//child.yaml",
        "sub/../disciplines.yaml",
        "sub\\child.yaml",
        absolute.to_str().expect("UTF-8 test path"),
        ROOT,
        "gate/child.yaml",
        "missing.yaml",
        ".git/config",
        "sub",
    ] {
        repo.root("review", path);
        repo.load_fault(&[], &idle);
    }
}

#[cfg(unix)]
#[test]
fn rejects_links_in_delegate_path() {
    // Checking only the final component misses a symlinked directory.
    let repo = Sandbox::new();
    repo.write("real/layer.yaml", "{}");
    repo.root("open", "real/layer.yaml");
    repo.check(&[], &session(&[]), 0);
    let outside = Sandbox::new();
    outside.write("other", "{}");
    std::os::unix::fs::symlink(outside.0.join("other"), repo.0.join("outside"))
        .expect("escaping symlink");
    repo.write("original.yaml", "{}");
    std::os::unix::fs::symlink("real", repo.0.join("alias")).expect("directory symlink");
    std::os::unix::fs::symlink("real/layer.yaml", repo.0.join("link.yaml")).expect("file symlink");
    fs::hard_link(repo.0.join("original.yaml"), repo.0.join("hard.yaml")).expect("hard link");
    for path in ["alias/layer.yaml", "link.yaml", "hard.yaml", "outside"] {
        repo.root("open", path);
        repo.load_fault(&[], &session(&[]));
    }
}

#[test]
fn delegate_repair_requires_one_matching_edit_and_a_loadable_merge() {
    // The same repair qualifies only while the delegate is the sole failed layer.
    let repo = Sandbox::new();
    let root = repo.root("review", DELEGATE).to_string();
    repo.write(DELEGATE, BROKEN);
    repo.write(EXTERNAL, "{}");
    let flags = ["--config-layer", EXTERNAL];
    let repair = edit(DELEGATE, BROKEN, "{}");
    assert_eq!(
        repo.check(&flags, &session(std::slice::from_ref(&repair)), 0),
        [["advised", "covenant-check", DELEGATE]]
    );
    for calls in [
        vec![edit(DELEGATE, "stale", "{}")],
        vec![edit(DELEGATE, BROKEN, BROKEN)],
        vec![edit(ROOT, &root, "{}")],
        vec![repair.clone(), edit("other.txt", "a", "b")],
    ] {
        repo.load_fault(&flags, &session(&calls));
    }
    let duplicate = layer("duplicate").to_string();
    repo.write(EXTERNAL, &duplicate);
    repo.load_fault(&flags, &session(&[edit(DELEGATE, BROKEN, &duplicate)]));
    repo.write(DELEGATE, &duplicate);
    repo.load_fault(&flags, &session(&[edit(DELEGATE, &duplicate, "{}")]));
    repo.write(DELEGATE, BROKEN);
    repo.write(EXTERNAL, BROKEN);
    repo.load_fault(&flags, &session(&[repair]));
}

#[test]
fn root_repair_validates_its_proposed_delegate() {
    // Root recovery must assemble the proposed delegation before advising.
    let repo = Sandbox::new();
    let post = repo.root("review", DELEGATE).to_string();
    repo.write(ROOT, BROKEN);
    repo.write(DELEGATE, BROKEN);
    let input = session(&[edit(ROOT, BROKEN, &post)]);
    repo.load_fault(&[], &input);
    repo.write(DELEGATE, "{}");
    assert_eq!(
        repo.check(&[], &input, 0),
        [["advised", "covenant-check", ROOT]]
    );
}

#[test]
fn delegate_post_is_validated_even_with_a_live_witness() {
    // A witness can open a protected edit and still leave invalid delegate edits blocked.
    let repo = Sandbox::new();
    repo.root("open", DELEGATE);
    repo.write(DELEGATE, "{}");
    repo.write("gate", "old");
    let protected = edit("gate", "old", "new");
    assert_eq!(
        repo.check(&[], &session(std::slice::from_ref(&protected)), 0),
        [["witnessed", "self-mod", "gate"]]
    );
    let mut post = layer("next-discipline");
    *post
        .pointer_mut("/disciplines/0/declare/scope/include")
        .expect("fixture scope") = json!([r"^disciplines\.yaml$"]);
    let valid = edit(DELEGATE, "{}", &post.to_string());
    let rows = repo.check(&[], &session(std::slice::from_ref(&valid)), 0);
    assert_eq!(rows, [["passed", "covenant-check", DELEGATE]]);
    let without_args = json!({"name":"Edit","fileChange":{"kind":"modify","path":repo.0.join(DELEGATE),"pre":"{}","post":"{}"}});
    assert_eq!(
        repo.check(&[], &session(&[without_args]), 0),
        [["passed", "covenant-check", DELEGATE]]
    );
    repo.write(EXTERNAL, &post.to_string());
    repo.load_fault(
        &["--config-layer", EXTERNAL],
        &session(std::slice::from_ref(&valid)),
    );
    let deletion = json!({"name": "Edit", "args": {"file_path": DELEGATE},
        "fileChange": {"kind": "delete", "path": DELEGATE, "pre": "{}"}});
    let bare = json!({"name": "Edit", "args": {"file_path": DELEGATE}});
    for calls in [
        vec![edit(DELEGATE, "{}", BROKEN)],
        vec![edit(DELEGATE, "{}", r#"{"protectedPaths":[]}"#)],
        vec![edit(DELEGATE, "stale", "{}")],
        vec![deletion],
        vec![bare],
        vec![
            valid.clone(),
            edit(
                ROOT,
                &fs::read_to_string(repo.0.join(ROOT)).expect("policy"),
                "{}",
            ),
        ],
        vec![valid, protected],
    ] {
        repo.load_fault(&[], &session(&calls));
    }
}

#[test]
fn shell_writes_block_and_a_plain_mention_passes() {
    // The delegate must route through write detection without joining protected paths.
    let repo = Sandbox::new();
    repo.root("review", DELEGATE);
    repo.write(DELEGATE, "{}");
    let shell = |command: &str| session(&[json!({"name": "Bash", "args": {"command": command}})]);
    for command in [
        format!("echo x > {DELEGATE}"),
        format!("echo x | tee {DELEGATE}"),
        format!("sed -i 's/x/y/' {DELEGATE}"),
    ] {
        assert_eq!(
            repo.check(&[], &shell(&command), 2),
            [["blocked", "shell-mod", DELEGATE]],
            "{command}"
        );
    }
    for verb in ["cat", "git add", "git commit -m"] {
        repo.check(&[], &shell(&format!("{verb} {DELEGATE}")), 0);
    }
}

#[test]
fn destructive_shell_operands_block_even_with_a_witness() {
    let path = "team/checks.yaml";
    for mode in ["review", "open"] {
        let repo = Sandbox::new();
        repo.write(path, "{}");
        repo.root(mode, path);
        for command in [
            "rm team/checks.yaml",
            "cat x && /bin/rm -rf -- './team/'",
            "mv team/checks.yaml elsewhere",
            "mv team elsewhere",
            "mv replacement team/checks.yaml",
            "git rm -- team/checks.yaml",
            "git rm -r team",
            "git mv team/checks.yaml other",
            "git mv team elsewhere",
            "git checkout -- team/checks.yaml",
            "git checkout HEAD -- team",
            "cp -f -- replacement team/checks.yaml",
            "cp -t team checks.yaml",
            "truncate -s 0 team/checks.yaml",
            "dd if=other of=team/checks.yaml",
        ] {
            let input = session(&[json!({"name":"Bash","args":{"command":command}})]);
            assert_eq!(
                repo.check(&[], &input, 2),
                [["blocked", "shell-mod", path]],
                "{command}"
            );
        }
        let absolute = format!("rm -rf {}/team", repo.0.display());
        let input = session(&[json!({"name":"Bash","args":{"command":absolute}})]);
        assert_eq!(repo.check(&[], &input, 2), [["blocked", "shell-mod", path]]);
        let input =
            session(&[json!({"name":"Bash","cwd":"team","args":{"command":"rm checks.yaml"}})]);
        assert_eq!(repo.check(&[], &input, 2), [["blocked", "shell-mod", path]]);
    }
}

#[test]
fn delegated_sources_and_non_mutating_git_arguments_pass() {
    for mode in ["review", "open"] {
        let repo = Sandbox::new();
        repo.write("team/checks.yaml", "{}");
        repo.root(mode, "team/checks.yaml");
        for command in [
            "cp team/checks.yaml backup",
            "cp -t backup team/checks.yaml",
            "cp --target-directory=$backup team/checks.yaml",
            r#"cp team/checks.yaml "$backup""#,
            "dd if=team/checks.yaml of=backup",
            "truncate -r team/checks.yaml backup",
            "git checkout team/checks.yaml -- unrelated",
            "git rm --cached team/checks.yaml",
            "git add team/checks.yaml",
            "git commit -m 'rm team/checks.yaml'",
            "cat team/checks.yaml",
            "rm team/checks.yaml.bak",
        ] {
            let input = session(&[json!({"name":"Bash","args":{"command":command}})]);
            repo.check(&[], &input, 0);
        }
    }
}

#[test]
fn only_a_successful_repair_uses_the_assembled_log_path() {
    let repo = Sandbox::new();
    repo.write(
        ROOT,
        "delegation: {mode: open, path: disciplines.yaml}\ntelemetry: {logPath: custom.log}",
    );
    let bad = "witness: {}";
    repo.write(DELEGATE, bad);
    let repair = session(&[edit(DELEGATE, bad, "{}")]);
    for external in [None, Some(BROKEN)] {
        if let Some(text) = external {
            repo.write(EXTERNAL, text);
        }
        repo.load_fault(&["--config-layer", EXTERNAL], &repair);
    }
    assert!(!repo.0.join("custom.log").exists());
    repo.run(&["covenant", "check"], &repair, 0);
    let log = fs::read_to_string(repo.0.join("custom.log")).expect("configured log");
    assert_eq!(log.lines().count(), 1);
    assert!(log.contains("\tadvised\tcovenant-check\tdisciplines.yaml\n"));
    repo.write(DELEGATE, "{}");
    repo.run(
        &["covenant", "check", "--telemetry-path", "override.log"],
        &session(&[edit(DELEGATE, "{}", bad)]),
        2,
    );
    assert!(
        fs::read_to_string(repo.0.join("override.log"))
            .expect("explicit log")
            .contains("\tblocked\tcovenant-check\t-")
    );
}

impl Sandbox {
    fn collision(&self, flags: &[&str], input: &str, env: Option<&str>) {
        let snapshot = || {
            [ROOT, DELEGATE, EXTERNAL, LOG].map(|path| match fs::read(self.0.join(path)) {
                Ok(bytes) => Some(bytes),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => unreachable!("snapshot {path}: {error}"),
            })
        };
        let before = snapshot();
        let mut args = vec!["covenant", "check"];
        args.extend_from_slice(flags);
        let (out, err) = self.invoke(&args, input, 2, env);
        assert_eq!(snapshot(), before, "{flags:?} {env:?}");
        assert!(out.is_empty() && err.contains("telemetry path"), "{err}");
    }
}

#[test]
fn telemetry_collisions_preserve_inputs_and_the_next_check() {
    for mode in ["review", "open"] {
        let repo = Sandbox::new();
        repo.root(mode, DELEGATE);
        repo.write(DELEGATE, "{}");
        repo.write(EXTERNAL, "{}");
        let input = session(&[edit("README.md", "a", "b")]);
        repo.collision(&["--telemetry-path", DELEGATE], &input, None);
        repo.collision(&["--diff"], DIFF, Some(".polydeukes/../disciplines.yaml"));
        repo.collision(&[], &input, Some(ROOT));
        repo.collision(&["--config-layer", EXTERNAL], &input, Some(EXTERNAL));
        repo.invoke(
            &["covenant", "check", "--telemetry-path", "safe.log"],
            &input,
            0,
            Some(DELEGATE),
        );
        assert!(
            fs::read_to_string(repo.0.join("safe.log"))
                .expect("flag wins")
                .contains("\tpassed\t")
        );
        repo.check(&[], &input, 0);
    }
}

#[test]
fn telemetry_collisions_during_load_failure_and_repair() {
    for mode in ["review", "open"] {
        let repo = Sandbox::new();
        let root = repo.root(mode, DELEGATE).to_string();
        let flags = ["--telemetry-path", DELEGATE];
        let input = session(&[edit("README.md", "a", "b")]);
        repo.collision(&flags, &input, None);
        repo.collision(&[], &input, Some("disciplines.yaml/../other.log"));
        assert!(!repo.0.join("other.log").exists());
        repo.write(DELEGATE, "{}");
        repo.collision(&["--config-layer", EXTERNAL], &input, Some(DELEGATE));
        repo.write(EXTERNAL, BROKEN);
        repo.collision(&["--config-layer", EXTERNAL], &input, Some(DELEGATE));
        repo.write(ROOT, BROKEN);
        repo.collision(&flags, &session(&[edit(ROOT, BROKEN, &root)]), None);
        repo.write(ROOT, &root);
        repo.write(DELEGATE, BROKEN);
        let repair = session(&[edit(DELEGATE, BROKEN, "{}")]);
        repo.collision(&[], &repair, Some(DELEGATE));
        repo.load_fault(&[], &input);
        assert_eq!(
            repo.check(&[], &repair, 0),
            [["advised", "covenant-check", DELEGATE]]
        );
    }
}

#[cfg(unix)]
#[test]
fn telemetry_follows_aliases_even_when_the_delegate_cannot_load() {
    use std::os::unix::fs::symlink;
    for mode in ["review", "open"] {
        let repo = Sandbox::new();
        repo.root(mode, DELEGATE);
        let input = session(&[edit("README.md", "a", "b")]);
        symlink(DELEGATE, repo.0.join("alias")).expect("dangling link");
        repo.collision(&[], &input, Some("alias"));
        repo.write(DELEGATE, "{}");
        repo.collision(&[], &input, Some("alias"));
        repo.write("nested/placeholder", "");
        symlink("../.polydeukes", repo.0.join("nested/logs")).expect("directory link");
        repo.collision(&[], &input, Some("nested/logs/../disciplines.yaml"));
        fs::hard_link(repo.0.join(DELEGATE), repo.0.join("linked")).expect("hard link");
        repo.collision(&[], &input, Some("linked"));
    }
}

#[test]
fn telemetry_protects_strict_policy_and_external_layer() {
    let repo = Sandbox::new();
    let input = session(&[edit("README.md", "a", "b")]);
    repo.write(ROOT, "telemetry: {logPath: polydeukes.config.yaml}");
    repo.collision(&[], &input, None);
    repo.write(ROOT, "{}");
    repo.collision(&["--config-layer", EXTERNAL], &input, Some(EXTERNAL));
    repo.write(EXTERNAL, BROKEN);
    repo.collision(&["--config-layer", EXTERNAL], &input, Some(ROOT));
    repo.write(EXTERNAL, "{}");
    repo.collision(&["--config-layer", EXTERNAL], &input, Some(EXTERNAL));
    repo.check(&["--config-layer", EXTERNAL], &input, 0);
}

#[test]
fn review_runs_after_validation_and_the_next_call_reads_the_new_level() {
    let repo = Sandbox::new();
    repo.root("review", DELEGATE);
    let before = json!({"disciplines":[blocking_discipline("db")]}).to_string();
    let after = layer("db").to_string();
    repo.write(DELEGATE, &before);
    let source = session(&[edit("data.db", "old", "next")]);
    assert_eq!(
        repo.check(&["--unattended"], &source, 2),
        [["blocked", "db", "data.db"]]
    );
    let lower = edit(DELEGATE, &before, &after);
    repo.load_fault(&[], &session(&[lower.clone(), edit("gate", "old", "new")]));
    repo.write(EXTERNAL, &layer("clash").to_string());
    repo.load_fault(
        &["--config-layer", EXTERNAL],
        &session(&[edit(DELEGATE, &before, &layer("clash").to_string())]),
    );
    assert_eq!(
        repo.check(&[], &session(&[lower]), 0),
        [["advised", "delegation-review", DELEGATE]]
    );
    repo.write(DELEGATE, &after);
    assert_eq!(
        repo.check(&["--unattended"], &source, 0),
        [["advised", "db", "data.db"]]
    );
}

#[test]
fn diff_distinguishes_addition_deletion_and_unavailable_context() {
    let repo = Sandbox::new();
    repo.root("review", DELEGATE);
    let draft = "disciplines: [{id: note, why: idea, draft: true}]";
    repo.write(DELEGATE, draft);
    let added = format!("--- /dev/null\n+++ b/{DELEGATE}\n@@ -0,0 +1 @@\n+{draft}\n");
    assert_eq!(
        repo.check(&["--diff"], &added, 0),
        [["passed", "covenant-check", DELEGATE]]
    );
    let deleted = format!("--- a/{DELEGATE}\n+++ /dev/null\n@@ -1 +0,0 @@\n-{draft}\n");
    let (_, stderr) = repo.check_with_stderr(&["--diff"], &deleted, 0);
    repo.assert_review(DELEGATE, &stderr, &[("note", "deleted")]);
    let patch = format!("--- a/{DELEGATE}\n+++ b/{DELEGATE}\n@@ -7 +7 @@\n-old\n+new\n");
    let (rows, stderr) = repo.check_with_stderr(&["--diff"], &patch, 0);
    assert_eq!(rows, [["passed", "covenant-check", DELEGATE]]);
    assert!(stderr.contains("delegation-review unavailable"));
}

#[cfg(unix)]
#[test]
fn symlinked_root_alias_still_matches_delegate_edits_and_shell_writes() {
    use std::os::unix::fs::symlink;

    let repo = Sandbox::new();
    let path = "team/checks.yaml";
    repo.write(path, "{}");
    repo.root("review", path);

    let alias_parent = Sandbox::new();
    let alias_root = alias_parent.0.join("alias-root");
    symlink(&repo.0, &alias_root).expect("create symlinked root alias");

    let valid_via_alias = json!({
        "name": "Edit",
        "fileChange": {"kind": "modify", "path": alias_root.join(path), "pre": "{}", "post": "{}"}
    });
    assert_eq!(
        repo.check(&[], &session(&[valid_via_alias]), 0),
        [["passed", "covenant-check", path]]
    );

    let broken_via_alias = json!({
        "name": "Edit",
        "fileChange": {"kind": "modify", "path": alias_root.join(path), "pre": "{}", "post": BROKEN}
    });
    repo.load_fault(&[], &session(&[broken_via_alias]));

    let shell_rm = session(&[json!({
        "name": "Bash",
        "args": {"command": format!("rm -rf {}/team", alias_root.display())}
    })]);
    assert_eq!(
        repo.check(&[], &shell_rm, 2),
        [["blocked", "shell-mod", path]]
    );
}
