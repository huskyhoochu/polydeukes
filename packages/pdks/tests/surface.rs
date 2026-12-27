//! Entries written with the surface keywords, checked through the built `pdks`: what they lower
//! to, which calls they judge, and the copy of the compiled config under `.polydeukes`.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const CONFIG: &str = "polydeukes.config.yaml";
const COPY: &str = ".polydeukes/generated.yaml";
const DECLARED_RECIPES: [&str; 2] = ["few-test-runs-per-edit", "new-imports-follow-a-docs-lookup"];

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct Sandbox {
    dir: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "pdks-surface-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("the sandbox directory is creatable");
        Self { dir }
    }

    /// A sandbox whose config is `entry`, the YAML of one entry's keys below `id`.
    fn with(entry: &str) -> Self {
        let sandbox = Self::new();
        sandbox.write(CONFIG, &config_of(entry));
        sandbox
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn write(&self, name: &str, content: &str) {
        let path = self.path(name);
        fs::create_dir_all(path.parent().expect("a sandbox path has a parent"))
            .expect("the parent is creatable");
        fs::write(path, content).expect("the sandbox file is writable");
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).expect("the sandbox file is readable")
    }

    fn pdks(&self, args: &[&str]) -> Output {
        self.piped(args, "")
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pdks"));
        command
            .args(args)
            .current_dir(&self.dir)
            .env_remove("POLYDEUKES_TELEMETRY_PATH");
        command
    }

    fn piped(&self, args: &[&str], stdin: &str) -> Output {
        let mut child = self
            .command(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the pdks executable starts");
        // A command that reads no input may close the pipe first.
        child
            .stdin
            .take()
            .expect("stdin is piped")
            .write_all(stdin.as_bytes())
            .ok();
        child.wait_with_output().expect("the executable ends")
    }

    fn ir(&self) -> Value {
        let output = self.pdks(&["explain", "--ir"]);
        assert_eq!(output.status.code(), Some(0), "{}", err(&output));
        yaml(&out(&output))
    }

    fn check(&self, input: &Value) -> Output {
        self.piped(
            &["covenant", "check", "--enforce", "block"],
            &input.to_string(),
        )
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).ok();
    }
}

fn config_of(entry: &str) -> String {
    let body: Vec<String> = entry.lines().map(|line| format!("    {line}\n")).collect();
    format!("disciplines:\n  - id: probe\n{}", body.concat())
}

fn out(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn err(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn yaml(text: &str) -> Value {
    serde_saphyr::from_str(text).expect("the text is YAML")
}

fn at<'a>(value: &'a Value, pointer: &str) -> &'a Value {
    value.pointer(pointer).expect(pointer)
}

fn array(value: &Value) -> &Vec<Value> {
    value.as_array().expect("the value is an array")
}

/// The diagnostics of a call that broke the entry, or `None` when it did not.
fn broke(output: &Output) -> Option<String> {
    let text = err(output);
    assert!(!text.contains("failed closed"), "{text}");
    text.contains("discipline 'probe' broken").then_some(text)
}

fn tools() -> Value {
    json!({ "mutating": ["Edit"], "shell": ["Bash"], "commandArgs": ["command"] })
}

fn edit(path: &str, pre: &str, post: &str) -> Value {
    json!({
        "toolCalls": [{
            "name": "Edit",
            "args": { "file_path": path },
            "fileChange": { "kind": "modify", "path": path, "pre": pre, "post": post },
        }],
        "subagentSpawns": [],
        "userMessages": [],
        "tools": tools(),
    })
}

fn shell(command: &str) -> Value {
    json!({
        "toolCalls": [{ "name": "Bash", "args": { "command": command } }],
        "subagentSpawns": [],
        "userMessages": [],
        "tools": tools(),
    })
}

fn with(input: &Value, key: &str, value: Value) -> Value {
    let mut input = input.clone();
    input
        .as_object_mut()
        .expect("the input is an object")
        .insert(key.to_string(), value);
    input
}

fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the crate sits two levels below the repository root")
}

fn surface_recipes() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/surface/recipes.yaml"))
        .expect("the surface recipes are readable")
}

type Names = (Value, Value);

/// The one compiled entry's relate list as `(id, extraction)`. Telemetry rows carry the id, and
/// the extraction's name where a `nonEmpty` relation found nothing.
fn relate_names(config: &str) -> Vec<Names> {
    let sandbox = Sandbox::new();
    sandbox.write(CONFIG, config);
    let ir = sandbox.ir();
    let entries: Vec<&Value> = ["disciplines", "sessionDisciplines"]
        .iter()
        .filter_map(|list| ir.get(*list)?.as_array())
        .flatten()
        .collect();
    assert_eq!(entries.len(), 1, "{config}");
    let entry = entries.first().expect("one entry");
    array(at(entry, "/declare/relate"))
        .iter()
        .map(|relate| {
            (
                at(relate, "/id").clone(),
                at(relate, "/relation/of").clone(),
            )
        })
        .collect()
}

/// The row detail with each break's names from the published declaration replaced by the ones
/// the surface entry compiles to.
fn renamed(detail: &str, names: &[(Names, Names)]) -> String {
    let mut breaks: Value = serde_json::from_str(detail).expect("the detail is JSON");
    for broken in breaks.as_array_mut().expect("the detail lists breaks") {
        let id = at(broken, "/id").clone();
        let ((_, old_of), (new_id, new_of)) = names
            .iter()
            .find(|((old, _), _)| *old == id)
            .expect("the break names a published relate id");
        *broken.pointer_mut("/id").expect("an id") = new_id.clone();
        if let Some(key) = broken.pointer_mut("/witnesses/0/key")
            && key == old_of
        {
            *key = new_of.clone();
        }
    }
    breaks.to_string()
}

#[test]
fn nineteen_recipes_in_surface_form_pass_every_recipe_case() {
    // Catches: any lowering whose verdict, exit code, message, routing or witnesses differ from
    // the published declaration. Only relate ids and extraction names, which a surface entry has
    // no place for, are rewritten in the expected rows.
    let recipes = repository().join("conformance/covenant/recipes");
    let surface = yaml(&surface_recipes());
    let entries = array(at(&surface, "/disciplines"));
    let written: BTreeSet<String> = entries
        .iter()
        .map(|entry| at(entry, "/id").as_str().expect("an id").to_string())
        .chain(DECLARED_RECIPES.map(str::to_string))
        .collect();
    let published: BTreeSet<String> = fs::read_dir(&recipes)
        .expect("the recipe cases are listable")
        .map(|entry| entry.expect("a directory entry reads").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    assert_eq!(entries.len(), 19);
    assert_eq!(written, published);

    let cases = Sandbox::new();
    let mut count = 0;
    for entry in entries {
        let id = at(entry, "/id").as_str().expect("an id");
        assert!(entry.get("declare").is_none(), "{id} is in surface form");
        let config = json!({ "disciplines": [entry] });
        let mut names = None;
        for file in fs::read_dir(recipes.join(id)).expect("the cases are listable") {
            let file = file.expect("a directory entry reads").path();
            let text = fs::read_to_string(&file).expect("the case is readable");
            let mut case: Value = serde_json::from_str(&text).expect("the case is JSON");
            let slot = case
                .pointer_mut("/tree/polydeukes.config.yaml")
                .expect("the case holds a config");
            let declared = std::mem::replace(slot, config.clone());
            let names: &mut Vec<_> = names.get_or_insert_with(|| {
                let old = relate_names(declared.as_str().expect("the config is text"));
                let new = relate_names(&config.to_string());
                assert_eq!(old.len(), new.len(), "{id}");
                old.into_iter().zip(new).collect()
            });
            let rows = case
                .pointer_mut("/expect/rows")
                .and_then(Value::as_array_mut)
                .expect("the case expects rows");
            for detail in rows.iter_mut().filter_map(|row| row.get_mut(3)) {
                let text = detail.as_str().expect("the detail is text");
                // A skipped row carries a bare reason instead of breaks.
                if text.starts_with('[') {
                    *detail = json!(renamed(text, names));
                }
            }
            let name = file.file_name().expect("a file name").to_string_lossy();
            cases.write(&format!("{id}/{name}"), &case.to_string());
            count += 1;
        }
    }

    let output = Command::new("node")
        .arg(repository().join("scripts/verify-covenant-fixtures.mjs"))
        .args(["--executable", env!("CARGO_BIN_EXE_pdks"), "--cases"])
        .arg(&cases.dir)
        .output()
        .expect("node starts the fixture runner");
    assert!(
        out(&output).contains(&format!("{count} covenant fixture cases passed.")),
        "{count} cases\n{}{}",
        out(&output),
        err(&output)
    );
}

#[test]
fn each_surface_form_lowers_to_its_mechanism_and_list() {
    // Catches: a keyword compiled to another mechanism, or an entry judged from the wrong list.
    let (shared, session) = ("disciplines", "sessionDisciplines");
    for (entry, mechanism, list) in [
        (
            "forbid: { command: { pattern: x, message: m } }",
            "forbidden-command",
            session,
        ),
        (
            "forbid: { added: { files: x, pattern: x, message: m } }",
            "added-only",
            shared,
        ),
        (
            "forbid: { path: { files: x, pattern: x, message: m } }",
            "naming",
            shared,
        ),
        (
            "forbid: { actor: { files: x, actor: '*', message: m } }",
            "producer-owned",
            session,
        ),
        (
            "forbid: { actor: { onCommand: x, actor: '*', message: m } }",
            "actor-scope",
            session,
        ),
        (
            "forbid: { edit: { files: x, message: m } }",
            "scoped-valve",
            session,
        ),
        (
            "forbid: { edit: { files: x, allowActor: a, message: m } }",
            "scoped-valve",
            session,
        ),
        (
            "requireBefore: { files: x, require: [{ command: c }], message: m }",
            "precedent",
            session,
        ),
        (
            "requireBefore: { onCommand: x, require: [{ tool: t }], message: m }",
            "precedent",
            session,
        ),
        (
            "keepLines: { files: x, pattern: x, message: m }",
            "one-way-marker",
            shared,
        ),
        (
            "requireCompanion: { files: x, pair: { left: '(.+)a', right: '(.+)b' } }",
            "companion",
            shared,
        ),
        (
            "matchJson: { left: { file: a, path: p }, right: { file: b, path: p }, message: m }",
            "pairing",
            shared,
        ),
    ] {
        let ir = Sandbox::with(entry).ir();
        assert_eq!(
            ir.pointer(&format!("/{list}/0/declare/mechanism")),
            Some(&json!(mechanism)),
            "{entry}"
        );
    }
}

#[test]
fn a_string_and_a_list_of_one_lower_alike() {
    // Catches: `files`, `exclude` or `pattern` read in one of the two spellings only.
    let single = "forbid: { added: { files: a, exclude: b, pattern: c, message: m } }";
    let listed = "forbid: { added: { files: [a], exclude: [b], patterns: [c], message: m } }";
    let ir = Sandbox::with(single).ir();
    assert_eq!(ir, Sandbox::with(listed).ir());
    assert_eq!(
        at(&ir, "/disciplines/0/declare/scope"),
        &json!({ "source": "target.path", "include": ["a"], "exclude": ["b"] })
    );
}

#[test]
fn every_pattern_of_a_list_breaks_on_its_own() {
    // Catches: patterns joined into one expression, where the second one's capture group and
    // back-reference are renumbered and its match is dropped. The last pattern has no group.
    let command = Sandbox::with(
        r"forbid: { command: { pattern: ['(a)\1-one', '(b)\1-two'], message: 'ran {value}' } }",
    );
    for (text, breaks) in [("aa-one", true), ("bb-two", true), ("ab-two", false)] {
        let output = command.check(&shell(text));
        assert_eq!(broke(&output).is_some(), breaks, "{text}");
    }
    let added = Sandbox::with(
        r"forbid: { added: { files: ^src/, patterns: ['(a)\1-one', '(b)\1-two', TODO], message: 'key {key}.' } }",
    );
    for (line, key) in [("x aa-one", "a"), ("x bb-two", "b"), ("x TODO", "TODO")] {
        let text = broke(&added.check(&edit("src/a", "", line))).expect(line);
        assert!(text.contains(&format!("key {key}.")), "{text}");
        assert_eq!(broke(&added.check(&edit("src/a", line, line))), None);
    }
}

#[test]
fn comment_lines_are_ignored_only_when_asked() {
    // Catches: `ignoreComments` applied by default, or accepted without an effect.
    let entry = |option: &str| {
        format!("forbid: {{ added: {{ files: ^src/, {option}pattern: bad, message: m }} }}")
    };
    let plain = Sandbox::with(&entry(""));
    let ignoring = Sandbox::with(&entry("ignoreComments: true, "));
    let comment = edit("src/a", "", "  // bad\n * bad\n/* bad */");
    assert!(broke(&plain.check(&comment)).is_some());
    assert_eq!(broke(&ignoring.check(&comment)), None);
    assert!(broke(&ignoring.check(&edit("src/a", "", "bad // x"))).is_some());
}

#[test]
fn only_multiline_matches_across_lines() {
    // Catches: `multiline` still split into lines, or whole-text matching as the default.
    for (option, breaks) in [("", false), ("multiline: true, ", true)] {
        let sandbox = Sandbox::with(&format!(
            r"forbid: {{ added: {{ files: ^src/, {option}pattern: 'one\ntwo', message: m }} }}"
        ));
        let output = sandbox.check(&edit("src/a", "", "one\ntwo"));
        assert_eq!(broke(&output).is_some(), breaks, "{option}");
    }
}

#[test]
fn a_star_actor_is_any_subagent_and_not_the_main_session() {
    // Catches: `*` compiled as an expression, or an empty agent type counted as a subagent.
    let sandbox =
        Sandbox::with("forbid: { actor: { onCommand: '^git commit', actor: '*', message: m } }");
    for (actor, command, breaks) in [
        (json!({ "agentType": "any" }), "git commit", true),
        (json!({ "agentType": "any" }), "git status", false),
        (json!({ "agentType": "" }), "git commit", false),
        (json!({}), "git commit", false),
    ] {
        let input = with(&shell(command), "actor", actor);
        assert_eq!(broke(&sandbox.check(&input)).is_some(), breaks, "{input}");
    }
}

#[test]
fn an_edit_without_an_allowed_actor_opens_to_a_person_alone() {
    // Catches: a missing `allowActor` that admits some actor, or that keeps the person's valve
    // from opening.
    let sandbox = Sandbox::new();
    let entry =
        "enforce: block\nforbid: { edit: { files: ^gen/, exclude: ^gen/own/, message: m } }";
    let witness = "witness: { token: open sesame, ttlMinutes: 5 }\n";
    sandbox.write(CONFIG, &format!("{witness}{}", config_of(entry)));
    let change = edit("gen/a", "a", "b");
    for actor in [
        json!({}),
        json!({ "agentType": "" }),
        json!({ "agentType": "gen" }),
    ] {
        let output = sandbox.check(&with(&change, "actor", actor));
        assert_eq!(output.status.code(), Some(2), "{}", err(&output));
    }
    let own = sandbox.check(&edit("gen/own/a", "a", "b"));
    assert_eq!(own.status.code(), Some(0), "{}", err(&own));

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_millis();
    let session = json!({
        "userMessages": [{
            "text": "open sesame",
            "timestampMs": u64::try_from(now).expect("the clock fits"),
        }],
        "toolCalls": [],
    });
    let output = sandbox.check(&with(&change, "session", session));
    assert_eq!(output.status.code(), Some(0), "{}", err(&output));
}

#[test]
fn any_alternative_satisfies_any_of_and_every_item_is_required() {
    // Catches: an alternative lost while the unions are chained, or two items joined by "or".
    let sandbox = Sandbox::with(
        "requireBefore:
  onCommand: ^deploy
  require:
    - anyOf: [{ command: ^plan }, { read: 'docs/deploy\\.md' }, { tool: ^lookup$ }]
    - command: ^build
  message: m",
    );
    let ran = |command: &str| json!({ "name": "Bash", "args": {}, "action": "shell", "command": command, "succeeded": true });
    let build = ran("build");
    let read = json!({
        "name": "Read", "args": {}, "action": "read", "paths": ["/p/docs/deploy.md"], "succeeded": true,
    });
    let lookup = json!({ "name": "lookup", "args": {}, "succeeded": true });
    let failed = json!({ "name": "lookup", "args": {}, "succeeded": false });
    for (calls, breaks) in [
        (json!([ran("plan"), build]), false),
        (json!([read, build]), false),
        (json!([ran("cat docs/deploy.md"), build]), false),
        (json!([lookup, build]), false),
        (json!([failed, build]), true),
        (json!([build]), true),
        (json!([lookup]), true),
    ] {
        let session = json!({ "userMessages": [], "toolCalls": calls });
        let output = sandbox.check(&with(&shell("deploy"), "session", session));
        assert_eq!(broke(&output).is_some(), breaks, "{calls}");
    }
}

#[test]
fn a_message_on_every_item_stands_in_for_the_shared_one() {
    // Catches: a shared message demanded where nothing would use it, or an item left without one.
    let require = |entry: &str| {
        let entry = format!("requireBefore:\n  onCommand: ^deploy\n{entry}");
        Sandbox::with(&entry).pdks(&["explain", "--ir"])
    };
    let every = require("  require: [{ command: a, message: m1 }, { tool: b, message: m2 }]");
    assert_eq!(every.status.code(), Some(0), "{}", err(&every));
    let relate = at(&yaml(&out(&every)), "/sessionDisciplines/0/declare/relate").clone();
    assert_eq!(at(&relate, "/0/message"), "m1");
    assert_eq!(at(&relate, "/1/message"), "m2");
    for entry in [
        "  require: [{ command: a, message: m1 }, { tool: b }]",
        "  require: [{ command: a, message: m1 }]\n  message: ''",
    ] {
        let output = require(entry);
        assert_eq!(output.status.code(), Some(2), "{entry}");
        assert!(err(&output).contains("requireBefore.message must be"));
    }
}

#[test]
fn match_json_without_files_judges_a_change_to_either_file() {
    // Catches: a default scope that misses one side, or that reads the dots of a file name as
    // wildcards.
    let sandbox = Sandbox::with(
        "matchJson: { left: { file: ./a.json, path: v }, right: { file: b.json, path: v }, message: m }",
    );
    let (one, two) = (r#"{"v":1}"#, r#"{"v":2}"#);
    sandbox.write("a.json", one);
    sandbox.write("b.json", one);
    assert!(broke(&sandbox.check(&edit("a.json", one, two))).is_some());
    assert!(broke(&sandbox.check(&edit("b.json", one, two))).is_some());
    sandbox.write("b.json", two);
    assert_eq!(broke(&sandbox.check(&edit("a-json", "", "x"))), None);
}

#[test]
fn malformed_surface_entries_are_refused_with_their_place() {
    // Catches: an ambiguous or incomplete entry compiled into something the author did not write.
    #[rustfmt::skip]
    let cases = [
        ("why: w", "needs exactly one of forbid, requireBefore, keepLines, requireCompanion, matchJson, declare (found none)"),
        ("keepLines: {}\nforbid: {}", "(found forbid, keepLines)"),
        ("keepLines: {}\ndeclare: {}", "(found keepLines, declare)"),
        ("forbid: {}", "forbid needs exactly one of command, added, path, actor, edit (found none)"),
        ("forbid: { command: {}, edit: {} }", "(found command, edit)"),
        ("forbid: { command: {}, comand: {} }", "unknown key 'comand'"),
        ("forbid: x", "forbid must be an object"),
        ("forbid: { command: { pattern: x } }", "forbid command.message must be a non-empty string"),
        ("forbid: { command: { pattern: [], message: m } }", "command.pattern must be a non-empty string or"),
        ("forbid: { command: { pattern: '(', message: m } }", "cannot compile the expression '('"),
        ("forbid: { command: { pattern: x, files: x, message: m } }", "unknown key 'files'"),
        ("forbid: { path: { files: [], pattern: x, message: m } }", "path.files must be"),
        ("forbid: { path: { pattern: x, message: m } }", "path.files must be"),
        ("forbid: { added: { files: x, pattern: x, patterns: [x], message: m } }", "(found pattern, patterns)"),
        ("forbid: { added: { files: x, pattern: 'a)(?:b', message: m } }", "cannot compile the expression 'a)(?:b'"),
        ("forbid: { added: { files: x, pattern: x, multiline: 1, message: m } }", "added.multiline must be a boolean"),
        ("forbid: { added: { files: x, pattern: x, multiline: true, ignoreComments: true, message: m } }", "multiline or ignoreComments, not both"),
        ("forbid: { actor: { files: x, onCommand: x, actor: a, message: m } }", "(found files, onCommand)"),
        ("forbid: { edit: { files: x, allowActor: '', message: m } }", "edit.allowActor must be"),
        ("requireBefore: { files: x, message: m }", "requireBefore.require must be a non-empty array"),
        ("requireBefore: { require: [{ tool: t }], message: m }", "exactly one of files, onCommand (found none)"),
        ("requireBefore: { files: x, require: [{ tool: t, read: r }], message: m }", "require[0] needs exactly one of"),
        ("requireBefore: { files: x, require: [{ anyOf: [] }], message: m }", "require[0].anyOf must be a non-empty array"),
        ("requireBefore: { files: x, require: [{ read: ^docs/a }], message: m }", "remove the ^ and $ anchors"),
        ("requireCompanion: { files: x, pair: { left: '(a)' } }", "pair.right must be"),
        ("requireCompanion: { files: x, pair: { left: a, right: '(b)' } }", "needs at least one capture group"),
        ("matchJson: { left: { file: /a, path: p }, right: { file: b, path: p }, message: m }", "repo-relative path"),
        ("locked: 1\nforbid: {}", "locked must be true or false"),
        ("draft: true\nwhy: w\nforbid: {}", "draft entry (found 'forbid')"),
    ];
    for (entry, reason) in cases {
        let output = Sandbox::with(entry).pdks(&["explain", "--ir"]);
        assert_eq!(output.status.code(), Some(2), "{entry}");
        assert_eq!(out(&output), "", "{entry}");
        assert!(err(&output).contains(reason), "{entry}\n{}", err(&output));
        assert!(err(&output).contains("probe"), "{entry}\n{}", err(&output));
    }
}

#[test]
fn a_declaration_over_changes_and_each_session_channel_is_refused() {
    // Catches: a mixed declaration routed to a list whose surface cannot read half of it.
    for (sources, of, channel) in [
        ("{ s: { transcript: true } }", "s", "transcript"),
        ("{ s: { sidecar: true } }", "s", "channel"),
        ("{}", "command", "command"),
        ("{}", "actor", "actor"),
    ] {
        let sandbox = Sandbox::with(&format!(
            "declare:
  mechanism: scoped-valve
  sources: {sources}
  extract:
    a: [{{ op: source, of: changes }}]
    b: [{{ op: source, of: {of} }}]
  relate: [{{ id: r, relation: {{ op: implies, of: a, requires: b }}, message: m }}]
  witness: {{ relate: [{{ id: w, relation: {{ op: empty, of: a }}, message: m }}] }}"
        ));
        let output = sandbox.pdks(&["explain"]);
        let expected = format!(
            "reads {channel}, changes: no surface observes both changes and a session channel"
        );
        assert_eq!(output.status.code(), Some(2), "{channel}");
        assert!(err(&output).contains(&expected), "{}", err(&output));
    }
}

#[test]
fn compiling_the_compiled_config_changes_nothing() {
    // Catches: an entry lost, reordered or altered on the way through YAML, or output that
    // depends on the run. The strings are ones a YAML writer can turn into something else.
    let sandbox = Sandbox::new();
    let first_entry = "why: \"on\\n  two \\t# lines: \\u00e9 \"\nlocked: true\n\
                       forbid: { command: { pattern: 'a: #b', message: 'yes' } }";
    let recipes = surface_recipes();
    let (_, recipes) = recipes
        .split_once("disciplines:\n")
        .expect("the recipes are one list");
    let long = "long words ".repeat(40);
    sandbox.write(
        CONFIG,
        &format!(
            "$schema: x\nprotectedPaths: ['1.0', 'null', '~']\ntelemetry: {{ logPath: rows.log }}\n\
             {}{recipes}  - {{ id: later, why: '{long}', locked: false, draft: true }}\n\
             sessionDisciplines:\n  - id: listed\n    forbid: {{ command: {{ pattern: x, message: m }} }}\n",
            config_of(first_entry),
        ),
    );
    let shown = sandbox.pdks(&["explain", "--ir"]);
    assert_eq!(shown.status.code(), Some(0), "{}", err(&shown));
    let first = out(&shown);
    assert_eq!(first, out(&sandbox.pdks(&["explain", "--ir"])));

    let ir = yaml(&first);
    assert_eq!(at(&ir, "/protectedPaths"), &json!(["1.0", "null", "~"]));
    let session = array(at(&ir, "/sessionDisciplines"));
    let probe = session.first().expect("the first session entry");
    assert_eq!(at(probe, "/id"), "probe");
    assert_eq!(at(probe, "/why"), "on\n  two \t# lines: \u{e9} ");
    assert_eq!(at(probe, "/locked"), &json!(true));
    assert_eq!(at(probe, "/declare/relate/0/message"), "yes");
    // An entry listed as a session one follows the routed ones.
    assert_eq!(at(session.last().expect("the last entry"), "/id"), "listed");
    let draft = array(at(&ir, "/disciplines")).last().expect("the draft");
    assert_eq!(
        draft,
        &json!({ "id": "later", "why": long, "locked": false, "draft": true })
    );

    sandbox.write(CONFIG, &first);
    let second = out(&sandbox.pdks(&["explain", "--ir"]));
    let without_digest = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|line| !line.starts_with("# source-sha256: "))
            .map(str::to_string)
            .collect()
    };
    assert_eq!(without_digest(&first), without_digest(&second));
}

#[test]
fn a_delegated_surface_entry_is_compiled_into_a_config_that_loads_alone() {
    // Catches: delegated entries missing from the compiled config, or a `delegation` key left
    // beside them, which would make a loader read them twice.
    let sandbox = Sandbox::new();
    sandbox.write(CONFIG, "delegation: { mode: open, path: team.yaml }\n");
    sandbox.write(
        "team.yaml",
        &config_of("forbid: { command: { pattern: x, message: m } }"),
    );
    let text = out(&sandbox.pdks(&["explain", "--ir"]));
    sandbox.write(CONFIG, &text);
    assert_eq!(at(&sandbox.ir(), "/sessionDisciplines/0/id"), "probe");
}

#[test]
fn the_copy_path_cannot_be_the_delegated_file() {
    // Catches: a team's own list of disciplines overwritten by the compiled config, or kept in a
    // directory where the copy belongs.
    for delegated in [COPY.to_string(), format!("{COPY}/team.yaml")] {
        let sandbox = Sandbox::new();
        sandbox.write(
            CONFIG,
            &format!("delegation: {{ mode: open, path: {delegated} }}\n"),
        );
        sandbox.write(&delegated, "disciplines: []\n");
        let output = sandbox.check(&shell("ls"));
        assert_eq!(output.status.code(), Some(2), "{}", err(&output));
        assert!(err(&output).contains("overlaps a protected"), "{delegated}");
        assert_eq!(sandbox.read(&delegated), "disciplines: []\n");
    }
}

#[test]
fn a_delegated_file_below_another_directory_may_share_the_name_of_the_copy() {
    // Catches: the reserved path matched anywhere in a path instead of from the project root.
    let sandbox = Sandbox::new();
    let delegated = format!("team/{COPY}");
    let team = config_of("enforce: block\nforbid: { command: { pattern: ^drop, message: m } }");
    sandbox.write(
        CONFIG,
        &format!("delegation: {{ mode: open, path: {delegated} }}\n"),
    );
    sandbox.write(&delegated, &team);
    let output = sandbox.check(&shell("drop all"));
    assert!(broke(&output).is_some(), "{}", err(&output));
    assert_eq!(sandbox.read(&delegated), team);
    assert!(sandbox.read(COPY).starts_with("# polydeukes-generated: v1"));
}

#[test]
fn explain_ir_takes_no_other_flag_and_compile_takes_none() {
    // Catches: an argument ignored instead of refused.
    let sandbox = Sandbox::with("why: w\ndraft: true");
    for args in [
        &["explain", "--ir", "--host", "h@1"][..],
        &["explain", "--ir", "--ir"],
        &["compile", "x"],
    ] {
        let output = sandbox.pdks(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(err(&output).contains("usage: pdks"), "{args:?}");
    }
}

#[test]
fn compare_reads_a_surface_entry_as_its_declaration() {
    // Catches: a surface edit reported as no change, or a mere respelling reported as one.
    let sandbox = Sandbox::new();
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .args(args)
            .current_dir(&sandbox.dir)
            .output()
            .expect("git starts");
        assert!(output.status.success(), "{}", err(&output));
    };
    let changes = |pattern: &str| {
        sandbox.write(
            CONFIG,
            &config_of(&format!(
                "forbid: {{ command: {{ pattern: {pattern}, message: m }} }}"
            )),
        );
        let output = sandbox.pdks(&["covenant", "compare", "--worktree"]);
        assert_eq!(output.status.code(), Some(0), "{}", err(&output));
        at(&yaml(&out(&output)), "/changes").clone()
    };
    sandbox.write(
        CONFIG,
        &config_of("forbid: { command: { pattern: x, message: m } }"),
    );
    git(&["init", "-q"]);
    git(&["add", CONFIG]);
    assert_eq!(changes("[x]"), json!([]));
    assert_eq!(
        changes("y"),
        json!([{ "id": "probe", "kinds": ["extract", "unknown-impact"] }])
    );
}

/// One blocking entry, and a call that breaks it.
fn blocking() -> (Sandbox, Value) {
    let entry = "enforce: block\nforbid: { command: { pattern: ^drop, message: m } }";
    (Sandbox::with(entry), shell("drop all"))
}

#[test]
fn a_check_writes_the_copy_that_compile_prints() {
    // Catches: a copy that is not written, names another source, or is written by `explain --ir`.
    let (sandbox, call) = blocking();
    let shown = out(&sandbox.pdks(&["explain", "--ir"]));
    assert!(!sandbox.path(".polydeukes").exists());
    assert_eq!(sandbox.check(&call).status.code(), Some(2));
    assert_eq!(sandbox.read(COPY), shown);
    let digest: Vec<String> = Sha256::digest(sandbox.read(CONFIG))
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let header = format!(
        "# polydeukes-generated: v1\n# source-sha256: {}\n# compiler-version: {}\n",
        digest.concat(),
        env!("CARGO_PKG_VERSION")
    );
    assert!(shown.starts_with(&header), "{shown}");

    fs::remove_file(sandbox.path(COPY)).expect("the copy is removable");
    let compiled = sandbox.pdks(&["compile"]);
    assert_eq!(compiled.status.code(), Some(0), "{}", err(&compiled));
    assert_eq!(out(&compiled), shown);
    assert_eq!(sandbox.read(COPY), shown);
    let temporary = fs::read_dir(sandbox.path(".polydeukes"))
        .expect("the directory is listable")
        .map(|entry| entry.expect("an entry reads").file_name())
        .filter(|name| name.to_string_lossy().starts_with(".generated."))
        .count();
    assert_eq!(temporary, 0);
}

#[test]
fn an_edited_copy_changes_no_verdict_and_is_replaced() {
    // Catches: a judge that reads the copy, or a header match taken as proof of the body.
    let (sandbox, call) = blocking();
    sandbox.check(&call);
    let written = sandbox.read(COPY);
    let same_length = written.replace("^drop", "^none");
    let header_only = written.lines().take(3).collect::<Vec<_>>().join("\n");
    for edited in [same_length, header_only, String::new()] {
        assert_ne!(edited, written);
        sandbox.write(COPY, &edited);
        assert_eq!(sandbox.check(&call).status.code(), Some(2));
        assert_eq!(sandbox.read(COPY), written);
    }
}

#[test]
fn a_telemetry_log_at_the_copy_path_is_kept() {
    // Catches: observation rows overwritten by the compiled config.
    let (sandbox, call) = blocking();
    let config = sandbox.read(CONFIG);
    sandbox.write(
        CONFIG,
        &format!("telemetry: {{ logPath: ./x/../{COPY} }}\n{config}"),
    );
    sandbox.check(&call);
    sandbox.check(&call);
    sandbox.pdks(&["compile"]);
    let log = sandbox.read(COPY);
    assert_eq!(log.lines().count(), 2, "{log}");
    assert!(log.contains("\tblocked\tprobe\t"), "{log}");
}

#[test]
fn the_configured_log_is_kept_while_the_environment_names_another() {
    // Catches: rows of earlier runs overwritten because this run logs elsewhere.
    let (sandbox, call) = blocking();
    let config = sandbox.read(CONFIG);
    sandbox.write(
        CONFIG,
        &format!("telemetry: {{ logPath: {COPY} }}\n{config}"),
    );
    sandbox.check(&call);
    let log = sandbox.read(COPY);
    assert!(log.contains("\tblocked\tprobe\t"), "{log}");
    let compiled = sandbox
        .command(&["compile"])
        .env("POLYDEUKES_TELEMETRY_PATH", sandbox.path("other.tsv"))
        .output()
        .expect("the pdks executable starts");
    assert_eq!(compiled.status.code(), Some(0), "{}", err(&compiled));
    assert_eq!(sandbox.read(COPY), log);
}

#[test]
fn a_log_named_like_the_directory_of_the_copy_is_still_written() {
    // Catches: `.polydeukes/` created where the log file belongs, which loses every row.
    let (sandbox, call) = blocking();
    let config = sandbox.read(CONFIG);
    sandbox.write(
        CONFIG,
        &format!("telemetry: {{ logPath: .polydeukes }}\n{config}"),
    );
    sandbox.check(&call);
    assert!(sandbox.read(".polydeukes").contains("\tblocked\tprobe\t"));
}

#[test]
fn a_file_that_differs_from_the_copy_in_letter_case_prevents_the_copy() {
    // Catches: one file given two contents where the filesystem ignores letter case.
    for setting in [
        "telemetry: { logPath: .Polydeukes/Generated.yaml }",
        "delegation: { mode: open, path: .Polydeukes/Generated.yaml }",
    ] {
        let sandbox = Sandbox::new();
        sandbox.write(CONFIG, &format!("{setting}\n"));
        sandbox.write(".Polydeukes/Generated.yaml", "disciplines: []\n");
        let compiled = sandbox.pdks(&["compile"]);
        assert_eq!(compiled.status.code(), Some(0), "{}", err(&compiled));
        assert!(err(&compiled).contains("was not written"), "{setting}");
        assert_eq!(
            sandbox.read(".Polydeukes/Generated.yaml"),
            "disciplines: []\n"
        );
    }
}

#[test]
fn a_log_whose_directories_include_the_copy_path_is_still_written() {
    // Catches: a file created where the log's own path needs a directory, which loses every row.
    for (below, written) in [
        ("log.tsv", ".polydeukes/generated.yaml/log.tsv"),
        ("../log.tsv", ".polydeukes/log.tsv"),
    ] {
        let (sandbox, call) = blocking();
        let mut child = sandbox
            .command(&["covenant", "check", "--enforce", "block"])
            .env("POLYDEUKES_TELEMETRY_PATH", sandbox.path(COPY).join(below))
            .stdin(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the pdks executable starts");
        let mut stdin = child.stdin.take().expect("stdin is piped");
        stdin
            .write_all(call.to_string().as_bytes())
            .expect("the input is written");
        drop(stdin);
        let status = child.wait().expect("the executable ends");
        assert_eq!(status.code(), Some(2), "{below}");
        assert!(sandbox.read(written).contains("\tblocked\tprobe\t"));
    }
}

#[test]
fn compile_prints_everything_when_nothing_reads_its_warning() {
    // Catches: a panic on a closed stderr that takes the compiled config and the exit code with it.
    let (sandbox, _) = blocking();
    sandbox.write(".polydeukes", "a file where the directory belongs");
    let shown = out(&sandbox.pdks(&["explain", "--ir"]));
    let (reader, writer) = std::io::pipe().expect("a pipe opens");
    drop(reader);
    let compiled = sandbox
        .command(&["compile"])
        .stderr(writer)
        .output()
        .expect("the pdks executable starts");
    assert_eq!(compiled.status.code(), Some(0));
    assert_eq!(out(&compiled), shown);
}

#[test]
fn a_run_with_an_extra_layer_leaves_the_copy_alone() {
    // Catches: a copy that swings between two contents as calls with and without a layer alternate.
    let (sandbox, call) = blocking();
    sandbox.check(&call);
    let written = sandbox.read(COPY);
    sandbox.write(
        "layer.yaml",
        "disciplines: [{ id: extra, why: w, draft: true }]\n",
    );
    let output = sandbox.piped(
        &[
            "covenant",
            "check",
            "--enforce",
            "block",
            "--config-layer",
            "layer.yaml",
        ],
        &call.to_string(),
    );
    assert_eq!(output.status.code(), Some(2), "{}", err(&output));
    assert_eq!(sandbox.read(COPY), written);
}

#[cfg(unix)]
mod links {
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

    use super::{CONFIG, COPY, Sandbox, blocking, broke, config_of, err, fs, out};

    #[test]
    fn an_unchanged_copy_is_not_rewritten() {
        // Catches: a replacement on every call.
        let (sandbox, call) = blocking();
        let inode = || fs::metadata(sandbox.path(COPY)).expect("the copy").ino();
        sandbox.check(&call);
        // Holds the first file's inode, so a replacement cannot be given the same number.
        let held = fs::File::open(sandbox.path(COPY)).expect("the copy opens");
        sandbox.check(&call);
        assert_eq!(inode(), held.metadata().expect("the first copy").ino());
    }

    #[test]
    fn a_linked_copy_or_directory_is_refused_and_the_call_is_still_judged() {
        // Catches: a write that follows a symbolic link, breaks a hard link to another file, or
        // lands in a linked directory, and a refusal that changes the verdict.
        for kind in ["file", "hard", "directory"] {
            let (sandbox, call) = blocking();
            sandbox.write("elsewhere/generated.yaml", "keep\n");
            let outside = sandbox.path("elsewhere/generated.yaml");
            if kind == "directory" {
                symlink(sandbox.path("elsewhere"), sandbox.path(".polydeukes"))
            } else {
                fs::create_dir(sandbox.path(".polydeukes")).expect("the directory is creatable");
                if kind == "file" {
                    symlink(&outside, sandbox.path(COPY))
                } else {
                    fs::hard_link(&outside, sandbox.path(COPY))
                }
            }
            .expect("the link is creatable");

            let output = sandbox.check(&call);
            assert_eq!(output.status.code(), Some(2), "{kind}: {}", err(&output));
            assert!(broke(&output).is_some(), "{kind}");
            let compiled = sandbox.pdks(&["compile"]);
            assert_eq!(compiled.status.code(), Some(0), "{kind}");
            assert!(err(&compiled).contains("was not written"), "{kind}");
            assert!(out(&compiled).starts_with("# polydeukes-generated: v1"));

            let kept = fs::read_to_string(&outside).expect("the target");
            assert_eq!(kept, "keep\n", "{kind}");
            let links = fs::metadata(&outside).expect("the target").nlink();
            assert_eq!(links, if kind == "hard" { 2 } else { 1 }, "{kind}");
        }
    }

    #[test]
    fn a_copy_linked_to_the_delegated_file_stops_no_judgment() {
        // Catches: a link left at the copy's path that turns a valid config into one that is
        // refused, or a write through that link into the team's file.
        let call = super::shell("drop all");
        for (delegated, link, target) in [
            ("team.yaml", COPY, "../team.yaml"),
            ("team/generated.yaml", ".polydeukes", "team"),
        ] {
            let sandbox = Sandbox::new();
            sandbox.write(
                CONFIG,
                &format!("delegation: {{ mode: open, path: {delegated} }}\n"),
            );
            let team =
                config_of("enforce: block\nforbid: { command: { pattern: ^drop, message: m } }");
            sandbox.write(delegated, &team);
            if link == COPY {
                fs::create_dir(sandbox.path(".polydeukes")).expect("the directory is creatable");
            }
            symlink(target, sandbox.path(link)).expect("the link is creatable");

            let output = sandbox.check(&call);
            assert_eq!(output.status.code(), Some(2), "{link}: {}", err(&output));
            assert!(broke(&output).is_some(), "{link}: {}", err(&output));
            let compiled = sandbox.pdks(&["compile"]);
            assert_eq!(compiled.status.code(), Some(0), "{}", err(&compiled));
            assert!(err(&compiled).contains("was not written"), "{link}");
            assert_eq!(sandbox.read(delegated), team, "{link}");
        }
    }

    #[test]
    fn a_config_that_links_to_the_copy_path_is_kept() {
        // Catches: the author's own config replaced by what it compiles to.
        let (sandbox, call) = blocking();
        let source = sandbox.read(CONFIG);
        sandbox.write(COPY, &source);
        fs::remove_file(sandbox.path(CONFIG)).expect("the config is removable");
        symlink(COPY, sandbox.path(CONFIG)).expect("the link is creatable");
        assert!(broke(&sandbox.check(&call)).is_some());
        assert_eq!(sandbox.read(COPY), source);
        let compiled = sandbox.pdks(&["compile"]);
        assert_eq!(compiled.status.code(), Some(0), "{}", err(&compiled));
        assert!(err(&compiled).contains("was not written"));
        assert_eq!(sandbox.read(COPY), source);
    }

    #[test]
    fn a_dangling_config_link_is_not_brought_to_life_by_the_copy() {
        // Catches: a copy that gives a second config name a file to point to, after which every
        // call is refused as ambiguous.
        for target in [COPY, ".polydeukes", ".polydeukes/../polydeukes.config.yaml"] {
            let (sandbox, call) = blocking();
            // The default log would create the linked directory itself.
            let config = sandbox.read(CONFIG);
            sandbox.write(
                CONFIG,
                &format!("telemetry: {{ logPath: log.tsv }}\n{config}"),
            );
            symlink(target, sandbox.path("polydeukes.config.yml")).expect("the link is creatable");
            for run in 1..=2 {
                let output = sandbox.check(&call);
                assert_eq!(output.status.code(), Some(2), "{target}, run {run}");
                assert!(broke(&output).is_some(), "{target}, run {run}");
            }
            let compiled = sandbox.pdks(&["compile"]);
            assert_eq!(compiled.status.code(), Some(0), "{}", err(&compiled));
            assert!(err(&compiled).contains("was not written"), "{target}");
        }
    }

    #[test]
    fn a_directory_without_write_permission_does_not_stop_the_judge() {
        // Catches: a failed write that reaches the exit code or the judge's diagnostics.
        let (sandbox, call) = blocking();
        let expected = err(&sandbox.check(&call));
        fs::remove_file(sandbox.path(COPY)).expect("the copy is removable");
        let mode = |mode| {
            fs::set_permissions(
                sandbox.path(".polydeukes"),
                fs::Permissions::from_mode(mode),
            )
            .expect("the mode is settable");
        };
        mode(0o555);
        let output = sandbox.check(&call);
        mode(0o755);
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(err(&output), expected);
    }
}
