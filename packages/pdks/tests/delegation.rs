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
        let log = self.0.join(LOG);
        if log.exists() {
            fs::remove_file(&log).expect("clear previous telemetry");
        }
        let mut args = vec!["covenant", "check", "--enforce", "block"];
        args.extend_from_slice(flags);
        assert_eq!(self.run(&args, input, exit), "");
        let contents = match fs::read_to_string(log) {
            Ok(contents) => contents,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => unreachable!("read telemetry: {error}"),
        };
        contents
            .lines()
            .map(|line| {
                let mut fields = line.split('\t').skip(1);
                std::array::from_fn(|_| fields.next().expect("telemetry field").to_owned())
            })
            .collect()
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
