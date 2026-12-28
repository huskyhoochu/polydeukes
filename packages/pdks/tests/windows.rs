#![cfg(windows)]
//! Process-level tests of what only Windows has: several spellings of one path, and extensions
//! installed as `.cmd` files.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Value, json};

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        Self::below(&std::env::temp_dir())
    }

    fn below(parent: &Path) -> Self {
        let root = parent.join(format!(
            "pdks-windows-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("dist")).expect("the sandbox is creatable");
        fs::write(root.join("dist/x.js"), "x\n").expect("the file is writable");
        fs::write(
            root.join("polydeukes.config.yaml"),
            "protectedPaths:\n  - 'dist'\ntelemetry:\n  logPath: 'roi.log'\n",
        )
        .expect("the config is writable");
        Self(root)
    }

    fn check(&self, call: &Value) -> Output {
        self.check_in(call, &json!(null))
    }

    fn check_in(&self, call: &Value, session: &Value) -> Output {
        let mut input = json!({
            "toolCalls": [call], "subagentSpawns": [], "userMessages": [],
            "tools": {"mutating": ["Edit"], "shell": ["Bash"], "commandArgs": ["command"]},
        });
        if let (Value::Object(fields), false) = (&mut input, session.is_null()) {
            fields.insert("session".to_owned(), session.clone());
        }
        let mut child = Command::new(env!("CARGO_BIN_EXE_pdks"))
            .args(["covenant", "check", "--enforce", "block"])
            .current_dir(&self.0)
            .env("HOME", &self.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("pdks starts");
        child
            .stdin
            .take()
            .expect("stdin is piped")
            .write_all(input.to_string().as_bytes())
            .expect("stdin is writable");
        child.wait_with_output().expect("pdks finishes")
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn assert_blocked(output: &Output, path: &str) {
    let reason = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.code() == Some(2) && reason.contains("protected path"),
        "{path}: {output:?}"
    );
}

fn edit(path: &str) -> Value {
    json!({"name": "Edit", "args": {"file_path": path},
        "fileChange": {"kind": "modify", "path": path, "pre": "x\n", "post": "y\n"}})
}

#[test]
fn every_spelling_of_a_protected_file_is_blocked() {
    // Catches: a comparison on the raw text, which each of these spellings gets past.
    let sandbox = Sandbox::new();
    let root = sandbox.0.to_string_lossy().into_owned();
    let (drive, below) = root.split_once(':').expect("temp has a drive letter");
    let git_bash = format!(
        "/{}{}/dist/x.js",
        drive.to_lowercase(),
        below.replace('\\', "/")
    );
    let spellings = [
        r"dist\x.js".to_owned(),
        r"DIST\X.js".to_owned(),
        r"src\..\dist\x.js".to_owned(),
        r"dist.\x.js.".to_owned(),
        r"dist\x.js::$DATA".to_owned(),
        format!(r"{root}\dist\x.js"),
        format!(r"\\?\{root}\dist\x.js"),
        format!(r"\\.\{root}\dist\x.js"),
        format!(r"{drive}:dist\x.js"),
        format!(r"\\localhost\{drive}${below}\dist\x.js"),
        format!(r"{below}\dist\x.js"),
        format!("{}/dist/x.js", root.to_lowercase().replace('\\', "/")),
        git_bash,
    ];
    for path in &spellings {
        let edit = json!({"name": "Edit", "args": {"file_path": path},
            "fileChange": {"kind": "modify", "path": path, "pre": "x\n", "post": "y\n"}});
        let output = sandbox.check(&edit);
        assert_blocked(&output, path);
        let shell = json!({"name": "Bash", "args": {"command": format!("rm {path}")}});
        let output = sandbox.check(&shell);
        assert_blocked(&output, path);
    }
    // Catches: reading `\` as a separator only before a letter or a digit.
    for path in [r"dist\*", r"dist\(a)\x.js", r"dist\[id].js", r"dist\@x\y"] {
        let shell = json!({"name": "Bash", "args": {"command": format!("rm {path}")}});
        assert_blocked(&sandbox.check(&shell), path);
    }
    // Catches: a glob compared by the exact case of the names it expands to.
    for path in [r"D?ST\X.js", "POLYDEUKES.CONFIG.*"] {
        let shell = json!({"name": "Bash", "args": {"command": format!("rm {path}")}});
        assert_blocked(&sandbox.check(&shell), path);
    }
    // Catches: a comparison so loose that it blocks everything.
    for path in [r"distant\x.js", r"src\dist.js"] {
        let shell = json!({"name": "Bash", "args": {"command": format!("rm {path}")}});
        let output = sandbox.check(&shell);
        assert_eq!(output.status.code(), Some(0), "rm {path}: {output:?}");
    }
}

#[test]
fn a_short_name_is_the_long_name_it_stands_for() {
    // Catches: a comparison that never asks the disk, where `POLYDE~1.YAM` names no protected file.
    let sandbox = Sandbox::new();
    if !sandbox.0.join("POLYDE~1.YAM").exists() {
        eprintln!("this volume keeps no short names");
        return;
    }
    fs::create_dir(sandbox.0.join("src")).expect("a directory is creatable");
    fs::write(
        sandbox.0.join("polydeukes.config.yaml"),
        "protectedPaths:\n  - 'src/long-file-name.js'\n",
    )
    .expect("the config is writable");
    fs::write(sandbox.0.join("src/long-file-name.js"), "x\n").expect("the file is writable");
    for (cwd, command) in [
        (".", "rm POLYDE~1.YAM"),
        (".", "cd src && rm ../POLYDE~1.YAM"),
        ("src", "rm LONG-F~1.JS"),
        ("src", "rm ./LONG-F~1.JS"),
    ] {
        let shell = json!({"name": "Bash", "args": {"command": command}, "cwd": cwd});
        assert_blocked(&sandbox.check(&shell), command);
    }
}

#[test]
fn every_spelling_of_the_transcript_is_blocked() {
    // Catches: a spelling the whole-path comparison of the evidence file reads as another file.
    let sandbox = Sandbox::new();
    let root = sandbox.0.to_string_lossy().into_owned();
    let (drive, below) = root.split_once(':').expect("temp has a drive letter");
    let session =
        json!({"evidencePath": format!(r"{root}\s.jsonl"), "userMessages": [], "toolCalls": []});
    for path in [
        format!(r"{root}\s.jsonl"),
        format!(r"\\.\{root}\s.jsonl"),
        format!(r"\\?\{root}\s.jsonl"),
        format!(r"\\localhost\{drive}${below}\s.jsonl"),
        format!(r"\/?/{}/s.jsonl", root.replace('\\', "/")),
        format!(r"{below}\S.JSONL"),
        "s.jsonl::$DATA".to_owned(),
    ] {
        for command in [format!("rm '{path}'"), format!("rm {path}")] {
            let shell = json!({"name": "Bash", "args": {"command": command}, "cwd": "."});
            let output = sandbox.check_in(&shell, &session);
            assert_eq!(output.status.code(), Some(2), "{command}: {output:?}");
        }
    }
    let shell = json!({"name": "Bash", "args": {"command": "rm other.jsonl"}, "cwd": "."});
    let output = sandbox.check_in(&shell, &session);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

#[test]
fn a_change_of_the_session_record_is_blocked_however_its_root_is_spelled() {
    // Catches: the project root taken off by exact text, which leaves a record spelled with
    // another case absolute and the changed file relative.
    let sandbox = Sandbox::new();
    let root = sandbox.0.to_string_lossy().into_owned();
    for evidence in [
        format!(r"{root}\s.jsonl"),
        format!(r"{}\s.jsonl", root.to_lowercase()),
        format!("{}/s.jsonl", root.to_uppercase().replace('\\', "/")),
    ] {
        let session = json!({"evidencePath": evidence, "userMessages": [], "toolCalls": []});
        let output = sandbox.check_in(&edit("s.jsonl"), &session);
        assert_eq!(output.status.code(), Some(2), "{evidence}: {output:?}");
        let output = sandbox.check_in(&edit("other.jsonl"), &session);
        assert_eq!(output.status.code(), Some(0), "{evidence}: {output:?}");
    }
}

#[test]
fn a_protected_path_is_found_behind_a_junction() {
    // Catches: a directory junction, which needs no privilege to create, read as a plain
    // directory or followed to a spelling no protected entry has, also one that was made with
    // another case of the project root.
    let sandbox = Sandbox::new();
    let outside = Sandbox::new();
    fs::write(
        sandbox.0.join("polydeukes.config.yaml"),
        "protectedPaths: ['dist', 'real', 'far', 'lower']\n",
    )
    .expect("the config is writable");
    fs::create_dir(sandbox.0.join("stored")).expect("a directory is creatable");
    fs::create_dir(sandbox.0.join("held")).expect("a directory is creatable");
    let lower = sandbox.0.join("held").to_string_lossy().to_lowercase();
    fs::create_dir(outside.0.join("kept")).expect("a directory is creatable");
    for (link, target) in [
        ("alias", sandbox.0.join("dist")),
        ("real", sandbox.0.join("stored")),
        ("far", outside.0.join("kept")),
        ("lower", PathBuf::from(lower)),
    ] {
        let made = Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(sandbox.0.join(link))
            .arg(target)
            .output()
            .expect("cmd starts");
        assert!(made.status.success(), "{made:?}");
    }
    let kept = outside.0.join("kept").to_string_lossy().into_owned();
    for path in [
        "alias/x.js",
        r"stored\a",
        "held/a",
        &format!(r"{kept}\x.js"),
    ] {
        assert_blocked(&sandbox.check(&edit(path)), path);
    }
    for path in ["other/a", &format!(r"{kept}-other\x.js")] {
        let output = sandbox.check(&edit(path));
        assert_eq!(output.status.code(), Some(0), "{path}: {output:?}");
    }
    // Catches: a shell word compared only as written, or read from the root after a `cd`, also one
    // with the drive option of `cmd.exe`; and any variable of PowerShell taken for the home.
    let shell = |command: &str| json!({"name": "Bash", "args": {"command": command}});
    for command in [
        "rm alias/x.js",
        r"rm alias\x.js",
        r"cd other && rm ..\alias\x.js",
        r"cd /d other && rm ..\alias\x.js",
        r"rm $env:UserProfile\alias\x.js",
        "rm stored/a",
    ] {
        assert_blocked(&sandbox.check(&shell(command)), command);
    }
    // Catches: also the `/` a word ends with taken for the drive that holds a protected directory.
    for command in ["rm other/a", "ls other/", r"rm $env:TEMP\alias\x.js"] {
        let output = sandbox.check(&shell(command));
        assert_eq!(output.status.code(), Some(0), "{command}: {output:?}");
    }
}

#[test]
fn a_new_file_is_scoped_under_the_name_it_is_created_with() {
    // Catches: a scope matched against `a.ts.` or `a.ts::$DATA`, both of which create `a.ts`.
    let sandbox = Sandbox::new();
    fs::write(
        sandbox.0.join("polydeukes.config.yaml"),
        r"telemetry: { logPath: 'roi.log' }
disciplines:
  - id: 'no-todo'
    why: 'test'
    enforce: 'block'
    declare:
      mechanism: 'added-only'
      scope: { source: 'target.path', include: ['^src/.*\.ts$'] }
      extract:
        todo: [{ op: 'source', of: 'post' }, { op: 'matches', re: 'TODO' }]
      relate:
        - { id: 'none', relation: { op: 'empty', of: 'todo' }, message: 'no TODO' }
",
    )
    .expect("the config is writable");
    for path in ["src/a.ts", "src/a.ts.", r"src\a.ts::$DATA"] {
        let write = json!({"name": "Edit", "args": {"file_path": path},
            "fileChange": {"kind": "create", "path": path, "post": "TODO\n"}});
        let output = sandbox.check(&write);
        assert_eq!(output.status.code(), Some(2), "{path}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("no TODO"),
            "{path}: {output:?}"
        );
    }
}

#[test]
fn a_backslash_after_a_closing_quote_joins_one_path() {
    // Catches: reading `"src"\a\x.js` as `src` followed by a path at the drive root.
    let sandbox = Sandbox::new();
    fs::write(
        sandbox.0.join("polydeukes.config.yaml"),
        "protectedPaths:\n  - 'src/a'\n",
    )
    .expect("the config is writable");
    let command = r#"rm "src"\a\x.js"#;
    let shell = json!({"name": "Bash", "args": {"command": command}});
    assert_blocked(&sandbox.check(&shell), command);
}

#[test]
fn a_one_letter_directory_at_the_drive_root_is_not_a_drive() {
    // Catches: `\q\project\dist\x.js` read as a file on drive `Q:`, outside the project.
    let temp = std::env::temp_dir();
    let drive_root = temp.ancestors().last().expect("temp has a root");
    let letter = drive_root.join("q");
    let created_parent = fs::create_dir(&letter).is_ok();
    let sandbox = Sandbox::below(&letter);
    let root = sandbox.0.to_string_lossy().into_owned();
    let (_, below) = root.split_once(':').expect("the root has a drive letter");
    let path = format!(r"{below}\dist\x.js");
    let edit = json!({"name": "Edit", "args": {"file_path": path},
        "fileChange": {"kind": "modify", "path": path, "pre": "x\n", "post": "y\n"}});
    let edited = sandbox.check(&edit);
    let session =
        json!({"evidencePath": format!(r"{root}\s.jsonl"), "userMessages": [], "toolCalls": []});
    let removals: Vec<(String, Output)> = [
        format!(r"rm {below}\s.jsonl"),
        format!(r#"rm "{below}\s.jsonl""#),
        format!(
            "rm {}/s.jsonl",
            below.replace('\\', "/").replacen('/', r"\", 1)
        ),
    ]
    .into_iter()
    .map(|command| {
        let shell = json!({"name": "Bash", "args": {"command": command}, "cwd": "."});
        let output = sandbox.check_in(&shell, &session);
        (command, output)
    })
    .collect();
    drop(sandbox);
    if created_parent {
        fs::remove_dir(&letter).ok();
    }
    assert_blocked(&edited, &path);
    for (command, output) in removals {
        assert_eq!(output.status.code(), Some(2), "{command}: {output:?}");
    }
}

#[test]
fn an_extension_installed_as_a_cmd_file_runs_with_its_arguments_and_exit_code() {
    // Catches: looking for `pdks-<name>.exe` only, which npm does not put on PATH.
    let sandbox = Sandbox::new();
    let bin = sandbox.0.join("bin");
    fs::create_dir_all(&bin).expect("the bin directory is creatable");
    fs::write(
        bin.join("pdks-hello.cmd"),
        "@echo ran %1 %2\r\n@exit /b 7\r\n",
    )
    .expect("the script is writable");
    let output = Command::new(env!("CARGO_BIN_EXE_pdks"))
        .args(["hello", "a", "b"])
        .env("PATH", &bin)
        .output()
        .expect("pdks starts");
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "ran a b");
}
