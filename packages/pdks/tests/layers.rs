//! The extra config layer, and the telemetry log that may not overwrite any config file.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

const ROOT: &str = "polydeukes.config.yaml";
const EXTERNAL: &str = "external.json";
const LOG: &str = ".polydeukes/roi.log";
const BROKEN: &str = "{";
const DIFF: &str = "diff --git a/data.db b/data.db\nnew file mode 100644\n--- /dev/null\n+++ b/data.db\n@@ -0,0 +1 @@\n+x\n";
static COUNTER: AtomicU32 = AtomicU32::new(0);

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "pdks-layers-{}-{}",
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
        let (stdout, _) = self.invoke(&args, input, exit, None);
        assert!(stdout.is_empty(), "{stdout}");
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

impl Sandbox {
    fn collision(&self, flags: &[&str], input: &str, env: Option<&str>) {
        let snapshot = || {
            [ROOT, EXTERNAL, LOG].map(|path| match fs::read(self.0.join(path)) {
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
fn both_surfaces_append_the_layer_after_the_root() {
    // A missing or prepended layer changes the ordered judgment rows.
    let repo = Sandbox::new();
    repo.write(ROOT, &layer("from-root").to_string());
    repo.write(EXTERNAL, &layer("from-external").to_string());
    let expected = ["from-root", "from-external"].map(|id| ["advised", id, "data.db"]);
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

#[test]
fn a_layer_may_not_repeat_an_id_of_the_root() {
    // Validating each file by itself misses a duplicate split across the two files, here between
    // an entry for both surfaces and one for the session alone.
    let repo = Sandbox::new();
    let external = |id: &str| {
        json!({"disciplines":[{
            "id":id,"declare":{"mechanism":"forbidden-command","scope":{"source":"command"},
            "extract":{"hits":[{"op":"source","of":"command"}]},
            "relate":[{"id":"hit","relation":{"op":"empty","of":"hits"},"message":"command"}]}}]})
        .to_string()
    };
    repo.write(ROOT, &layer("same").to_string());
    repo.write(EXTERNAL, &external("same"));
    repo.load_fault(&["--config-layer", EXTERNAL], &session(&[]));
    repo.load_fault(&["--diff", "--config-layer", EXTERNAL], DIFF);
    repo.write(EXTERNAL, &external("unique"));
    let shell = session(&[json!({"name":"Bash","args":{"command":"echo hi"}})]);
    assert_eq!(
        repo.check(&["--config-layer", EXTERNAL], &shell, 0),
        [["advised", "unique", "-"]]
    );
}

#[test]
fn a_layer_with_the_removed_session_list_does_not_load() {
    // Catches: a layer whose entries under the removed key silently stop being judged.
    let repo = Sandbox::new();
    repo.write(ROOT, "{}");
    let entry = json!({"id":"moved","forbid":{"command":{"pattern":"x","message":"m"}}});
    repo.write(EXTERNAL, &json!({ "disciplines": [entry] }).to_string());
    repo.check(&["--config-layer", EXTERNAL], &session(&[]), 0);
    repo.write(
        EXTERNAL,
        &json!({ "sessionDisciplines": [entry] }).to_string(),
    );
    repo.load_fault(&["--config-layer", EXTERNAL], &session(&[]));
    repo.load_fault(&["--diff", "--config-layer", EXTERNAL], DIFF);
}

#[test]
fn telemetry_never_lands_in_the_root_or_the_layer() {
    // Catches: a verdict row appended to a config file, by the config's own path, a flag or the
    // environment, while the files load and while they do not.
    let repo = Sandbox::new();
    let input = session(&[edit("README.md", "a", "b")]);
    let layered = ["--config-layer", EXTERNAL];
    repo.write(ROOT, "telemetry: {logPath: polydeukes.config.yaml}");
    repo.collision(&[], &input, None);
    repo.write(ROOT, "{}");
    repo.collision(&["--telemetry-path", ROOT], &input, None);
    repo.collision(
        &["--diff"],
        DIFF,
        Some(".polydeukes/../polydeukes.config.yaml"),
    );
    repo.collision(&[], &input, Some("polydeukes.config.yaml/../other.log"));
    assert!(!repo.0.join("other.log").exists());
    repo.collision(&layered, &input, Some(EXTERNAL));
    repo.write(EXTERNAL, BROKEN);
    repo.collision(&layered, &input, Some(ROOT));
    repo.write(EXTERNAL, "{}");
    repo.collision(&layered, &input, Some(EXTERNAL));
    repo.invoke(
        &["covenant", "check", "--telemetry-path", "safe.log"],
        &input,
        0,
        Some(ROOT),
    );
    assert!(repo.0.join("safe.log").exists(), "the flag wins");
    repo.check(&layered, &input, 0);
}

#[cfg(unix)]
#[test]
fn telemetry_follows_aliases_of_the_layer() {
    // Catches: a path compared as text, which misses a link that reaches the same file.
    use std::os::unix::fs::symlink;
    let repo = Sandbox::new();
    repo.write(ROOT, "{}");
    let input = session(&[edit("README.md", "a", "b")]);
    let layered = ["--config-layer", EXTERNAL];
    symlink(EXTERNAL, repo.0.join("alias")).expect("dangling link");
    repo.collision(&layered, &input, Some("alias"));
    repo.write(EXTERNAL, "{}");
    repo.collision(&layered, &input, Some("alias"));
    repo.write("nested/placeholder", "");
    symlink("../.polydeukes", repo.0.join("nested/logs")).expect("directory link");
    repo.collision(&layered, &input, Some("nested/logs/../external.json"));
    fs::hard_link(repo.0.join(EXTERNAL), repo.0.join("linked")).expect("hard link");
    repo.collision(&layered, &input, Some("linked"));
}
