//! `locked: true` on a discipline or a policy block of the root config, checked through the built
//! `pdks`: which edits a lock stops, on which surface, and what an unlocked config still allows.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

const CONFIG: &str = "polydeukes.config.yaml";
const CONFIG_YML: &str = "polydeukes.config.yml";
const LOG: &str = ".polydeukes/roi.log";
const BASELINE: &str = ".polydeukes/baseline.json";
const BLOCK: &[&str] = &["--enforce", "block"];
const DIFF: &[&str] = &["--diff", "--enforce", "block"];
const BROKEN: &str = "disciplines: [\n";
const LOCKED: &str = r"witness: { token: open, ttlMinutes: 10, locked: true }
protectedPaths: [gate]
disciplines:
  - id: keep
    why: first
    locked: true
    enforce: block
    declare:
      mechanism: added-only
      scope: { source: target.path, include: ['\.db$'] }
      supply: { post: empty }
      extract:
        found: [{ op: source, of: post }, { op: lines }, { op: keyByPattern, re: '(secret)' }]
      relate:
        - { id: none, relation: { op: empty, of: found }, message: 'no {value}' }
  - { id: loose, why: note, draft: true }
";

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct Sandbox(PathBuf);

impl Sandbox {
    fn new(config: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "pdks-policy-lock-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).expect("the sandbox directory is creatable");
        let sandbox = Self(dir);
        sandbox.write(CONFIG, config);
        sandbox
    }

    /// A sandbox whose HEAD, index and working tree hold `config`.
    fn committed(config: &str) -> Self {
        let sandbox = Self::new(config);
        sandbox.git(&["init", "-q"]);
        sandbox.commit();
        sandbox
    }

    fn write(&self, path: &str, content: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().expect("a sandbox path has a parent"))
            .expect("the parent is creatable");
        fs::write(path, content).expect("the sandbox file is writable");
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(args)
            .current_dir(&self.0)
            .env_remove("GIT_INDEX_FILE")
            .output()
            .expect("git starts");
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8(output.stdout).expect("UTF-8 Git output")
    }

    fn commit(&self) {
        self.git(&["add", "-A", "--", CONFIG]);
        self.git(&["commit", "-qm", "config"]);
    }

    /// The exit code, the rows this call added as `event label subject`, and the diagnostics.
    fn check(&self, flags: &[&str], input: &str) -> (Option<i32>, Vec<String>, String) {
        let log = self.0.join(LOG);
        let read = || fs::read_to_string(&log).unwrap_or_default();
        let before = read().len();
        let mut child = Command::new(env!("CARGO_BIN_EXE_pdks"))
            .args(["covenant", "check"])
            .args(flags)
            .current_dir(&self.0)
            .env_remove("POLYDEUKES_TELEMETRY_PATH")
            .env_remove("GIT_INDEX_FILE")
            // A command may name the project from the home directory.
            .env("HOME", &self.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the pdks executable starts");
        child
            .stdin
            .take()
            .expect("stdin is piped")
            .write_all(input.as_bytes())
            .expect("the input is written");
        let output = child.wait_with_output().expect("the executable ends");
        assert!(output.stdout.is_empty(), "{output:?}");
        let rows = read()
            .get(before..)
            .expect("the log only grows")
            .lines()
            .map(|line| {
                let fields: Vec<&str> = line.split('\t').skip(1).take(3).collect();
                fields.join(" ")
            })
            .collect();
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        (output.status.code(), rows, stderr)
    }

    fn assert(&self, flags: &[&str], input: &str, exit: i32, rows: &[&str], reason: &str) {
        let (code, found, stderr) = self.check(flags, input);
        assert_eq!(code, Some(exit), "{input}\n{stderr}");
        assert_eq!(found, rows, "{input}\n{stderr}");
        assert!(stderr.contains(reason), "{input}\n{stderr}");
    }

    /// The diff Git gives for the staged change, judged by the config on disk.
    fn staged_diff(&self) -> String {
        self.git(&["diff", "--cached", "--no-ext-diff"])
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn calls(calls: &[Value]) -> String {
    json!({ "toolCalls": calls, "subagentSpawns": [], "userMessages": [],
        "tools": { "mutating": ["Edit"], "shell": ["Bash"], "commandArgs": ["command"] } })
    .to_string()
}

/// The same calls in a session whose person said `message` just now.
fn session(message: &str, list: &[Value]) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_millis();
    let mut input: Value = serde_json::from_str(&calls(list)).expect("the input is JSON");
    input
        .as_object_mut()
        .expect("the input is an object")
        .insert(
            "session".into(),
            json!({ "toolCalls": [], "userMessages": [{ "text": message, "timestampMs": now }] }),
        );
    input.to_string()
}

fn edit(path: &str, pre: &str, post: &str) -> Value {
    json!({ "name": "Edit", "args": { "file_path": path },
        "fileChange": { "kind": "modify", "path": path, "pre": pre, "post": post } })
}

fn delete(path: &str) -> Value {
    json!({ "name": "Edit", "args": { "file_path": path },
        "fileChange": { "kind": "delete", "path": path, "pre": "x" } })
}

/// The call made from `cwd`, a directory relative to the project root.
fn made_from(cwd: &str, mut call: Value) -> Value {
    call.as_object_mut()
        .expect("the call is an object")
        .insert("cwd".into(), json!(cwd));
    call
}

fn shell(command: &str) -> Value {
    json!({ "name": "Bash", "args": { "command": command } })
}

fn swap(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "{from}");
    text.replace(from, to)
}

/// `(what the reason names, the new text)` for every way to weaken the locked parts of `LOCKED`.
fn weakened() -> Vec<(&'static str, String)> {
    let at = |from: &str, to: &str| swap(LOCKED, from, to);
    let (head, rest) = LOCKED.split_once("  - id: keep").expect("the locked entry");
    let (_, tail) = rest
        .split_once("  - { id: loose")
        .expect("the unlocked entry");
    let without = format!("{head}  - {{ id: loose{tail}");
    let drafted = without.clone() + "  - { id: keep, why: first, locked: true, draft: true }\n";
    vec![
        ("discipline 'keep' deleted", without),
        ("discipline 'keep' deleted", at("id: keep", "id: kept")),
        ("discipline 'keep' draft", drafted),
        (
            "discipline 'keep' lowered",
            at("enforce: block", "enforce: advise"),
        ),
        ("discipline 'keep' lowered", at("    enforce: block\n", "")),
        ("discipline 'keep' unlocked", at("    locked: true\n", "")),
        (
            "discipline 'keep' unlocked",
            at("    locked: true\n", "    locked: false\n"),
        ),
        ("discipline 'keep' modified", at("(secret)", "(never)")),
        ("discipline 'keep' modified", at(r"\.db$", r"\.sql$")),
        (
            "discipline 'keep' modified",
            at("supply: { post: empty }", "supply: { post: pass }"),
        ),
        (
            "block 'witness' modified",
            at("ttlMinutes: 10", "ttlMinutes: 999"),
        ),
        ("block 'witness' unlocked", at(", locked: true }", " }")),
        (
            "block 'witness' deleted",
            at(
                "witness: { token: open, ttlMinutes: 10, locked: true }\n",
                "",
            ),
        ),
    ]
}

#[test]
fn an_edit_that_weakens_a_lock_is_blocked() {
    // Catches: any one kind of weakening left out of the comparison, a renamed entry taken for a
    // new one, and an entry compared by id, enforce level and lock while its declaration changes.
    let sandbox = Sandbox::new(LOCKED);
    for (reason, post) in weakened() {
        let input = calls(&[edit(CONFIG, LOCKED, &post)]);
        sandbox.assert(
            BLOCK,
            &input,
            2,
            &[&format!("blocked policy-lock {CONFIG}")],
            reason,
        );
    }
}

#[test]
fn an_edit_that_keeps_every_lock_passes() {
    // Catches: the whole file locked again, text compared instead of the compiled form, and a
    // lock or a higher enforce level refused as if it were a weakening.
    let sandbox = Sandbox::new(LOCKED);
    let loose = "  - { id: loose, why: note, draft: true }\n";
    let at = |from: &str, to: &str| swap(LOCKED, from, to);
    for post in [
        at("disciplines:\n", "# a comment\n\ndisciplines:\n"),
        at("why: first", "why: second"),
        at(
            "scope: { source: target.path, include: ['\\.db$'] }",
            "scope: { include: [\"\\\\.db$\"], source: target.path }",
        ),
        at(
            "{ token: open, ttlMinutes: 10, locked: true }",
            "{ locked: true, ttlMinutes: 10, token: open }",
        ),
        at(loose, ""),
        at(loose, "  - { id: renamed, why: other, draft: true }\n"),
        at(
            loose,
            &format!("{loose}  - {{ id: new, why: n, draft: true, locked: true }}\n"),
        ),
        at("draft: true }", "draft: true, locked: true }"),
        at("[gate]", "[]"),
        at("[gate]", "{ locked: true, paths: [gate] }"),
        format!("{LOCKED}telemetry: {{ logPath: {LOG}, locked: true }}\n"),
    ] {
        let input = calls(&[edit(CONFIG, LOCKED, &post)]);
        sandbox.assert(
            BLOCK,
            &input,
            0,
            &[&format!("passed covenant-check {CONFIG}")],
            "",
        );
    }

    let advised = swap(LOCKED, "enforce: block", "enforce: advise");
    sandbox.write(CONFIG, &advised);
    let input = calls(&[edit(CONFIG, &advised, LOCKED)]);
    sandbox.assert(
        BLOCK,
        &input,
        0,
        &[&format!("passed covenant-check {CONFIG}")],
        "",
    );
}

#[test]
fn a_locked_entry_may_be_rewritten_as_what_it_compiles_to() {
    // Catches: the surface keywords compared with the declaration they stand for.
    let entry =
        |body: &str| format!("disciplines:\n  - id: keep\n    locked: true\n    forbid: {body}\n");
    let short = entry("{ command: { pattern: ^drop, message: m } }");
    let sandbox = Sandbox::new(&short);
    let compiled = Command::new(env!("CARGO_BIN_EXE_pdks"))
        .args(["explain", "--ir"])
        .current_dir(&sandbox.0)
        .output()
        .expect("the pdks executable starts");
    let long = String::from_utf8(compiled.stdout).expect("UTF-8 output");
    assert!(long.contains("declare"), "{long}");
    let passed = format!("passed covenant-check {CONFIG}");
    let blocked = format!("blocked policy-lock {CONFIG}");
    let input = calls(&[edit(CONFIG, &short, &long)]);
    sandbox.assert(BLOCK, &input, 0, &[&passed], "");
    let input = calls(&[edit(CONFIG, &short, &swap(&long, "^drop", "^never"))]);
    sandbox.assert(BLOCK, &input, 2, &[&blocked], "discipline 'keep' modified");
}

#[test]
fn every_policy_block_can_be_locked_and_only_then_resists_an_edit() {
    // Catches: a block missing from the compared ones, a block locked without asking, and a lock
    // that cannot be added.
    let blocks = [
        (
            "witness",
            "token: open, ttlMinutes: 5",
            "token: open, ttlMinutes: 50",
        ),
        ("protectedPaths", "paths: [gate]", "paths: []"),
        (
            "telemetry",
            "logPath: .polydeukes/roi.log",
            "logPath: other.log",
        ),
        ("adapters", "team: { on: true }", "team: { on: false }"),
        ("memory", "include: [notes/*.md]", "include: [other/*.md]"),
    ];
    for (name, body, changed) in blocks {
        let block = |body: &str, lock: &str| format!("{name}: {{ {body}{lock} }}\n");
        let open = block(body, "");
        let locked = block(body, ", locked: true");
        let sandbox = Sandbox::new(&open);
        let rows = [format!("passed covenant-check {CONFIG}")];
        for post in [
            &block(changed, ""),
            "{}\n",
            &locked,
            &block(body, ", locked: false"),
        ] {
            let (code, found, stderr) = sandbox.check(BLOCK, &calls(&[edit(CONFIG, &open, post)]));
            assert_eq!(code, Some(0), "{name}: {stderr}");
            assert_eq!(found, rows, "{name}");
        }
        sandbox.write(CONFIG, &locked);
        for (post, kind) in [
            (block(changed, ", locked: true"), "modified"),
            ("{}\n".to_string(), "deleted"),
            (open.clone(), "unlocked"),
            (block(body, ", locked: false"), "unlocked"),
        ] {
            sandbox.assert(
                BLOCK,
                &calls(&[edit(CONFIG, &locked, &post)]),
                2,
                &[&format!("blocked policy-lock {CONFIG}")],
                &format!("block '{name}' {kind}"),
            );
        }
    }
}

#[test]
fn a_lock_that_is_not_a_boolean_and_a_removed_key_do_not_load() {
    // Catches: `locked: "true"` read as unlocked, a path object without paths read as an empty
    // list, and a removed key or step argument whose entry would silently judge something else.
    for (config, reason) in [
        (
            "witness: { token: open, ttlMinutes: 5, locked: 'true' }",
            "locked",
        ),
        ("protectedPaths: { paths: [gate], locked: 1 }", "locked"),
        ("protectedPaths: { locked: true }", "paths"),
        ("telemetry: { locked: yes }", "locked"),
        ("adapters: { locked: null }", "locked"),
        ("memory: { include: [a], locked: [] }", "locked"),
        (
            "disciplines: [{ id: a, why: w, draft: true, locked: 1 }]",
            "locked",
        ),
        (
            "disciplines: [{ id: policy-lock, why: w, draft: true }]",
            "policy-lock",
        ),
        (
            "delegation: { mode: review, path: team.yaml }",
            "delegation was removed: move the entries of the file it names into disciplines",
        ),
        (
            "sessionDisciplines: [{ id: a, forbid: { command: { pattern: x, message: m } } }]",
            "sessionDisciplines",
        ),
        (
            "disciplines: [{ id: a, declare: { mechanism: precedent, \
             sources: { s: { transcript: true } }, \
             extract: { e: [{ op: source, of: s }, { op: toolUses, subagentType: w }] }, \
             relate: [{ id: r, relation: { op: nonEmpty, of: e }, message: m }] } }]",
            "'toolUses' does not take the argument 'subagentType'",
        ),
    ] {
        let sandbox = Sandbox::new(config);
        let input = calls(&[shell("ls")]);
        sandbox.assert(BLOCK, &input, 2, &["blocked covenant-check -"], reason);
    }
}

#[test]
fn a_witness_opens_a_broken_lock_but_not_a_config_that_does_not_load() {
    // Catches: a lock no person can open from the session, and a witness that lets a call leave
    // the project with no config to judge by.
    let sandbox = Sandbox::new(LOCKED);
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    let weak = &swap(LOCKED, "    locked: true\n", "");
    let edited = [edit(CONFIG, LOCKED, weak)];
    sandbox.assert(
        BLOCK,
        &session("open", &edited),
        0,
        &[&format!("witnessed policy-lock {CONFIG}")],
        "",
    );
    let blocked = format!("blocked policy-lock {CONFIG}");
    sandbox.assert(
        BLOCK,
        &session("please", &edited),
        2,
        &[&blocked],
        "witness token",
    );
    let unattended = ["--enforce", "block", "--unattended"];
    sandbox.assert(&unattended, &session("open", &edited), 2, &[&blocked], "");
    sandbox.assert(
        BLOCK,
        &session("open", &[edit(CONFIG, LOCKED, BROKEN)]),
        2,
        &["blocked covenant-check -"],
        "failed to parse",
    );
}

#[test]
fn a_session_edit_of_a_lock_blocks_in_every_posture_and_a_change_set_follows_the_posture() {
    // Catches: a caller that names no posture, which means advise, losing every lock in one edit.
    let sandbox = Sandbox::committed(LOCKED);
    let blocked = format!("blocked policy-lock {CONFIG}");
    let advise = &["--enforce", "advise"][..];
    for (reason, post) in weakened() {
        for flags in [&[][..], advise] {
            let input = calls(&[edit(CONFIG, LOCKED, &post)]);
            sandbox.assert(flags, &input, 2, &[&blocked], reason);
        }
    }
    sandbox.write(CONFIG, "{}\n");
    sandbox.git(&["add", "--", CONFIG]);
    let (code, rows, stderr) =
        sandbox.check(&["--diff", "--enforce", "advise"], &sandbox.staged_diff());
    assert_eq!(code, Some(0), "{stderr}");
    assert!(
        rows.contains(&format!("advised policy-lock {CONFIG}")),
        "{rows:?}"
    );
}

#[test]
fn the_witness_is_held_while_anything_is_locked() {
    // Catches: a token changed to a phrase the person already typed, which would open every lock
    // on the next call, and a witness added to a config that no message can open.
    let open = "witness: { token: open, ttlMinutes: 10 }\n";
    let gate = "protectedPaths: { paths: [gate], locked: true }\n";
    let entry = "disciplines: [{ id: keep, why: w, draft: true, locked: true }]\n";
    let blocked = format!("blocked policy-lock {CONFIG}");
    let passed = format!("passed covenant-check {CONFIG}");
    let unattributed = format!("unattributed baseline {CONFIG}");
    let idle = session("hello", &[]);
    for lock in [gate, entry] {
        let held = format!("{open}{lock}");
        let sandbox = Sandbox::new(&held);
        for (witness, reason) in [
            (
                "witness: { token: hello, ttlMinutes: 10 }\n",
                "'witness' modified",
            ),
            (
                "witness: { token: open, ttlMinutes: 9999 }\n",
                "'witness' modified",
            ),
            (
                "witness: { token: hello, ttlMinutes: 10, locked: true }\n",
                "'witness' modified",
            ),
            ("", "'witness' deleted"),
        ] {
            let post = format!("{witness}{lock}");
            sandbox.assert(
                BLOCK,
                &calls(&[edit(CONFIG, &held, &post)]),
                2,
                &[&blocked],
                reason,
            );
            let outside = Sandbox::new(&held);
            outside.write(BASELINE, r#"{"entries":{}}"#);
            outside.assert(BLOCK, &idle, 0, &[], "");
            outside.write(CONFIG, &post);
            outside.assert(BLOCK, &idle, 0, &[&unattributed], "");
        }
        let locked = swap(&held, "ttlMinutes: 10 }", "ttlMinutes: 10, locked: true }");
        sandbox.assert(
            BLOCK,
            &calls(&[edit(CONFIG, &held, &locked)]),
            0,
            &[&passed],
            "",
        );

        let sandbox = Sandbox::new(lock);
        sandbox.write(BASELINE, r#"{"entries":{}}"#);
        sandbox.assert(
            BLOCK,
            &session("open", &[edit(CONFIG, lock, &held)]),
            2,
            &[&blocked],
            "'witness' added",
        );
        sandbox.write(CONFIG, &held);
        sandbox.assert(BLOCK, &idle, 0, &[&unattributed], "");
    }
}

#[test]
fn an_edit_whose_result_is_unknown_is_opened_by_no_witness_and_no_posture() {
    // Catches: a deletion, an edit of other text than the file holds, a call with no result, or
    // a second config file let through because no lock could be compared.
    let config = "witness: { token: open, ttlMinutes: 10 }\n";
    let sandbox = Sandbox::new(config);
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    let deletion = json!({ "name": "Edit", "args": { "file_path": CONFIG },
        "fileChange": { "kind": "delete", "path": CONFIG, "pre": config } });
    let creation = json!({ "name": "Edit", "args": { "file_path": CONFIG_YML },
        "fileChange": { "kind": "create", "path": CONFIG_YML, "post": "{}\n" } });
    let bare = |path: &str| json!({ "name": "Edit", "args": { "file_path": path } });
    for call in [
        deletion,
        creation,
        bare(CONFIG),
        bare(CONFIG_YML),
        bare("polydeukes.config.json"),
        edit(CONFIG, "disciplines: [ ]\n", "{}\n"),
    ] {
        for posture in ["advise", "block"] {
            sandbox.assert(
                &["--enforce", posture],
                &session("open", std::slice::from_ref(&call)),
                2,
                &["blocked covenant-check -"],
                "complete edit of its current contents",
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn an_edit_through_a_link_is_an_edit_of_the_config() {
    // Catches: the target compared by name alone, which misses another path of the same file, or
    // a link to a config name that does not exist until the call writes it, and a call without a
    // proven change that carries such a link.
    let sandbox = Sandbox::new(LOCKED);
    fs::create_dir(sandbox.0.join("sub")).expect("the directory is creatable");
    for (link, target) in [("alias", CONFIG), ("dangling", CONFIG_YML)] {
        std::os::unix::fs::symlink(target, sandbox.0.join(link)).expect("the link is creatable");
        let bare = |path: &str| json!({ "name": "Edit", "args": { "file_path": path } });
        let absolute = sandbox.0.join(link);
        let mut below = bare(&format!("../{link}"));
        below
            .as_object_mut()
            .expect("the call is an object")
            .insert("cwd".into(), json!("sub"));
        for call in [
            edit(link, LOCKED, "{}\n"),
            bare(link),
            bare(&absolute.to_string_lossy()),
            below,
        ] {
            sandbox.assert(
                BLOCK,
                &calls(&[call]),
                2,
                &["blocked covenant-check -"],
                "complete edit of its current contents",
            );
        }
    }
    let other = json!({ "name": "Edit", "args": { "file_path": "notes.md" } });
    let (code, _, stderr) = sandbox.check(BLOCK, &calls(&[other]));
    assert_eq!(code, Some(0), "{stderr}");
}

#[cfg(unix)]
#[test]
fn a_call_is_compared_by_the_place_its_path_leads_to() {
    // Catches: an argument compared only as written, which misses a protected path named from
    // the call's own directory or through a link, also one whose target does not exist yet, and
    // a proven change compared with the protected entry as written, which misses a write to the
    // place a protected link leads to. The passing half catches an empty `old_string` read as
    // the working directory, prose or a name too long for a file read as a protected target, and
    // a place outside the root that only shares the name of a protected entry or of its target.
    let sandbox = Sandbox::new("protectedPaths: [gate/inner, real, ../beside]\n");
    let outside = Sandbox::new("{}\n");
    sandbox.write("gate/inner/keep", "");
    sandbox.write("sub/a", "");
    outside.write("real/a", "");
    let root = sandbox.0.to_string_lossy();
    let foreign = outside.0.join("real");
    for (link, target) in [
        ("alias", "gate/inner"),
        ("hop", "alias"),
        ("dangling", "gate/inner/absent"),
        ("real", "stored"),
        ("foreign", &*foreign.to_string_lossy()),
        ("gate/out", &*foreign.to_string_lossy()),
        ("into", "gate/inner"),
        ("loop", "loop"),
    ] {
        std::os::unix::fs::symlink(target, sandbox.0.join(link)).expect("the link is creatable");
    }
    let call = |cwd: Option<&str>, path: &str, new: &str| {
        let args = json!({ "file_path": path, "old_string": "", "new_string": new });
        let mut call = json!({ "name": "Edit", "args": args });
        if let (Some(cwd), Some(fields)) = (cwd, call.as_object_mut()) {
            fields.insert("cwd".into(), json!(cwd));
        }
        calls(&[call])
    };
    let absolute = format!("{root}/alias/new");
    for (cwd, path, entry) in [
        (Some("gate/inner"), "new", "gate/inner"),
        (Some("gate/inner"), "keep", "gate/inner"),
        (Some("gate"), "inner/new", "gate/inner"),
        (Some("sub"), "../gate/x/../inner/new", "gate/inner"),
        (Some("sub"), "../alias/new", "gate/inner"),
        (Some("alias"), "new", "gate/inner"),
        (Some("gate"), "out/../inner/new", "gate/inner"),
        (None, "into/../inner/new", "gate/inner"),
        (None, "alias/new", "gate/inner"),
        (None, "hop/new", "gate/inner"),
        (None, "dangling", "gate/inner"),
        (None, "dangling/new", "gate/inner"),
        (None, &absolute, "gate/inner"),
        (Some("loop"), &absolute, "gate/inner"),
        (None, "stored/new", "real"),
        (Some("sub"), "../../beside/new", "../beside"),
    ] {
        let row = format!("blocked self-mod {entry}");
        let input = call(cwd, path, "z");
        sandbox.assert(BLOCK, &input, 2, &[&row], "would modify protected path");
    }
    let long = "z".repeat(5000);
    for (cwd, path, new) in [
        (Some("gate"), "new", "z"),
        (Some("sub"), "a", "z"),
        (Some("sub"), "../notes.md", "see the alias/new file"),
        (None, "foreign/a", "z"),
        (None, "loop/a", "z"),
        (None, "notes.md", &long),
    ] {
        let (code, _, stderr) = sandbox.check(BLOCK, &call(cwd, path, new));
        assert_eq!(code, Some(0), "{cwd:?} {path}\n{stderr}");
    }
    // A proven path is relative to the root wherever the call was made.
    let proven = made_from("sub", edit("stored/a", "x", "y"));
    let row = "blocked self-mod real";
    sandbox.assert(BLOCK, &calls(&[proven]), 2, &[row], "protected path");
    let namesake = |path: &str| outside.0.join(path).to_string_lossy().into_owned();
    for path in ["stored-other/a", &namesake("real/a"), &namesake("stored/a")] {
        let (code, _, stderr) = sandbox.check(BLOCK, &calls(&[edit(path, "x", "y")]));
        assert_eq!(code, Some(0), "{path}\n{stderr}");
    }
}

#[cfg(unix)]
#[test]
fn a_proven_change_behind_a_protected_link_that_leaves_the_project_is_blocked() {
    // Catches: the protected entry followed only while it stays inside the project, which leaves
    // the files of a linked directory elsewhere open to a change that names them by their place.
    // The passing half catches that place found in the middle of a longer path, which is a copy.
    let sandbox = Sandbox::new("protectedPaths: [real]\n");
    let outside = Sandbox::new("{}\n");
    outside.write("kept/a", "x");
    let kept = outside.0.join("kept");
    std::os::unix::fs::symlink(&kept, sandbox.0.join("real")).expect("the link is creatable");
    let path = fs::canonicalize(kept.join("a")).expect("the file exists");
    let path = path.to_string_lossy();
    let row = "blocked self-mod real";
    let above = delete(&outside.0.to_string_lossy());
    for call in [edit(&path, "x", "y"), above] {
        sandbox.assert(BLOCK, &calls(&[call]), 2, &[row], "protected path");
    }
    let row = "blocked shell-mod real";
    let command = calls(&[shell(&format!("rm {path}"))]);
    sandbox.assert(BLOCK, &command, 2, &[row], "protected path real through");
    let copy = format!("{}/copy{path}", outside.0.to_string_lossy());
    for path in [&*copy, path.trim_start_matches('/')] {
        let (code, _, stderr) = sandbox.check(BLOCK, &calls(&[edit(path, "x", "y")]));
        assert_eq!(code, Some(0), "{path}\n{stderr}");
    }
    // An argument that is only a separator names no directory above the linked one.
    let split = json!({ "name": "Edit", "args": { "file_path": "notes.md", "separator": "/" } });
    let (code, _, stderr) = sandbox.check(BLOCK, &calls(&[split]));
    assert_eq!(code, Some(0), "{stderr}");
}

#[test]
fn a_project_inside_a_directory_named_like_a_protected_entry_is_open() {
    // Catches: a change compared with its absolute place, where the name of the directory the
    // project lies in protects every file of the project.
    let sandbox = Sandbox::new("{}\n");
    let name = sandbox.0.file_name().expect("the project has a name");
    let config = format!("protectedPaths: [{}]\n", name.to_string_lossy());
    sandbox.write("polydeukes.config.yaml", &config);
    let named = json!({ "name": "Edit", "args": { "file_path": "notes.md" } });
    for call in [edit("notes.md", "x", "y"), named] {
        let (code, _, stderr) = sandbox.check(BLOCK, &calls(&[call]));
        assert_eq!(code, Some(0), "{stderr}");
    }
}

#[test]
fn a_change_of_a_name_the_protected_entry_passes_through_is_blocked() {
    // Catches: an entry compared only by the place it leads to. Replacing `gate` changes where
    // `gate/../ordinary` leads, and `gate` is no part of that place.
    let sandbox = Sandbox::new("protectedPaths: [gate/../ordinary]\n");
    let row = "blocked self-mod gate/../ordinary";
    for path in ["gate", "ordinary"] {
        let call = edit(path, "x", "y");
        sandbox.assert(BLOCK, &calls(&[call]), 2, &[row], "protected path");
    }
}

#[cfg(unix)]
#[test]
fn a_change_set_behind_a_protected_link_is_blocked() {
    // Catches: a change set compared with the protected entry as written. Git records the files
    // behind a link only under their real names, so no commit would ever match the entry.
    let sandbox = Sandbox::committed("protectedPaths: [real]\n");
    sandbox.write("stored/a", "x\n");
    std::os::unix::fs::symlink("stored", sandbox.0.join("real")).expect("the link is creatable");
    sandbox.git(&["add", "--", "stored", "real"]);
    sandbox.git(&["commit", "-qm", "files"]);
    sandbox.write("stored/a", "y\n");
    sandbox.git(&["add", "--", "stored"]);
    let diff = sandbox.staged_diff();
    sandbox.assert(DIFF, &diff, 2, &["blocked self-mod real"], "protected path");
}

#[cfg(unix)]
#[test]
fn a_call_on_a_link_inside_a_protected_directory_is_blocked() {
    // Catches: only the link's target compared, though a removal or a replacement changes the
    // link itself, which is an entry of the protected directory, and a proven change compared as
    // written, which misses that entry named through another link. Behind `out/..` the folded
    // path and the one the system follows are two places, and either can be the protected one.
    let sandbox = Sandbox::new("protectedPaths: [gate/inner]\n");
    sandbox.write("other/deep/a", "");
    sandbox.write("ordinary", "");
    sandbox.write("gate/inner/dir/keep", "");
    sandbox.write("sub/a", "");
    for (link, target) in [
        ("alias", "gate/inner"),
        ("sub/into", "../gate/inner/dir"),
        ("gate/inner/item", "../../ordinary"),
        ("out", "other/deep"),
        ("drop", "gate/inner/absent"),
        ("other/fall", "../gate/inner/absent"),
        ("sub/gate", "../other"),
    ] {
        std::os::unix::fs::symlink(target, sandbox.0.join(link)).expect("the link is creatable");
    }
    for (cwd, path) in [
        (".", "alias/item"),
        ("sub", "../alias/item"),
        ("alias", "item"),
        (".", "sub/into/../item"),
        (".", "out/../alias/item"),
        (".", "out/../drop"),
        (".", "out/../fall"),
        ("sub/gate/inner", "new"),
    ] {
        let call = json!({ "name": "Edit", "args": { "target": path }, "cwd": cwd });
        let row = "blocked self-mod gate/inner";
        sandbox.assert(BLOCK, &calls(&[call]), 2, &[row], "protected path");
    }
    for proven in [delete("alias/item"), edit("alias/item", "x", "y")] {
        let row = "blocked self-mod gate/inner";
        sandbox.assert(BLOCK, &calls(&[proven]), 2, &[row], "protected path");
    }
    let ordinary = json!({ "name": "Edit", "args": { "target": "ordinary" } });
    for call in [ordinary, edit("ordinary", "x", "y")] {
        let (code, _, stderr) = sandbox.check(BLOCK, &calls(&[call]));
        assert_eq!(code, Some(0), "{stderr}");
    }
}

/// The calls in a session whose evidence is kept in the file at `evidence`.
fn recorded(evidence: &str, call: &Value) -> String {
    let mut input: Value =
        serde_json::from_str(&calls(std::slice::from_ref(call))).expect("the input is JSON");
    input
        .as_object_mut()
        .expect("the input is an object")
        .insert(
            "session".into(),
            json!({ "evidencePath": evidence, "toolCalls": [], "userMessages": [] }),
        );
    input.to_string()
}

/// An `Edit` that proves no change, made from `cwd`.
fn unproven(cwd: &str, args: &Value) -> Value {
    json!({ "name": "Edit", "args": args, "cwd": cwd })
}

fn assert_record_blocked(sandbox: &Sandbox, evidence: &str, call: &Value) {
    let row = format!("blocked transcript-mod {evidence}");
    sandbox.assert(
        BLOCK,
        &recorded(evidence, call),
        2,
        &[&row],
        "the session transcript",
    );
}

#[cfg(unix)]
#[test]
fn a_call_that_reaches_the_session_record_by_another_spelling_is_blocked() {
    // Catches: the evidence file compared with the target as text, which misses it named from
    // the call's own directory, by a root-relative path, or through a link to it or to its
    // directory, in a proven change as in a call that proves none.
    let sandbox = Sandbox::new("protectedPaths: [gate]\n");
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    sandbox.write("records/s.jsonl", "x");
    for (link, target) in [("via", "records"), ("file", "records/s.jsonl")] {
        std::os::unix::fs::symlink(target, sandbox.0.join(link)).expect("the link is creatable");
    }
    let evidence = sandbox.0.join("records/s.jsonl");
    let evidence = evidence.to_string_lossy();
    for (cwd, path) in [("records", "s.jsonl"), (".", "via/s.jsonl"), (".", "file")] {
        let args = json!({ "file_path": path, "old_string": "", "new_string": "z" });
        assert_record_blocked(&sandbox, &evidence, &unproven(cwd, &args));
    }
    for call in [
        made_from("records", edit("records/s.jsonl", "x", "y")),
        edit("via/s.jsonl", "x", "y"),
        delete("file"),
    ] {
        assert_record_blocked(&sandbox, &evidence, &call);
    }
    // The text of an edit is no path, but what it mentions is still compared as written.
    let args = json!({ "file_path": "notes.md", "new_string": evidence });
    assert_record_blocked(&sandbox, &evidence, &unproven(".", &args));
}

#[cfg(unix)]
#[test]
fn a_record_path_spelled_through_a_link_is_the_file_it_leads_to() {
    // Catches: only the target followed through links, which misses a record the host names
    // through one, inside the project or outside it.
    let sandbox = Sandbox::new("protectedPaths: [gate]\n");
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    let outside = Sandbox::new("{}\n");
    for (base, link, target) in [
        (&sandbox, "file", "records/s.jsonl"),
        (&outside, "via", "records"),
    ] {
        base.write("records/s.jsonl", "x");
        std::os::unix::fs::symlink(target, base.0.join(link)).expect("the link is creatable");
    }
    for (base, spelled) in [(&sandbox, "file"), (&outside, "via/s.jsonl")] {
        let evidence = base.0.join(spelled).to_string_lossy().into_owned();
        let real = fs::canonicalize(&evidence).expect("the record exists");
        assert_record_blocked(
            &sandbox,
            &evidence,
            &edit(&real.to_string_lossy(), "x", "y"),
        );
    }
}

#[test]
fn a_call_beside_the_session_record_passes() {
    // Catches: the directory of the record, or a record of the same name elsewhere, taken for the
    // record, and the text of an edit read as its target: a proven change of another file that
    // mentions the record, and a name read as a path below the call's directory.
    let sandbox = Sandbox::new("protectedPaths: [gate]\n");
    sandbox.write("records/s.jsonl", "x");
    sandbox.write("records/other.jsonl", "x");
    let evidence = sandbox.0.join("records/s.jsonl");
    let evidence = evidence.to_string_lossy();
    let args = json!({ "file_path": "other.jsonl", "new_string": "s.jsonl" });
    let mentioning = json!({ "name": "Edit", "args": { "new_string": evidence },
        "fileChange": { "kind": "modify", "path": "notes.md", "pre": "x", "post": evidence } });
    for call in [
        mentioning,
        edit("records/other.jsonl", "x", "y"),
        edit("elsewhere/records/s.jsonl", "x", "y"),
        delete("records"),
        unproven("records", &args),
    ] {
        let (code, _, stderr) = sandbox.check(BLOCK, &recorded(&evidence, &call));
        assert_eq!(code, Some(0), "{call}\n{stderr}");
    }
}

#[test]
fn text_an_unproven_call_would_write_is_no_path_below_its_directory() {
    // Catches: the text of an edit joined to a protected working directory, which blocks every
    // edit made from there, and the opposite: an argument of an unknown name left unread because
    // the call also carries a known path.
    let sandbox = Sandbox::new("protectedPaths: [gate/inner]\n");
    sandbox.write("gate/inner/keep", "");
    let outside = "../../notes.md";
    let edits = json!([{ "old_string": "a", "new_string": "hello" }]);
    for (args, exit) in [
        (
            json!({ "file_path": outside, "old_string": "", "new_string": "hello" }),
            0,
        ),
        (json!({ "file_path": outside, "edits": edits }), 0),
        (json!({ "file_path": outside, "content": "hello" }), 0),
        (json!({ "Path": outside, "Content": "hello" }), 0),
        (
            json!({ "Path": outside, "Target": "a", "Replacement": "hello" }),
            0,
        ),
        (
            json!({ "notebook_path": outside, "new_source": "x", "cell_id": "c", "cell_type": "code", "edit_mode": "insert" }),
            0,
        ),
        (
            json!({ "file_path": "new", "old_string": "", "new_string": "hello" }),
            2,
        ),
        (json!({ "file_path": outside, "destination": "new" }), 2),
        (
            json!({ "file_path": outside, "content": { "path": "new" } }),
            2,
        ),
        (json!({ "file_path": outside, "note": "" }), 0),
        // What the text itself mentions is still compared as written.
        (
            json!({ "file_path": outside, "new_string": "gate/inner/keep" }),
            2,
        ),
    ] {
        let call = json!({ "name": "Edit", "args": args, "cwd": "gate/inner" });
        let (code, _, stderr) = sandbox.check(BLOCK, &calls(&[call]));
        assert_eq!(code, Some(exit), "{args}\n{stderr}");
    }
}

/// Protected entries `gate/inner` and `real`, links that lead to them, to the config and to the
/// session record `rec/s.jsonl`, and a link below `gate/inner` that leads out of it.
#[cfg(unix)]
fn linked() -> Sandbox {
    let sandbox = Sandbox::new("protectedPaths: [gate/inner, real]\n");
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    for path in [
        "gate/inner/keep",
        "stored/a",
        "sub/deeper/a",
        "ordinary",
        "other/deep/a",
        "-dash/a",
        "d$/a",
        "~/a",
        "rec/s.jsonl",
        "rec/other",
    ] {
        sandbox.write(path, "x");
    }
    for (link, target) in [
        ("alias", "gate/inner"),
        ("gate/inner/item", "../../ordinary"),
        ("real", "stored"),
        ("conf.yaml", CONFIG),
        ("recs", "rec"),
        ("two words", "gate/inner"),
        ("out", "other/deep"),
        ("other/fall", "../gate/inner/absent"),
        ("other/log", "../rec/s.jsonl"),
        ("~/quoted", "../gate/inner"),
    ] {
        std::os::unix::fs::symlink(target, sandbox.0.join(link)).expect("the link is creatable");
    }
    sandbox
}

/// Asserts that each `(cwd, command, entry, reason)` is blocked at the entry for the reason.
#[cfg(unix)]
fn assert_reached(sandbox: &Sandbox, cases: &[(&str, &str, &str, &str)]) {
    for (cwd, command, entry, reason) in cases {
        let input = calls(&[made_from(cwd, shell(command))]);
        let (code, rows, stderr) = sandbox.check(BLOCK, &input);
        assert_eq!(code, Some(2), "{cwd} {command}\n{stderr}");
        let row = format!("blocked shell-mod {entry}");
        assert!(rows.contains(&row), "{command}: {rows:?}");
        assert!(stderr.contains(reason), "{command}\n{stderr}");
    }
}

#[cfg(unix)]
#[test]
fn a_command_that_reaches_a_protected_path_through_a_link_is_blocked() {
    // Catches: a word or a redirect target compared only as written; a home spelling, a path
    // glued to an option or a quoted name with a space left unread; and an unreadable span not
    // compared. The last case catches the new reason replacing the one for a path named as
    // written.
    let sandbox = linked();
    let gate = "reaches protected path gate/inner through";
    let real = "reaches protected path real through";
    let config = format!("reaches protected path {CONFIG} through");
    let glued = format!("tar -C{}/alias -xf x", sandbox.0.to_string_lossy());
    let user = sandbox.0.file_name().expect("the project has a name");
    let named = format!("rm ~{}/alias/item", user.to_string_lossy());
    let reason = "rm reaches protected path gate/inner through alias/item";
    let unread = "untokenizable command line reaches protected path gate/inner";
    let written = "rm mentions protected path gate/inner without read-only proof";
    let cases = [
        ("rm alias/item", "gate/inner", reason),
        ("echo x > alias/keep", "gate/inner", gate),
        ("echo x > stored/a", "real", real),
        ("rm -r stored", "real", real),
        ("sed -i s/a/b/ conf.yaml", CONFIG, &*config),
        ("cp x --target-directory=alias", "gate/inner", gate),
        ("tar -xf x -Calias", "gate/inner", gate),
        ("tar -xf x -C'two words'", "gate/inner", gate),
        (&glued, "gate/inner", gate),
        ("rm 'two words'", "gate/inner", gate),
        ("rm ~/alias/item", "gate/inner", gate),
        ("rm '~/quoted'", "gate/inner", gate),
        ("echo $(rm alias/item)", "gate/inner", gate),
        ("echo $(rm \"alias/item\")", "gate/inner", gate),
        ("echo $(cat x>alias/item)", "gate/inner", gate),
        ("X=`rm alias/item`", "gate/inner", gate),
        (&named, "gate/inner", gate),
        ("rm $HOME/alias/item", "gate/inner", gate),
        ("rm ${HOME}/alias/item", "gate/inner", gate),
        ("rm alias/*", "gate/inner", gate),
        ("bash -c \"rm alias/item\"", "gate/inner", gate),
        ("echo \"alias/item", "gate/inner", unread),
        ("rm alias/item gate/inner/keep", "gate/inner", written),
    ]
    .map(|(command, entry, reason)| (".", command, entry, reason));
    assert_reached(&sandbox, &cases);
}

#[cfg(unix)]
#[test]
fn a_block_names_the_path_outside_the_project_that_only_shares_a_protected_name() {
    // Catches: a reason that reads as if a file of this project changed; and the addition made
    // where it is not certain: beside a path inside, for a value or a directory only the shell
    // knows, for an entry that is outside itself or through a link, and for a place outside that
    // the text cannot settle.
    let sandbox = Sandbox::new("protectedPaths: [gate, away, /srv/shared]\n");
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    std::os::unix::fs::symlink("/srv/away", sandbox.0.join("away")).expect("creatable");
    let inside = format!("rm {}/gate", sandbox.0.to_string_lossy());
    let config = format!("echo a > /srv/x/{CONFIG}");
    let config_path = format!("/srv/x/{CONFIG}");
    for (cwd, command, named) in [
        (".", "echo a > /srv/x/gate", Some("/srv/x/gate")),
        (".", &*config, Some(&*config_path)),
        (".", "rm /srv/x/gate/a /srv/y/gate", Some("/srv/x/gate/a")),
        (".", "cd /opt && rm /srv/x/gate", Some("/srv/x/gate")),
        ("../elsewhere", "rm gate", Some("../elsewhere/gate")),
        (".", "rm gate", None),
        (".", &*inside, None),
        (".", "cp /srv/x/gate gate", None),
        (".", "cp gate /srv/x/gate", None),
        (".", "rm /srv/$X/gate", None),
        (".", "rm /srv/x/../gate", None),
        (".", "cd /srv/x && rm gate", None),
        ("../elsewhere", "cd ../project; rm gate", None),
        ("../elsewhere", "rm ~/x/gate", None),
        ("../elsewhere", "echo gate", None),
        ("../elsewhere", "rm C:x/gate", None),
        (".", "rm /srv/away/a", None),
        (".", "rm /srv/shared/a", None),
        (".", "rm /srv/x/gate `", None),
    ] {
        let input = calls(&[made_from(cwd, shell(command))]);
        let (code, _, stderr) = sandbox.check(BLOCK, &input);
        assert_eq!(code, Some(2), "{cwd} {command}\n{stderr}");
        let added = stderr.split_once(" (matched by name: ").map(|(_, rest)| {
            rest.split_once(" is outside the project; use a file tool to change it)")
        });
        assert_eq!(
            added.map(|rest| rest.map(|(path, _)| path)),
            named.map(Some),
            "{cwd} {command}\n{stderr}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_command_is_read_from_every_directory_it_may_run_in() {
    // Catches: a relative word read from the root instead of the call's directory or the one a
    // `cd` or `pushd` named, a `cd` that
    // replaces the directories before it, though it may fail or be undone; and one in a group, after
    // `--` or to a quoted name left unread; a third `cd` in a row or one back to a known directory
    // that loses where they led to; a `cd` without a target.
    // Behind `out/..` the shell goes back to the project and the system to `other`, and either
    // can lead to the protected path.
    let sandbox = linked();
    let gate = "rm reaches protected path gate/inner through";
    let cases = [
        ("sub", "rm ../alias/item"),
        (".", "cd sub && rm ../alias/item"),
        (".", "pushd sub && rm ../alias/item"),
        (".", "cd sub && cd deeper && rm ../../alias/item"),
        (".", "cd 1; cd 2; cd 3; rm ../../../alias/item"),
        (".", "cd sub; cd ..; cd sub; cd deeper; rm ../../alias/item"),
        ("sub", "cd && rm alias/item"),
        ("sub", "cd -P -- && rm alias/item"),
        (".", "cd -P sub/deeper && rm ../../alias/item"),
        (".", "cd ~/sub && rm ../alias/item"),
        (".", "cd missing || rm alias/item"),
        (".", "cd sub && cd missing || rm ../alias/item"),
        (".", "cd sub; cd deeper; cd -; rm ../alias/item"),
        (".", "cd sub/deeper; cd -; cd other && rm ../alias/item"),
        (".", "cd 1; cd 2; cd 3; cd 4; cd 5; cd 6; rm alias/item"),
        (".", "X=1 cd sub && rm ../alias/item"),
        (".", "{ cd sub; rm ../alias/item; }"),
        (".", "(cd sub && rm ../alias/item)"),
        (".", "cd -- -dash && rm ../alias/item"),
        (".", "cd 'd$' && rm ../alias/item"),
        ("sub", "cd ../out/.. && rm alias/item"),
        (".", "cd out/.. && rm fall"),
        ("sub/../out/..", "rm alias/item"),
        ("out/..", "rm fall"),
        (".", "rm out/absent/../../fall/new"),
    ]
    .map(|(cwd, command)| (cwd, command, "gate/inner", gate));
    assert_reached(&sandbox, &cases);
}

#[cfg(unix)]
#[test]
fn a_command_that_reaches_no_protected_path_through_a_link_passes() {
    // Catches: the root or its parent taken for what lies below it, a read of an ordinary file
    // that a link below a protected directory leads to, the text `echo` and `printf` print or
    // the name of the command read as a target, the directory of the session record taken for
    // the record, a `cd` target with a variable, a substitution or a glob read literally, and a
    // variable other than the home directory read as a path.
    let sandbox = linked();
    let evidence = sandbox.0.join("rec/s.jsonl");
    let evidence = evidence.to_string_lossy();
    for command in [
        "ls .",
        "ls ..",
        "cat ordinary",
        "echo stored",
        "printf stored",
        "stored/a --help",
        "ls sub",
        "cat recs/other",
        "cd $S && rm ../alias/item",
        "cd `pwd` && rm ../alias/item",
        "cd s?b && rm ../alias/item",
        r#"rm "$PWD"/alias/item"#,
    ] {
        let (code, rows, stderr) = sandbox.check(BLOCK, &recorded(&evidence, &shell(command)));
        assert_eq!(code, Some(0), "{command}\n{stderr}");
        assert!(
            rows.iter().all(|row| !row.starts_with("blocked")),
            "{command}: {rows:?}"
        );
    }
}

#[test]
fn a_glob_that_may_expand_to_a_protected_path_is_blocked() {
    // Catches: a word with `*` or `?` compared only as written; a path above or below the entry,
    // a hidden name or a redirect target left out; a glob read from the root instead of the
    // directory the shell is in; and an absolute glob dropped after a `cd` only the shell knows
    // or when it stands for the project itself; and one made longer than a path by repeating `*`.
    let entry = "packages/core/dist";
    let sandbox = Sandbox::new(&format!(
        "protectedPaths: [lefthook.yml, {entry}, .hooks/run]\n"
    ));
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    let absolute = sandbox.0.join("lefthook.*");
    let absolute = format!("cd $DIR && rm {}", absolute.to_string_lossy());
    let long = format!("lefthook.{}", "*".repeat(5000));
    let above = sandbox.0.parent().expect("the project has a parent");
    let above = above.join("*").join("lefthook.*");
    let above = format!("rm {}", above.to_string_lossy());
    for (cwd, command, word, blocked) in [
        (
            ".",
            "sed -i s/a/b/ polydeukes.config.*",
            "polydeukes.config.*",
            CONFIG,
        ),
        (
            ".",
            "rm polydeukes.config.y?ml",
            "polydeukes.config.y?ml",
            CONFIG,
        ),
        (".", "echo x > lefthook.y*", "lefthook.y*", "lefthook.yml"),
        (".", "rm l*h*k.y*l", "l*h*k.y*l", "lefthook.yml"),
        (
            ".",
            "rm packages/*/dist/index.js",
            "packages/*/dist/index.js",
            entry,
        ),
        (".", "rm packages/core/d*", "packages/core/d*", entry),
        (".", "rm -r packages/*", "packages/*", entry),
        (".", "rm .*/run", ".*/run", ".hooks/run"),
        (".", "rm ~/lefthook.*", "~/lefthook.*", "lefthook.yml"),
        ("packages", "rm */dist/index.js", "*/dist/index.js", entry),
        (
            ".",
            "cd docs; cd ..; rm lefthook.*",
            "lefthook.*",
            "lefthook.yml",
        ),
        (
            ".",
            "cd $DIR; cd ~ && rm lefthook.*",
            "lefthook.*",
            "lefthook.yml",
        ),
        (".", &absolute, "lefthook.*", "lefthook.yml"),
        (".", &above, "lefthook.*", "lefthook.yml"),
        (".", &format!("rm {long}"), &long, "lefthook.yml"),
    ] {
        let (code, rows, stderr) = sandbox.check(BLOCK, &calls(&[made_from(cwd, shell(command))]));
        assert_eq!(code, Some(2), "{command}\n{stderr}");
        let row = format!("blocked shell-mod {blocked}");
        assert!(rows.contains(&row), "{command}: {rows:?}");
        assert!(
            stderr.contains(&format!("{word} to protected path {blocked}")),
            "{command}\n{stderr}"
        );
    }
    // A name the glob leaves visible keeps its own reason.
    let (_, _, stderr) = sandbox.check(BLOCK, &calls(&[shell("rm packages/core/dist/*")]));
    assert!(stderr.contains("inside an opaque token"), "{stderr}");
}

#[test]
fn a_glob_that_expands_to_no_protected_path_passes() {
    // Catches: a glob taken for any name; a part of a word read as a glob of its own; a quoted
    // glob, the name of the command or the text `echo` prints expanded; `*` matched with a hidden
    // name; the parents of the project taken for what lies below them; and a glob read from the
    // project after a `cd` that leaves it or that only the shell knows; a path below
    // a file; and a path in the project taken for one outside it.
    let sandbox = Sandbox::new(
        "protectedPaths: [lefthook.yml, packages/core/dist, .hooks/run, /srv/shared/x]\n",
    );
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    sandbox.write("lefthook.yml", "x");
    let above = sandbox.0.parent().expect("the project has a parent");
    let above = format!("ls {}/*", above.to_string_lossy());
    let evidence = sandbox.0.join("rec/s.jsonl");
    let evidence = evidence.to_string_lossy();
    for command in [
        "cat docs/*.md",
        "grep x *.md",
        "ls packages/w*",
        "ls packages/*/src",
        "cat lefthook.y?",
        "cat ?lefthook.yml",
        "rm */run",
        "ls */src",
        "ls s*/shared",
        "ls -d l*/",
        "rm \"lefthook.y*\"",
        "find . -name '*.yml'",
        "grep --include=*.yml x docs",
        "echo lefthook.*",
        "packages/*/dist/run --help",
        "cd docs && ls && cat *",
        "cd /tmp/other && cat *",
        "cd $DIR && cat *",
        "popd; cat *",
        "cat \"$HOME/*.yml\"",
        "ls rec/*/s.jsonl",
        "ls rec/*/",
        "ls r*",
        &above,
    ] {
        let (code, rows, stderr) = sandbox.check(BLOCK, &recorded(&evidence, &shell(command)));
        assert_eq!(code, Some(0), "{command}\n{stderr}");
        assert!(
            rows.iter().all(|row| !row.starts_with("blocked")),
            "{command}: {rows:?}"
        );
    }
}

#[test]
fn a_glob_that_may_expand_to_the_session_record_is_blocked() {
    // Catches: the record left out of the comparison of globs.
    let sandbox = Sandbox::new("{}\n");
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    let evidence = sandbox.0.join("rec/s.jsonl");
    let evidence = evidence.to_string_lossy();
    sandbox.assert(
        BLOCK,
        &recorded(&evidence, &shell("rm ~/rec/*.jsonl")),
        2,
        &[
            &format!("blocked transcript-mod {evidence}"),
            "skipped shell-unjudgeable -",
        ],
        &format!("rm may expand ~/rec/*.jsonl to the session transcript {evidence}"),
    );
}

#[test]
fn a_brace_list_is_judged_as_the_words_the_shell_makes_of_it() {
    // Catches: a list read as one word; an item, the text before or after it, a second list or a
    // list inside an item dropped; an unmatched brace that hides the list after it; items out of
    // order; and a redirect target left whole.
    let sandbox = Sandbox::new("protectedPaths: [lefthook.yml, packages/core/dist]\n");
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    for (command, entry) in [
        ("touch polydeukes.config.{yaml,json}", CONFIG),
        ("rm {README.md,lefthook.yml}", "lefthook.yml"),
        ("cp lefthook.yml{,.bak}", "lefthook.yml"),
        ("rm {a,left}{b,hook}.yml", "lefthook.yml"),
        ("rm {a,{b,left}hook}.yml", "lefthook.yml"),
        ("rm {x/../lefthook{.bak,.yml}", "lefthook.yml"),
        ("rm {x}/../lefthook,a}.yml", "lefthook.yml"),
        ("rm \"left\"{a,hook.yml}", "lefthook.yml"),
        ("rm \"\"{},lefthook.yml}", "lefthook.yml"),
        ("rm {lefthook.yml,packages/core/dist}", "lefthook.yml"),
        ("rm {packages/core/dist,lefthook.yml}", "packages/core/dist"),
        ("echo x > lefthook.{bak,yml}", "lefthook.yml"),
        ("rm packages/{web,core}/dist/a.js", "packages/core/dist"),
    ] {
        let (code, rows, stderr) = sandbox.check(BLOCK, &calls(&[shell(command)]));
        assert_eq!(code, Some(2), "{command}\n{stderr}");
        assert_eq!(rows, [format!("blocked shell-mod {entry}")], "{command}");
    }
    // Ten lists make 1,024 words, and the text of the steps between is not theirs.
    let many = format!(
        "rm docs/../docs/../docs/../lefthook.yml{}",
        "{,x}".repeat(10)
    );
    let (code, _, stderr) = sandbox.check(BLOCK, &calls(&[shell(&many)]));
    assert_eq!(code, Some(2), "{stderr}");
    // The words of a list with a glob are globs.
    let (_, _, stderr) = sandbox.check(BLOCK, &calls(&[shell("rm l{x,efthook.y*}")]));
    assert!(stderr.contains("rm may expand lefthook.y*"), "{stderr}");
    // An empty item is no word, so `rm` is the command.
    let (_, _, stderr) = sandbox.check(BLOCK, &calls(&[shell("{,rm} lefthook.yml")]));
    assert!(stderr.contains("rm mentions"), "{stderr}");
}

#[test]
fn a_brace_list_that_names_no_protected_path_passes() {
    // Catches: a quoted or escaped brace or comma, or braces without a comma, read as a list; and
    // the text after a list left off an item.
    let sandbox = Sandbox::new("protectedPaths: [lefthook.yml]\n");
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    for command in [
        "cat docs/{a,b}.md",
        "rm {lefthook.yml,a}.bak",
        "rm \"lefthook.{yml,bak}\"",
        "rm lefthook.\\{yml,bak\\}",
        "rm lefthook.{yml','bak}",
        "rm lefthook.{yml}",
        "rm {},lefthook.yml}",
        "rm lefthook.{yml,bak",
    ] {
        let (code, rows, stderr) = sandbox.check(BLOCK, &calls(&[shell(command)]));
        assert_eq!(code, Some(0), "{command}\n{stderr}");
        assert_eq!(rows, ["passed covenant-check -"], "{command}");
    }
}

#[test]
fn a_variable_with_commas_is_no_brace_list() {
    // Catches: `${` read as the start of a list, which hides the name between its commas
    // or the list around it.
    let sandbox = Sandbox::new("protectedPaths: [lefthook.yml]\n");
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    for command in [
        "rm x${X:-a,lefthook.yml,b}",
        "rm {a${X,b},lefthook.yml}",
        "rm ${X:-{a,lefthook.yml,b}}",
    ] {
        let (code, _, stderr) = sandbox.check(BLOCK, &calls(&[shell(command)]));
        assert_eq!(code, Some(2), "{command}\n{stderr}");
    }
    // A quoted `$` is text, so the list after it is one.
    let sandbox = Sandbox::new("protectedPaths: [$a]\n");
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    for command in ["rm '$'{a,b}", "rm \\${a,b}"] {
        let (code, _, stderr) = sandbox.check(BLOCK, &calls(&[shell(command)]));
        assert_eq!(code, Some(2), "{command}\n{stderr}");
    }
}

#[test]
fn a_brace_list_of_too_many_words_is_recorded_as_skipped() {
    // Catches: a list whose words outgrow memory, by their number, empty ones included, or by their
    // length; lists so deep that the steps between take seconds; and one left whole that is
    // recorded as passed.
    let sandbox = Sandbox::new("{}\n");
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    let items = vec!["a"; 600].join(",");
    for command in [
        format!("rm {}", "{a,b}".repeat(20)),
        format!("rm {}", "{,}".repeat(40)),
        format!("rm {{{}a}}", "a,".repeat(2000)),
        format!("rm {}{{{items}}}", "x".repeat(300)),
        format!(
            "rm {}{}{}",
            "{,".repeat(600),
            "x".repeat(1000),
            "}".repeat(600)
        ),
    ] {
        let (code, rows, stderr) = sandbox.check(BLOCK, &calls(&[shell(&command)]));
        assert_eq!(code, Some(0), "{stderr}");
        assert_eq!(rows, ["skipped shell-unjudgeable -"]);
    }
}

#[test]
fn a_brace_list_that_names_the_session_record_is_blocked() {
    // Catches: the record left out of the comparison of the words of a list.
    let sandbox = Sandbox::new("{}\n");
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    let evidence = sandbox.0.join("rec/s.jsonl");
    let evidence = evidence.to_string_lossy();
    sandbox.assert(
        BLOCK,
        &recorded(&evidence, &shell("rm ~/rec/{other,s}.jsonl")),
        2,
        &[&format!("blocked transcript-mod {evidence}")],
        "names the session transcript",
    );
}

#[test]
fn a_directory_above_the_project_is_not_above_an_absolute_entry_inside_it() {
    // Catches: an entry taken to lie outside the project because it is spelled from the root,
    // which blocks every command that names `..`.
    let sandbox = Sandbox::new("{}\n");
    let entry = sandbox.0.join("gate");
    sandbox.write(CONFIG, &json!({ "protectedPaths": [entry] }).to_string());
    let above = calls(&[shell("ls ..")]);
    let (code, _, stderr) = sandbox.check(BLOCK, &above);
    assert_eq!(code, Some(0), "{stderr}");
}

#[cfg(unix)]
#[test]
fn a_command_that_reaches_the_session_record_through_a_link_is_blocked() {
    // Catches: the record compared with a shell word as text only, which misses it behind a
    // link, below the directory a `cd` named, or spelled from the home directory.
    let sandbox = linked();
    let evidence = sandbox.0.join("rec/s.jsonl");
    let evidence = evidence.to_string_lossy();
    for (command, word) in [
        ("rm recs/s.jsonl", "recs/s.jsonl"),
        ("cd rec && rm s.jsonl", "s.jsonl"),
        ("rm ~/recs/s.jsonl", "~/recs/s.jsonl"),
    ] {
        sandbox.assert(
            BLOCK,
            &recorded(&evidence, &shell(command)),
            2,
            &[&format!("blocked transcript-mod {evidence}")],
            &format!("rm reaches the session transcript {evidence} through {word}"),
        );
    }
    // The record named as written keeps its own reason. A relative word is joined to the directory
    // `pdks` runs in, which macOS spells without the link its temporary directory lies behind.
    let real = fs::canonicalize(&*evidence).expect("the record exists");
    let real = real.to_string_lossy();
    for (evidence, command) in [
        (&evidence, "rm ~/rec/s.jsonl"),
        (&real, "rm .//rec/s.jsonl"),
    ] {
        let (_, _, stderr) = sandbox.check(BLOCK, &recorded(evidence, &shell(command)));
        assert!(
            stderr.contains("rm names the session transcript"),
            "{command}\n{stderr}"
        );
    }
    let behind = made_from("out/..", shell("rm log"));
    assert_record_blocked(&sandbox, &evidence, &behind);
}

#[cfg(unix)]
#[test]
fn a_link_to_the_config_is_judged_before_any_other_protected_path() {
    // Catches: the config behind a link compared after the listed entries, which lets a caller
    // that only records breaks run a command that rewrites the policy.
    let sandbox = Sandbox::new("protectedPaths: [gate]\n");
    std::os::unix::fs::symlink(CONFIG, sandbox.0.join("conf.yaml")).expect("the link is creatable");
    sandbox.assert(
        &["--enforce", "advise"],
        &calls(&[shell("rm gate conf.yaml")]),
        2,
        &[&format!("blocked shell-mod {CONFIG}")],
        "",
    );
}

#[test]
fn a_config_edit_beside_a_protected_file_or_a_second_edit_is_refused() {
    // Catches: one witness opening two kinds of protection, and two edits of the config judged
    // against the same starting text.
    let sandbox = Sandbox::new(LOCKED);
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    let harmless = edit(CONFIG, LOCKED, &format!("{LOCKED}# note\n"));
    for (other, reason) in [
        (edit("gate", "a", "b"), "separately from protected files"),
        (harmless.clone(), "multiple edits"),
    ] {
        sandbox.assert(
            BLOCK,
            &session("open", &[harmless.clone(), other]),
            2,
            &["blocked covenant-check -"],
            reason,
        );
    }
    let (code, _, stderr) = sandbox.check(BLOCK, &calls(&[harmless, edit("notes.md", "a", "b")]));
    assert_eq!(code, Some(0), "{stderr}");
}

#[test]
fn the_config_is_protected_from_the_shell_and_whole_only_when_it_is_listed() {
    // Catches: a command that writes the config passed because the file is no longer listed, and
    // a config its owner listed edited like any other file.
    let sandbox = Sandbox::new("disciplines: []\n");
    let sed = format!("sed -i s/a/b/ {CONFIG}");
    for command in [&sed, &format!("echo x > {CONFIG}"), &format!("rm {CONFIG}")] {
        sandbox.assert(
            BLOCK,
            &calls(&[shell(command)]),
            2,
            &[&format!("blocked shell-mod {CONFIG}")],
            "",
        );
    }
    // One command can remove every lock, so a caller that only records breaks is stopped as well.
    let sandbox = Sandbox::new("protectedPaths: [gate]\n");
    let advise = &["--enforce", "advise"][..];
    for command in [
        &sed,
        &format!("echo x > {CONFIG}"),
        &format!("rm {CONFIG}"),
        &format!("rm gate {CONFIG}"),
        &format!("rm gate; rm {CONFIG}"),
    ] {
        for flags in [&[][..], advise] {
            sandbox.assert(
                flags,
                &calls(&[shell(command)]),
                2,
                &[&format!("blocked shell-mod {CONFIG}")],
                "",
            );
        }
    }
    let row = "advised shell-mod gate";
    sandbox.assert(advise, &calls(&[shell("rm gate")]), 0, &[row], "");

    let listed = format!("protectedPaths: [{CONFIG}]\n");
    let sandbox = Sandbox::new(&listed);
    sandbox.assert(
        BLOCK,
        &calls(&[edit(CONFIG, &listed, &format!("{listed}# note\n"))]),
        2,
        &[&format!("blocked self-mod {CONFIG}")],
        "",
    );
    sandbox.assert(
        BLOCK,
        &calls(&[shell(&sed)]),
        2,
        &[&format!("blocked shell-mod {CONFIG}")],
        "",
    );
}

#[test]
fn a_locked_item_changed_outside_every_call_is_unattributed_once() {
    // Catches: a script's change of a lock that leaves no row, and a row for a change that no
    // lock covers.
    let unattributed = format!("unattributed baseline {CONFIG}");
    let idle = session("hello", &[]);
    for (name, text) in weakened() {
        let sandbox = Sandbox::new(LOCKED);
        sandbox.write(BASELINE, r#"{"entries":{}}"#);
        sandbox.assert(BLOCK, &idle, 0, &[], "");
        sandbox.write(CONFIG, &text);
        let (_, rows, _) = sandbox.check(BLOCK, &idle);
        assert_eq!(rows, [unattributed.as_str()], "{name}");
        sandbox.assert(BLOCK, &idle, 0, &[], "");
    }
    for text in [
        swap(LOCKED, "why: first", "why: second"),
        swap(LOCKED, "id: loose", "id: other"),
        swap(LOCKED, "[gate]", "[gate, door]"),
        swap(
            LOCKED,
            "token: open, ttlMinutes: 10",
            "ttlMinutes: 10, token: open",
        ),
        swap(LOCKED, "draft: true }", "draft: true, locked: true }"),
        format!("# note\n{LOCKED}"),
    ] {
        let sandbox = Sandbox::new(LOCKED);
        sandbox.write(BASELINE, r#"{"entries":{}}"#);
        sandbox.assert(BLOCK, &idle, 0, &[], "");
        sandbox.write(CONFIG, &text);
        sandbox.assert(BLOCK, &idle, 0, &[], "");
    }
}

#[test]
fn a_judged_change_of_a_lock_is_attributed_and_a_later_one_is_not() {
    // Catches: a change a person opened reported as tampering, a blocked edit that excuses the
    // write made anyway, and an advised discipline row taken for a judgment of the lock.
    let unattributed = format!("unattributed baseline {CONFIG}");
    let weak = swap(LOCKED, "    locked: true\n", "");
    let idle = session("hello", &[]);
    let edited = [edit(CONFIG, LOCKED, &weak)];
    let start = || {
        let sandbox = Sandbox::new(LOCKED);
        sandbox.write(BASELINE, r#"{"entries":{}}"#);
        sandbox.assert(BLOCK, &idle, 0, &[], "");
        sandbox
    };

    let opened = start();
    let witnessed = format!("witnessed policy-lock {CONFIG}");
    opened.assert(BLOCK, &session("open", &edited), 0, &[&witnessed], "");
    opened.write(CONFIG, &weak);
    opened.assert(BLOCK, &idle, 0, &[], "");
    opened.write(CONFIG, "{}\n");
    opened.assert(BLOCK, &idle, 0, &[&unattributed], "");

    // Another call may run before the opened change lands.
    let late = start();
    late.assert(BLOCK, &session("open", &edited), 0, &[&witnessed], "");
    late.assert(BLOCK, &idle, 0, &[], "");
    late.write(CONFIG, &weak);
    late.assert(BLOCK, &idle, 0, &[], "");

    let refused = start();
    let blocked = format!("blocked policy-lock {CONFIG}");
    refused.assert(BLOCK, &session("hello", &edited), 2, &[&blocked], "");
    refused.write(CONFIG, &weak);
    refused.assert(BLOCK, &idle, 0, &[&unattributed], "");

    let noisy = format!(
        "{LOCKED}  - id: noise\n    forbid: {{ added: {{ files: ^polydeukes, pattern: note, message: m }} }}\n"
    );
    let excused = Sandbox::new(&noisy);
    excused.write(BASELINE, r#"{"entries":{}}"#);
    excused.assert(BLOCK, &idle, 0, &[], "");
    let note = edit(CONFIG, &noisy, &format!("{noisy}# note\n"));
    let (code, rows, stderr) = excused.check(BLOCK, &session("hello", &[note]));
    assert_eq!(code, Some(0), "{stderr}");
    assert!(
        rows.contains(&format!("advised noise {CONFIG}")),
        "{rows:?}"
    );
    excused.write(CONFIG, &weak);
    excused.assert(BLOCK, &idle, 0, &[&unattributed], "");
}

#[test]
fn a_new_lock_is_watched_from_the_edit_that_added_it() {
    // Catches: a lock taken away again before the next call, which leaves the text that was there
    // before the edit, and a row for an edit that the host never carried out.
    let unattributed = format!("unattributed baseline {CONFIG}");
    let idle = session("hello", &[]);
    let open = swap(LOCKED, "    locked: true\n    enforce: block\n", "");
    let approved = |post: &str| {
        let sandbox = Sandbox::new(&open);
        sandbox.write(BASELINE, r#"{"entries":{}}"#);
        sandbox.assert(BLOCK, &idle, 0, &[], "");
        let row = format!("passed covenant-check {CONFIG}");
        let input = session("hello", &[edit(CONFIG, &open, post)]);
        sandbox.assert(BLOCK, &input, 0, &[&row], "");
        sandbox
    };
    let weak = swap(LOCKED, "(secret)", "(never)");
    let lowered = swap(LOCKED, "    enforce: block\n", "");
    for tampered in [open.as_str(), &weak, &lowered] {
        let sandbox = approved(LOCKED);
        sandbox.write(CONFIG, LOCKED);
        sandbox.write(CONFIG, tampered);
        sandbox.assert(BLOCK, &idle, 0, &[&unattributed], "");
        sandbox.assert(BLOCK, &idle, 0, &[], "");
    }

    // Another call may run before the edit lands, and the edit may never land.
    let sandbox = approved(LOCKED);
    sandbox.assert(BLOCK, &idle, 0, &[], "");
    sandbox.assert(BLOCK, &idle, 0, &[], "");
    sandbox.write(CONFIG, LOCKED);
    sandbox.assert(BLOCK, &idle, 0, &[], "");
    sandbox.write(CONFIG, &open);
    sandbox.assert(BLOCK, &idle, 0, &[&unattributed], "");
}

#[test]
fn a_broken_config_is_repaired_only_as_git_head_confirms() {
    // Catches: a lock dropped by breaking the file first, a forged baseline taken as proof, and
    // a repair that Git cannot confirm let through.
    let sandbox = Sandbox::committed(LOCKED);
    sandbox.write(CONFIG, BROKEN);
    sandbox.write(BASELINE, r#"{"entries":{},"policy":{}}"#);
    let repair = |post: &str| calls(&[edit(CONFIG, BROKEN, post)]);
    let advised = format!("advised covenant-check {CONFIG}");
    let blocked = format!("blocked policy-lock {CONFIG}");
    let failed = "blocked covenant-check -";
    let kept = swap(LOCKED, "id: loose", "id: other");
    for post in [LOCKED, &kept] {
        sandbox.assert(BLOCK, &repair(post), 0, &[&advised], "keeps every lock");
    }
    for (reason, post) in weakened() {
        for posture in ["block", "advise"] {
            let flags = ["--enforce", posture];
            sandbox.assert(&flags, &repair(&post), 2, &[&blocked], reason);
        }
    }
    sandbox.assert(
        BLOCK,
        &calls(&[shell("ls")]),
        2,
        &[failed],
        "failed to parse",
    );
    sandbox.assert(
        BLOCK,
        &calls(&[edit(CONFIG, BROKEN, LOCKED), edit("a", "b", "c")]),
        2,
        &[failed],
        "failed to parse",
    );

    // The locks are read at HEAD, not from the index or from the text being written.
    sandbox.write(CONFIG, "{}\n");
    sandbox.git(&["add", "--", CONFIG]);
    sandbox.write(CONFIG, BROKEN);
    sandbox.assert(BLOCK, &repair("{}\n"), 2, &[&blocked], "'keep' deleted");

    let unconfirmed = "git HEAD holds no config that loads";
    sandbox.write(CONFIG, BROKEN);
    sandbox.commit();
    sandbox.assert(BLOCK, &repair(LOCKED), 2, &[failed], unconfirmed);
    for prepare in [&["init", "-q"][..], &["--version"]] {
        let bare = Sandbox::new(BROKEN);
        bare.git(prepare);
        bare.assert(BLOCK, &repair(LOCKED), 2, &[failed], unconfirmed);
    }
}

#[test]
fn only_the_witness_at_git_head_opens_a_weakening_repair() {
    // Catches: a repair that brings its own witness token, which an agent could choose.
    let sandbox = Sandbox::committed(LOCKED);
    sandbox.write(CONFIG, BROKEN);
    let post = swap(LOCKED, "token: open", "token: mine");
    let call = [edit(CONFIG, BROKEN, &post)];
    let row = |event: &str| format!("{event} policy-lock {CONFIG}");
    sandbox.assert(BLOCK, &session("mine", &call), 2, &[&row("blocked")], "");
    sandbox.assert(BLOCK, &session("open", &call), 0, &[&row("witnessed")], "");
}

#[test]
fn a_change_set_that_was_only_advised_does_not_explain_a_lock_that_is_gone() {
    // Catches: a check of the staged change taken for a judgment of the edit, which would let
    // anyone clear the trace of a removed lock by running that check.
    let open = swap(LOCKED, "    locked: true\n", "");
    let sandbox = Sandbox::committed(LOCKED);
    sandbox.write(CONFIG, &open);
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    let idle = session("hello", &[]);
    sandbox.assert(BLOCK, &idle, 0, &[], "");
    let locking = session("hello", &[edit(CONFIG, &open, LOCKED)]);
    let passed = format!("passed covenant-check {CONFIG}");
    sandbox.assert(BLOCK, &locking, 0, &[&passed], "");
    sandbox.write(CONFIG, LOCKED);
    sandbox.write(CONFIG, &open);
    sandbox.git(&["add", "--", CONFIG]);
    let (code, rows, stderr) =
        sandbox.check(&["--diff", "--enforce", "advise"], &sandbox.staged_diff());
    assert_eq!(code, Some(0), "{stderr}");
    let advised = format!("advised policy-lock {CONFIG}");
    assert!(rows.contains(&advised), "{rows:?}");
    let unattributed = format!("unattributed baseline {CONFIG}");
    sandbox.assert(BLOCK, &idle, 0, &[&unattributed], "");
}

#[test]
fn an_extra_layer_cannot_stand_in_for_a_lock_the_repair_drops() {
    // Catches: the locks at HEAD compared with the root and the layer together, where the layer
    // holds an entry of the same id that the next call may come without.
    let sandbox = Sandbox::committed(LOCKED);
    sandbox.write(CONFIG, BROKEN);
    let (blocks, entries) = LOCKED.split_once("disciplines:").expect("the entries");
    sandbox.write("layer.yaml", &format!("disciplines:{entries}"));
    let input = calls(&[edit(CONFIG, BROKEN, blocks)]);
    let flags = ["--enforce", "block", "--config-layer", "layer.yaml"];
    let blocked = format!("blocked policy-lock {CONFIG}");
    sandbox.assert(&flags, &input, 2, &[&blocked], "'keep' deleted");
}

#[test]
fn a_lock_of_an_extra_layer_is_not_watched_between_calls() {
    // Catches: the layer's locks kept in the baseline, so that a call without the layer reports
    // a config nobody touched.
    let sandbox = Sandbox::new("disciplines: []\n");
    sandbox.write(BASELINE, r#"{"entries":{}}"#);
    let (_, entries) = LOCKED.split_once("disciplines:").expect("the entries");
    sandbox.write("layer.yaml", &format!("disciplines:{entries}"));
    let idle = session("hello", &[]);
    let layered = ["--enforce", "block", "--config-layer", "layer.yaml"];
    sandbox.assert(&layered, &idle, 0, &[], "");
    sandbox.assert(BLOCK, &idle, 0, &[], "");
}

#[test]
fn a_file_that_git_head_protects_whole_is_repaired_only_with_its_witness() {
    // Catches: breaking the file first as a way around the owner's protection of all of it.
    let listed =
        format!("witness: {{ token: open, ttlMinutes: 10 }}\nprotectedPaths: [{CONFIG}]\n");
    let sandbox = Sandbox::committed(&listed);
    sandbox.write(CONFIG, BROKEN);
    for post in ["{}\n", &format!("{listed}disciplines: []\n")] {
        let call = [edit(CONFIG, BROKEN, post)];
        let row = |event: &str| format!("{event} self-mod {CONFIG}");
        sandbox.assert(BLOCK, &session("hello", &call), 2, &[&row("blocked")], "");
        sandbox.assert(BLOCK, &session("open", &call), 0, &[&row("witnessed")], "");
    }
}

#[test]
fn a_staged_change_set_is_compared_as_git_stores_it() {
    // Catches: a lock dropped in the index while the working tree still shows it, or the other
    // way round, and an unstaged edit that decides the verdict on the staged one.
    let blocked = format!("blocked policy-lock {CONFIG}");
    for (reason, post) in weakened() {
        let sandbox = Sandbox::committed(LOCKED);
        sandbox.write(CONFIG, &post);
        sandbox.git(&["add", "--", CONFIG]);
        let diff = sandbox.staged_diff();
        for worktree in [&post, LOCKED, &format!("{LOCKED}# unstaged\n")] {
            sandbox.write(CONFIG, worktree);
            let (code, rows, stderr) = sandbox.check(DIFF, &diff);
            assert_eq!(code, Some(2), "{reason}: {stderr}");
            assert!(rows.contains(&blocked), "{reason}: {rows:?}");
            assert!(stderr.contains(reason), "{stderr}");
        }
    }

    // The staged hunk fits this working tree too, where an unstaged edit has opened the lock.
    let sandbox = Sandbox::committed(LOCKED);
    let weak = swap(LOCKED, "(secret)", "(never)");
    sandbox.write(CONFIG, &weak);
    sandbox.git(&["add", "--", CONFIG]);
    let diff = sandbox.staged_diff();
    sandbox.write(
        CONFIG,
        &swap(&weak, "    locked: true\n", "    locked: false\n"),
    );
    let (code, _, stderr) = sandbox.check(DIFF, &diff);
    assert_eq!(code, Some(2), "{stderr}");
    assert!(stderr.contains("'keep' modified"), "{stderr}");

    let sandbox = Sandbox::committed(LOCKED);
    let kept = swap(LOCKED, "id: loose", "id: other");
    sandbox.write(CONFIG, &kept);
    sandbox.git(&["add", "--", CONFIG]);
    let diff = sandbox.staged_diff();
    for worktree in [&kept, LOCKED, "{}\n"] {
        sandbox.write(CONFIG, worktree);
        let row = format!("passed covenant-check {CONFIG}");
        sandbox.assert(DIFF, &diff, 0, &[&row], "");
    }
}

#[test]
fn an_unstaged_lock_does_not_cover_what_is_staged() {
    // Catches: a staged edit of an open item refused because the working tree has since locked it.
    let open = swap(LOCKED, "    locked: true\n", "    locked: false\n");
    let sandbox = Sandbox::committed(&open);
    let changed = swap(&open, "(secret)", "(other)");
    sandbox.write(CONFIG, &changed);
    sandbox.git(&["add", "--", CONFIG]);
    let diff = sandbox.staged_diff();
    sandbox.write(
        CONFIG,
        &swap(&changed, "    locked: false\n", "    locked: true\n"),
    );
    let (code, _, stderr) = sandbox.check(DIFF, &diff);
    assert_eq!(code, Some(0), "{stderr}");
}

#[test]
fn a_change_set_that_removes_the_config_is_blocked() {
    // Catches: a deletion or a rename to another file name that leaves no post to compare.
    let blocked = format!("blocked policy-lock {CONFIG}");
    for unlocked in [LOCKED, "disciplines: []\n"] {
        let sandbox = Sandbox::committed(unlocked);
        sandbox.git(&["rm", "-q", "--cached", "--", CONFIG]);
        let (code, rows, stderr) = sandbox.check(DIFF, &sandbox.staged_diff());
        assert_eq!(code, Some(2), "{stderr}");
        assert!(rows.contains(&blocked), "{rows:?}");

        let sandbox = Sandbox::committed(unlocked);
        sandbox.git(&["mv", CONFIG, "old.yaml"]);
        let diff = sandbox.staged_diff();
        assert!(diff.contains("rename from"), "{diff}");
        sandbox.write(CONFIG, unlocked);
        let (code, rows, stderr) = sandbox.check(DIFF, &diff);
        assert_eq!(code, Some(2), "{stderr}");
        assert!(rows.contains(&blocked), "{rows:?}");
        assert!(stderr.contains("removes the config"), "{stderr}");
    }
}

#[test]
fn a_config_renamed_to_another_config_name_keeps_its_locks() {
    // Catches: the two sides of a rename never compared, because each name is looked up alone.
    for (post, exit) in [
        (LOCKED.to_string(), 0),
        (swap(LOCKED, "why: first", "why: second"), 0),
        (swap(LOCKED, "    locked: true\n", ""), 2),
    ] {
        for flags in [&["-M"][..], &["--no-renames"]] {
            let sandbox = Sandbox::committed(LOCKED);
            sandbox.git(&["mv", CONFIG, CONFIG_YML]);
            sandbox.write(CONFIG_YML, &post);
            sandbox.git(&["add", "--", CONFIG_YML]);
            let diff = sandbox.git(&[&["diff", "--cached"], flags].concat());
            assert_eq!(diff.contains("rename from"), flags == ["-M"], "{diff}");
            let (code, _, stderr) = sandbox.check(DIFF, &diff);
            assert_eq!(code, Some(exit), "{flags:?}: {stderr}");
            assert_eq!(stderr.contains("'keep' unlocked"), exit == 2, "{stderr}");
        }
    }
}

#[test]
fn a_change_set_with_no_comparable_config_is_blocked() {
    // Catches: a text that does not load, a patch that fits neither Git nor the working tree, a
    // binary patch, or an index Git cannot read, each taken for "nothing to compare".
    let blocked = format!("blocked policy-lock {CONFIG}");
    let refuse = |sandbox: &Sandbox, diff: &str| {
        let (code, rows, stderr) = sandbox.check(DIFF, diff);
        assert_eq!(code, Some(2), "{diff}\n{stderr}");
        assert!(rows.contains(&blocked), "{diff}\n{rows:?}");
        assert!(stderr.contains("cannot be compared"), "{stderr}");
    };
    let sandbox = Sandbox::committed(LOCKED);
    sandbox.write(CONFIG, BROKEN);
    sandbox.git(&["add", "--", CONFIG]);
    let diff = sandbox.staged_diff();
    sandbox.write(CONFIG, LOCKED);
    refuse(&sandbox, &diff);

    let header = format!("diff --git a/{CONFIG} b/{CONFIG}\n");
    let text = format!("{header}--- a/{CONFIG}\n+++ b/{CONFIG}\n");
    let sandbox = Sandbox::committed(LOCKED);
    refuse(&sandbox, &format!("{text}@@ -1 +1 @@\n-old\n+new\n"));
    refuse(
        &sandbox,
        &format!("{header}Binary files a/{CONFIG} and b/{CONFIG} differ\n"),
    );

    sandbox.write(CONFIG, "{}\n");
    sandbox.git(&["add", "--", CONFIG]);
    let diff = sandbox.staged_diff();
    sandbox.write(CONFIG, &format!("# unstaged\n{LOCKED}"));
    sandbox.write(".git/index", "not an index");
    refuse(&sandbox, &diff);
}

#[test]
fn a_patch_with_altered_context_does_not_hide_the_staged_change() {
    // Catches: a patch trusted for both versions when Git holds a different staged pair.
    let sandbox = Sandbox::committed(LOCKED);
    sandbox.write(CONFIG, "{}\n");
    sandbox.git(&["add", "--", CONFIG]);
    sandbox.write(CONFIG, LOCKED);
    let harmless = format!(
        "diff --git a/{CONFIG} b/{CONFIG}\n--- a/{CONFIG}\n+++ b/{CONFIG}\n@@ -1,0 +1 @@\n+# {}\n",
        "elsewhere"
    ) + &format!("@@ -40,1 +41,0 @@\n-{}\n", "missing");
    let (code, _, stderr) = sandbox.check(DIFF, &harmless);
    assert_eq!(code, Some(2), "{stderr}");
    assert!(stderr.contains("'keep' deleted"), "{stderr}");
}

#[test]
fn a_change_set_is_matched_to_the_config_by_place_and_not_by_prefix_style() {
    // Catches: a config of another directory judged as this one, and this one missed because Git
    // was set to mark the sides with other letters.
    let sandbox = Sandbox::committed(LOCKED);
    let nested = format!("nested/{CONFIG}");
    sandbox.write(&nested, LOCKED);
    sandbox.git(&["add", "--", &nested]);
    sandbox.git(&["commit", "-qm", "nested"]);
    sandbox.write(&nested, "{}\n");
    sandbox.git(&["add", "--", &nested]);
    let (code, _, stderr) = sandbox.check(DIFF, &sandbox.staged_diff());
    assert_eq!(code, Some(0), "{stderr}");

    let sandbox = Sandbox::committed(LOCKED);
    sandbox.write(CONFIG, "{}\n");
    sandbox.git(&["add", "--", CONFIG]);
    for option in ["diff.mnemonicPrefix=true", "diff.noprefix=true"] {
        let diff = sandbox.git(&["-c", option, "diff", "--cached"]);
        let (code, _, stderr) = sandbox.check(DIFF, &diff);
        assert_eq!(code, Some(2), "{option}: {stderr}");
        assert!(stderr.contains("'keep' deleted"), "{option}: {stderr}");
    }
}

#[test]
fn a_first_config_needs_only_to_load_and_a_second_one_is_blocked() {
    // Catches: a new project that cannot commit its config, a first config that does not load,
    // and a second config name that would leave the project with none.
    for (text, exit) in [(LOCKED, 0), (BROKEN, 2)] {
        let sandbox = Sandbox::new(text);
        sandbox.git(&["init", "-q"]);
        sandbox.git(&["add", "--", CONFIG]);
        let diff = sandbox.staged_diff();
        sandbox.write(CONFIG, LOCKED);
        let (code, _, stderr) = sandbox.check(DIFF, &diff);
        assert_eq!(code, Some(exit), "{stderr}");
    }
    let sandbox = Sandbox::committed("disciplines: []\n");
    sandbox.write(CONFIG_YML, "{}\n");
    sandbox.git(&["add", "--", CONFIG_YML]);
    let diff = sandbox.staged_diff();
    fs::remove_file(sandbox.0.join(CONFIG_YML)).expect("the file is removable");
    let (code, _, stderr) = sandbox.check(DIFF, &diff);
    assert_eq!(code, Some(2), "{stderr}");
}

#[test]
fn a_committed_range_is_compared_through_the_working_tree() {
    // Catches: a check in CI, where nothing is staged, that finds no pair and blocks or passes
    // everything.
    let sandbox = Sandbox::committed(LOCKED);
    for (post, exit) in [
        (swap(LOCKED, "id: loose", "id: other"), 0),
        ("disciplines: []\n".to_string(), 2),
    ] {
        sandbox.write(CONFIG, &post);
        sandbox.commit();
        let diff = sandbox.git(&["diff", "HEAD~1", "HEAD"]);
        let (code, _, stderr) = sandbox.check(DIFF, &diff);
        assert_eq!(code, Some(exit), "{stderr}");
    }
}

#[test]
fn a_config_moved_into_a_directory_named_like_a_prefix_is_removed() {
    // Catches: a rename line read as if it had a prefix, or the project's own directory name taken
    // for the way from Git's root, either of which makes the moved file look like the config.
    let own = |sandbox: &Sandbox| {
        let name = sandbox.0.file_name().expect("the sandbox has a name");
        name.to_string_lossy().into_owned()
    };
    for directory in ["a", "b", "c", "i", "w", "o", "own"] {
        for option in [
            "diff.mnemonicPrefix=false",
            "diff.mnemonicPrefix=true",
            "diff.noprefix=true",
        ] {
            let sandbox = Sandbox::committed(LOCKED);
            let directory = if directory == "own" {
                own(&sandbox)
            } else {
                directory.to_string()
            };
            let moved = format!("{directory}/{CONFIG}");
            fs::create_dir(sandbox.0.join(&directory)).expect("the directory is creatable");
            sandbox.git(&["mv", CONFIG, &moved]);
            let staged = sandbox.git(&["-c", option, "diff", "--cached", "-M"]);
            assert!(staged.contains("rename to"), "{staged}");
            sandbox.write(CONFIG, LOCKED);
            let (code, _, stderr) = sandbox.check(DIFF, &staged);
            assert_eq!(code, Some(2), "{option} {moved}: {stderr}");
            assert!(stderr.contains("removes the config"), "{stderr}");

            // Committed, so that the patch alone can show it.
            sandbox.git(&["commit", "-qm", "moved"]);
            let range = sandbox.git(&["-c", option, "diff", "-M", "HEAD~1", "HEAD"]);
            let (code, _, stderr) = sandbox.check(DIFF, &range);
            assert_eq!(code, Some(2), "{option} {moved}: {stderr}");
        }
    }
}

#[test]
fn a_config_of_a_directory_named_like_a_prefix_is_another_file() {
    // Catches: an edit of `c/<config>` compared with the root config and blocked.
    let sandbox = Sandbox::committed(LOCKED);
    let other = format!("c/{CONFIG}");
    sandbox.write(&other, LOCKED);
    sandbox.git(&["add", "--", &other]);
    sandbox.git(&["commit", "-qm", "other"]);
    sandbox.write(&other, "{}\n");
    sandbox.git(&["add", "--", &other]);
    for option in [
        "diff.mnemonicPrefix=false",
        "diff.mnemonicPrefix=true",
        "diff.noprefix=true",
    ] {
        let diff = sandbox.git(&["-c", option, "diff", "--cached"]);
        let (code, _, stderr) = sandbox.check(DIFF, &diff);
        assert_eq!(code, Some(0), "{option}: {stderr}");
    }
}

#[test]
fn a_patch_never_stands_in_for_what_is_staged() {
    // Catches: a patch that fits the working tree, or changes no content, read in place of an
    // index that weakens a lock, does not load or no longer has the config.
    let kept = format!("{LOCKED}# note\n");
    let mode = format!("diff --git a/{CONFIG} b/{CONFIG}\nold mode 100644\nnew mode 100755\n");
    let created = format!(
        "diff --git a/{CONFIG} b/{CONFIG}\nnew file mode 100644\n--- /dev/null\n+++ b/{CONFIG}\n@@ -0,0 +1 @@\n+disciplines: []\n"
    );
    let harmless = Sandbox::committed(LOCKED);
    harmless.write(CONFIG, &kept);
    let harmless = harmless.git(&["diff"]);
    let weak = swap(LOCKED, "    locked: true\n", "");
    for (staged, reason) in [
        (Some(weak.as_str()), "'keep' unlocked"),
        (Some(BROKEN), "failed to parse"),
        (None, "removes the config"),
    ] {
        let sandbox = Sandbox::committed(LOCKED);
        if let Some(text) = staged {
            sandbox.write(CONFIG, text);
            sandbox.git(&["add", "--", CONFIG]);
        } else {
            sandbox.git(&["rm", "-q", "--cached", "--", CONFIG]);
        }
        sandbox.write(CONFIG, &kept);
        for patch in [&harmless, &mode, &created] {
            let (code, _, stderr) = sandbox.check(DIFF, patch);
            assert_eq!(code, Some(2), "{patch}\n{stderr}");
            assert!(stderr.contains(reason), "{patch}\n{stderr}");
        }
    }

    let sandbox = Sandbox::committed(LOCKED);
    sandbox.write(CONFIG, &kept);
    sandbox.write(".git/index", "not an index");
    for patch in [&harmless, &mode, &created] {
        let (code, _, stderr) = sandbox.check(DIFF, patch);
        assert_eq!(code, Some(2), "{patch}\n{stderr}");
        assert!(stderr.contains("cannot be compared"), "{patch}\n{stderr}");
    }
}

#[test]
fn a_staged_change_of_the_config_is_compared_whatever_the_change_set_shows() {
    // Catches: a weakened index passed because the diff names other files or none at all, and
    // every other commit stopped while the config in Git is one that cannot be compared.
    let other = "diff --git a/n.md b/n.md\nnew file mode 100644\n--- /dev/null\n+++ b/n.md\n@@ -0,0 +1 @@\n+x\n";
    let row = "passed covenant-check n.md";
    let sandbox = Sandbox::committed(LOCKED);
    sandbox.assert(DIFF, "", 0, &[], "");
    sandbox.assert(DIFF, other, 0, &[row], "");
    for (staged, reason) in [
        (Some("{}\n"), "'keep' deleted"),
        (Some(BROKEN), "failed to parse"),
        (None, "removes the config"),
    ] {
        if let Some(text) = staged {
            sandbox.write(CONFIG, text);
            sandbox.git(&["add", "--", CONFIG]);
        } else {
            sandbox.git(&["rm", "-qf", "--cached", "--", CONFIG]);
        }
        sandbox.write(CONFIG, LOCKED);
        let blocked = format!("blocked policy-lock {CONFIG}");
        sandbox.assert(DIFF, "", 2, &[&blocked], reason);
        sandbox.assert(DIFF, other, 2, &[&blocked, row], reason);
    }
    // Git holds the config as a symbolic link, which has no config text to compare.
    let sandbox = Sandbox::committed(LOCKED);
    let oid = sandbox.git(&["rev-parse", &format!(":{CONFIG}")]);
    let link = format!("120000,{},{CONFIG}", oid.trim());
    sandbox.git(&["update-index", "--cacheinfo", &link]);
    sandbox.assert(
        DIFF,
        other,
        2,
        &[&format!("blocked policy-lock {CONFIG}"), row],
        "",
    );
    sandbox.git(&["commit", "-qm", "link"]);
    sandbox.assert(DIFF, other, 0, &[row], "");
}

#[test]
fn a_project_below_the_git_root_is_found_by_its_exact_place() {
    // Catches: a config of another directory with a similar ending, or this one missed because
    // Git writes its path from further up.
    let outer = Sandbox::committed(LOCKED);
    let inner = Sandbox(outer.0.join("team/app"));
    let path = format!("team/app/{CONFIG}");
    let similar = format!("app/{CONFIG}");
    outer.write(&path, LOCKED);
    outer.write(&similar, LOCKED);
    outer.git(&["add", "-A"]);
    outer.git(&["commit", "-qm", "projects"]);
    for (changed, exit) in [(&similar, 0), (&path, 2)] {
        outer.write(changed, "{}\n");
        outer.git(&["add", "--", changed]);
        outer.git(&["commit", "-qm", "changed"]);
        let diff = outer.git(&["diff", "HEAD~1", "HEAD"]);
        let (code, _, stderr) = inner.check(DIFF, &diff);
        assert_eq!(code, Some(exit), "{changed}: {stderr}");
    }
}

#[test]
fn a_protected_path_is_found_behind_a_mnemonic_prefix() {
    // Catches: `i/gate` read as a file in a directory `i`, which leaves the protected one out.
    let sandbox = Sandbox::committed(LOCKED);
    sandbox.write("gate", "x\n");
    sandbox.git(&["add", "--", "gate"]);
    let diff = sandbox.git(&["-c", "diff.mnemonicPrefix=true", "diff", "--cached"]);
    sandbox.assert(DIFF, &diff, 2, &["blocked self-mod gate"], "");
}
