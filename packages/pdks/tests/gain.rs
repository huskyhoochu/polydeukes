// Process-level integration tests of `pdks gain [--since <duration|timestamp>] [--json]`.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

const CONFIG_YAML: &str = "polydeukes.config.yaml";
const CONFIG_JSON: &str = "polydeukes.config.json";
const DEFAULT_LOG: &str = ".polydeukes/roi.log";
const TELEMETRY_ENV: &str = "POLYDEUKES_TELEMETRY_PATH";

static COUNTER: AtomicU32 = AtomicU32::new(0);

struct Sandbox {
    dir: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "pdks-gain-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("the sandbox directory is creatable");
        Self { dir }
    }

    fn pdks_with_env(&self, args: &[&str], envs: &[(&str, Option<&str>)]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pdks"));
        command.args(args).current_dir(&self.dir);
        for (key, value) in envs {
            match value {
                Some(val) => {
                    command.env(key, val);
                }
                None => {
                    command.env_remove(key);
                }
            }
        }
        command.output().expect("the pdks executable starts")
    }

    fn write(&self, rel: &str, content: &str) {
        let path = self.dir.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("the parent directory is creatable");
        }
        fs::write(path, content).expect("the sandbox file is writable");
    }

    fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.dir.join(rel)).expect("the sandbox file is readable")
    }

    fn exists(&self, rel: &str) -> bool {
        self.dir.join(rel).exists()
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.dir.join(rel)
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

fn code(output: &Output) -> Option<i32> {
    output.status.code()
}

fn parse_json(output: &Output) -> Value {
    let stdout = out(output);
    serde_json::from_str(&stdout).expect("stdout is valid JSON")
}

fn field<'a>(value: &'a Value, key: &str) -> &'a Value {
    value
        .get(key)
        .unwrap_or_else(|| unreachable!("missing JSON key '{key}' in {value}"))
}

fn as_u64(value: &Value, key: &str) -> u64 {
    field(value, key)
        .as_u64()
        .unwrap_or_else(|| unreachable!("JSON key '{key}' is not u64 in {value}"))
}

fn as_bool(value: &Value, key: &str) -> bool {
    field(value, key)
        .as_bool()
        .unwrap_or_else(|| unreachable!("JSON key '{key}' is not bool in {value}"))
}

fn as_str<'a>(value: &'a Value, key: &str) -> &'a str {
    field(value, key)
        .as_str()
        .unwrap_or_else(|| unreachable!("JSON key '{key}' is not str in {value}"))
}

fn as_array<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    field(value, key).as_array().map_or_else(
        || unreachable!("JSON key '{key}' is not array in {value}"),
        Vec::as_slice,
    )
}

fn string_array(value: &Value, key: &str) -> Vec<String> {
    as_array(value, key)
        .iter()
        .map(|item| {
            item.as_str()
                .unwrap_or_else(|| unreachable!("array item in '{key}' is not str: {item}"))
                .to_string()
        })
        .collect()
}

fn assert_rate_approx(value: &Value, expected: f64) {
    let rate = field(value, "rate")
        .as_f64()
        .unwrap_or_else(|| unreachable!("expected numeric rate in {value}"));
    assert!(
        (rate - expected).abs() < 0.0002,
        "expected rate ~{expected}, got {rate}"
    );
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or(0)
}

fn iso_utc(ms: i64) -> String {
    const DAY_MS: i64 = 86_400_000;
    let (year, month, day) = civil_from_days(ms.div_euclid(DAY_MS));
    let in_day = ms.rem_euclid(DAY_MS);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        in_day / 3_600_000,
        in_day / 60_000 % 60,
        in_day / 1000 % 60,
        in_day % 1000
    )
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

fn naming_rule(id: &str) -> String {
    format!(
        "  - id: {id}\n    declare:\n      mechanism: naming\n      scope: {{ source: target.path, include: ['\\\\.db$'] }}\n      extract:\n        outside:\n          - {{ op: source, of: target.path }}\n          - {{ op: matches, re: \"^(?!store/)\" }}\n      relate:\n        - {{ id: placed, relation: {{ op: empty, of: outside }}, message: \"{{value}}\" }}\n"
    )
}

fn session_rule(id: &str) -> String {
    format!(
        "  - id: {id}\n    declare:\n      mechanism: stated-ground\n      scope: {{ source: command, include: ['\\\\bdeploy\\\\b'] }}\n      sources: {{ session: {{ transcript: true }} }}\n      extract:\n        asked:\n          - {{ op: source, of: session }}\n          - {{ op: userTexts, re: \"deploy\" }}\n      relate:\n        - {{ id: has-ask, relation: {{ op: nonEmpty, of: asked }}, message: \"no ask\" }}\n"
    )
}

fn draft_rule(id: &str) -> String {
    format!("  - id: {id}\n    why: \"still thinking\"\n    draft: true\n")
}

fn build_config(
    telemetry_log_path: Option<&str>,
    disciplines: &[&str],
    drafts: &[&str],
    session_disciplines: &[&str],
) -> String {
    let mut cfg = String::from("protectedPaths: []\n");
    if let Some(log_path) = telemetry_log_path {
        cfg.push_str("telemetry:\n  logPath: \"");
        cfg.push_str(log_path);
        cfg.push_str("\"\n");
    }
    if !disciplines.is_empty() || !drafts.is_empty() {
        cfg.push_str("disciplines:\n");
        for id in disciplines {
            cfg.push_str(&naming_rule(id));
        }
        for id in drafts {
            cfg.push_str(&draft_rule(id));
        }
    }
    if !session_disciplines.is_empty() {
        cfg.push_str("sessionDisciplines:\n");
        for id in session_disciplines {
            cfg.push_str(&session_rule(id));
        }
    }
    cfg
}

fn tsv_row(ts: &str, event: &str, label: &str, subject: &str) -> String {
    format!("{ts}\t{event}\t{label}\t{subject}\n")
}

fn build_tsv_rows(rows: &[(&str, &str, &str, &str, Option<&str>)]) -> String {
    let mut out = String::new();
    for &(ts, event, label, subject, fifth) in rows {
        out.push_str(ts);
        out.push('\t');
        out.push_str(event);
        out.push('\t');
        out.push_str(label);
        out.push('\t');
        out.push_str(subject);
        if let Some(extra) = fifth {
            out.push('\t');
            out.push_str(extra);
        }
        out.push('\n');
    }
    out
}

#[test]
fn missing_log_exits_zero_reports_no_telemetry_and_is_read_only() {
    let sandbox = Sandbox::new();
    sandbox.write(
        CONFIG_YAML,
        &build_config(None, &["rule-a"], &["draft-rule"], &["session-rule"]),
    );

    let text_out = sandbox.pdks_with_env(&["gain"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&text_out), Some(0), "stderr: {}", err(&text_out));
    assert!(
        out(&text_out).contains("no telemetry collected"),
        "stdout: {}",
        out(&text_out)
    );
    assert!(
        !sandbox.exists(".polydeukes"),
        "missing log text run must not create .polydeukes"
    );

    let json_out = sandbox.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&json_out), Some(0), "stderr: {}", err(&json_out));
    let json = parse_json(&json_out);
    assert_eq!(as_u64(&json, "schemaVersion"), 1);
    assert!(!as_bool(&json, "logPresent"));
    assert!(
        as_str(&json, "logPath").ends_with(DEFAULT_LOG),
        "logPath: {}",
        as_str(&json, "logPath")
    );
    let window = field(&json, "window");
    assert!(field(window, "since").is_null());
    assert!(field(window, "firstTimestamp").is_null());
    assert!(field(window, "lastTimestamp").is_null());
    let rows = field(&json, "rows");
    assert_eq!(as_u64(rows, "total"), 0);
    assert_eq!(as_u64(rows, "malformed"), 0);
    let totals = field(&json, "totals");
    for key in [
        "passed",
        "blocked",
        "witnessed",
        "advised",
        "skipped",
        "unattributed",
    ] {
        assert_eq!(as_u64(totals, key), 0, "expected {key} == 0");
    }
    let consumption = field(&json, "advisoryConsumption");
    assert_eq!(as_u64(consumption, "advised"), 0);
    assert_eq!(as_u64(consumption, "trackable"), 0);
    assert_eq!(as_u64(consumption, "consumed"), 0);
    assert_eq!(as_u64(consumption, "unconsumed"), 0);
    assert_eq!(as_u64(consumption, "untrackable"), 0);
    assert!(field(consumption, "rate").is_null());
    let empty: &[Value] = &[];
    assert_eq!(as_array(&json, "disciplines"), empty);
    assert_eq!(
        string_array(&json, "deadDisciplines"),
        vec!["rule-a".to_string(), "session-rule".to_string()]
    );
    assert!(
        !sandbox.exists(".polydeukes"),
        "missing log json run must not create .polydeukes"
    );
}

#[test]
fn empty_log_exits_zero_and_reports_log_present_true() {
    let sandbox = Sandbox::new();
    sandbox.write(
        CONFIG_YAML,
        &build_config(None, &["rule-a"], &["draft-rule"], &[]),
    );
    let initial_content = "\n\n";
    sandbox.write(DEFAULT_LOG, initial_content);

    let text_out = sandbox.pdks_with_env(&["gain"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&text_out), Some(0), "stderr: {}", err(&text_out));
    assert!(
        out(&text_out).contains("no telemetry collected"),
        "stdout: {}",
        out(&text_out)
    );

    let json_out = sandbox.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&json_out), Some(0), "stderr: {}", err(&json_out));
    let json = parse_json(&json_out);
    assert_eq!(as_u64(&json, "schemaVersion"), 1);
    assert!(as_bool(&json, "logPresent"));
    assert_eq!(as_u64(field(&json, "rows"), "total"), 0);
    assert_eq!(as_u64(field(&json, "rows"), "malformed"), 0);
    assert_eq!(
        string_array(&json, "deadDisciplines"),
        vec!["rule-a".to_string()]
    );
    assert_eq!(sandbox.read(DEFAULT_LOG), initial_content);
}

fn aggregation_fixture_log() -> String {
    let valid = build_tsv_rows(&[
        // beta: 1 blocked + 1 advised + 1 passed => friction 2, total 3 (1st)
        (
            "2026-11-01T10:00:00.000Z",
            "blocked",
            "beta",
            "src/b.rs",
            Some("[\"w1\"]"),
        ),
        (
            "2026-11-01T10:01:00.000Z",
            "advised",
            "beta",
            "src/b.rs",
            None,
        ),
        (
            "2026-11-01T10:02:00.000Z",
            "passed",
            "beta",
            "src/b.rs",
            None,
        ),
        // alpha: 0 blocked + 2 advised => friction 2, total 2 (2nd: lower total than beta)
        (
            "2026-11-01T10:03:00.000Z",
            "advised",
            "alpha",
            "src/a.rs",
            None,
        ),
        (
            "2026-11-01T10:04:00.000Z",
            "advised",
            "alpha",
            "src/a2.rs",
            None,
        ),
        // unconfigured-b: 1 advised + 1 bypassed (legacy witnessed) => friction 1, total 2
        (
            "2026-11-01T10:05:00.000Z",
            "advised",
            "unconfigured-b",
            "src/ub.rs",
            None,
        ),
        (
            "2026-11-01T10:06:00.000Z",
            "bypassed",
            "unconfigured-b",
            "src/ub.rs",
            None,
        ),
        // unconfigured-a: 1 blocked + 1 skipped => friction 1, total 2 (label asc < unconfigured-b)
        (
            "2026-11-01T10:07:00.000Z",
            "blocked",
            "unconfigured-a",
            "src/ua.rs",
            None,
        ),
        (
            "2026-11-01T10:08:00.000Z",
            "skipped",
            "unconfigured-a",
            "src/ua.rs",
            Some("no-observation"),
        ),
        // gamma: 1 passed + 1 unattributed => friction 0, total 2
        (
            "2026-11-01T10:09:00.000Z",
            "passed",
            "gamma",
            "src/g.rs",
            None,
        ),
        (
            "2026-11-01T10:10:00.000Z",
            "unattributed",
            "gamma",
            "-",
            None,
        ),
        // delta: 1 witnessed => friction 0, total 1 (after gamma by total desc)
        (
            "2026-11-01T10:11:00.000Z",
            "witnessed",
            "delta",
            "cmd",
            None,
        ),
    ]);
    let malformed = "\n\
        2026-11-01T10:12:00.000Z\tpassed\talpha\n\
        2026-11-01T10:13:00.000Z\tpassed\talpha\tsrc/a.rs\t[]\textra\n\
        2026-11-01T10:14:00.000Z\twarned\t\tsrc/a.rs\n\
        2026-11-01T10:15:00.000Z\tskipped\talpha\tsrc/a.rs\t\n\
        2026-11-01T10:16:00.000Z\tblocked\talpha\tsrc/a.rs\tnot-json\n\
        not-a-timestamp\tpassed\talpha\tsrc/a.rs\n\
        2026-02-30T10:17:00.000Z\tpassed\talpha\tsrc/a.rs\n";
    format!("{valid}{malformed}")
}

#[test]
fn aggregates_events_skips_malformed_folds_bypassed_and_orders_disciplines() {
    let sandbox = Sandbox::new();
    sandbox.write(
        CONFIG_YAML,
        &build_config(
            None,
            &["alpha", "beta", "gamma", "dead-shared"],
            &["draft-rule"],
            &["delta", "dead-session"],
        ),
    );
    sandbox.write(DEFAULT_LOG, &aggregation_fixture_log());

    let output = sandbox.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&output), Some(0), "stderr: {}", err(&output));
    let json = parse_json(&output);

    let rows = field(&json, "rows");
    assert_eq!(as_u64(rows, "total"), 12);
    assert_eq!(as_u64(rows, "malformed"), 7);

    let window = field(&json, "window");
    assert!(field(window, "since").is_null());
    assert_eq!(as_str(window, "firstTimestamp"), "2026-11-01T10:00:00.000Z");
    assert_eq!(as_str(window, "lastTimestamp"), "2026-11-01T10:11:00.000Z");

    let totals = field(&json, "totals");
    assert_eq!(as_u64(totals, "passed"), 2);
    assert_eq!(as_u64(totals, "blocked"), 2);
    assert_eq!(as_u64(totals, "witnessed"), 2);
    assert_eq!(as_u64(totals, "advised"), 4);
    assert_eq!(as_u64(totals, "skipped"), 1);
    assert_eq!(as_u64(totals, "unattributed"), 1);

    let disciplines = as_array(&json, "disciplines");
    let ordered: Vec<&str> = disciplines.iter().map(|e| as_str(e, "label")).collect();
    assert_eq!(
        ordered,
        vec![
            "beta",
            "alpha",
            "unconfigured-a",
            "unconfigured-b",
            "gamma",
            "delta"
        ]
    );
    let configured: Vec<bool> = disciplines
        .iter()
        .map(|e| as_bool(e, "configured"))
        .collect();
    assert_eq!(configured, vec![true, true, false, false, true, true]);

    let unconf_b = disciplines.get(3).expect("unconfigured-b exists");
    assert_eq!(as_u64(unconf_b, "witnessed"), 1);
    assert_eq!(as_u64(unconf_b, "advised"), 1);
    assert_eq!(as_u64(unconf_b, "total"), 2);

    assert_eq!(
        string_array(&json, "deadDisciplines"),
        vec!["dead-shared".to_string(), "dead-session".to_string()]
    );
}

#[test]
fn advisory_consumption_tracks_same_label_and_subject_and_separates_untrackable() {
    let sandbox = Sandbox::new();
    sandbox.write(
        CONFIG_YAML,
        &build_config(None, &["rule-a", "rule-b"], &[], &[]),
    );

    let log = build_tsv_rows(&[
        // Two advised on (rule-a, src/a.rs), then unrelated passed on src/b.rs (no consumption)
        (
            "2026-11-10T01:00:00.000Z",
            "advised",
            "rule-a",
            "src/a.rs",
            None,
        ),
        (
            "2026-11-10T01:01:00.000Z",
            "advised",
            "rule-a",
            "src/a.rs",
            None,
        ),
        (
            "2026-11-10T01:02:00.000Z",
            "passed",
            "rule-a",
            "src/b.rs",
            None,
        ),
        // Cross-label passed on src/c.rs must not consume rule-a's advised on src/c.rs
        (
            "2026-11-10T01:03:00.000Z",
            "advised",
            "rule-a",
            "src/c.rs",
            None,
        ),
        (
            "2026-11-10T01:04:00.000Z",
            "passed",
            "rule-b",
            "src/c.rs",
            None,
        ),
        // Same (label, subject) passed consumes BOTH earlier advised rows on src/a.rs
        (
            "2026-11-10T01:05:00.000Z",
            "passed",
            "rule-a",
            "src/a.rs",
            None,
        ),
        // Advised after last passed stays unconsumed
        (
            "2026-11-10T01:06:00.000Z",
            "advised",
            "rule-a",
            "src/a.rs",
            None,
        ),
        // subject == "-" stays untrackable even when followed by passed "-"
        ("2026-11-10T01:07:00.000Z", "advised", "rule-a", "-", None),
        ("2026-11-10T01:08:00.000Z", "passed", "rule-a", "-", None),
        // rule-b: only untrackable advised rows => trackable == 0, rate == null
        ("2026-11-10T01:09:00.000Z", "advised", "rule-b", "-", None),
        ("2026-11-10T01:10:00.000Z", "advised", "rule-b", "-", None),
        ("2026-11-10T01:11:00.000Z", "passed", "rule-b", "-", None),
    ]);
    sandbox.write(DEFAULT_LOG, &log);

    let output = sandbox.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&output), Some(0), "stderr: {}", err(&output));
    let json = parse_json(&output);

    let total_cons = field(&json, "advisoryConsumption");
    assert_eq!(as_u64(total_cons, "advised"), 7);
    assert_eq!(as_u64(total_cons, "trackable"), 4);
    assert_eq!(as_u64(total_cons, "consumed"), 2);
    assert_eq!(as_u64(total_cons, "unconsumed"), 2);
    assert_eq!(as_u64(total_cons, "untrackable"), 3);
    assert_rate_approx(total_cons, 0.5);

    let disciplines = as_array(&json, "disciplines");
    let rule_a = disciplines
        .iter()
        .find(|entry| as_str(entry, "label") == "rule-a")
        .expect("rule-a present");
    let cons_a = field(rule_a, "advisoryConsumption");
    assert_eq!(as_u64(cons_a, "advised"), 5);
    assert_eq!(as_u64(cons_a, "trackable"), 4);
    assert_eq!(as_u64(cons_a, "consumed"), 2);
    assert_eq!(as_u64(cons_a, "unconsumed"), 2);
    assert_eq!(as_u64(cons_a, "untrackable"), 1);
    assert_rate_approx(cons_a, 0.5);

    let rule_b = disciplines
        .iter()
        .find(|entry| as_str(entry, "label") == "rule-b")
        .expect("rule-b present");
    let cons_b = field(rule_b, "advisoryConsumption");
    assert_eq!(as_u64(cons_b, "advised"), 2);
    assert_eq!(as_u64(cons_b, "trackable"), 0);
    assert_eq!(as_u64(cons_b, "consumed"), 0);
    assert_eq!(as_u64(cons_b, "unconsumed"), 0);
    assert_eq!(as_u64(cons_b, "untrackable"), 2);
    assert!(field(cons_b, "rate").is_null());
}

#[test]
fn since_filters_relative_durations() {
    let sandbox = Sandbox::new();
    let now = now_ms();
    let minute = 60_000_i64;
    let hour = 60 * minute;
    let day = 24 * hour;

    let mut rel_log = String::new();
    for offset in [
        -20 * minute,
        -40 * minute,
        -23 * hour,
        -25 * hour,
        -6 * day,
        -8 * day,
        -13 * day,
        -15 * day,
    ] {
        rel_log.push_str(&tsv_row(&iso_utc(now + offset), "passed", "rel", "a.rs"));
    }
    sandbox.write(DEFAULT_LOG, &rel_log);

    for (flag, expected_rows) in [("30m", 1_u64), ("24h", 3), ("7d", 5), ("2w", 7)] {
        let output = sandbox.pdks_with_env(
            &["gain", "--since", flag, "--json"],
            &[(TELEMETRY_ENV, None)],
        );
        assert_eq!(
            code(&output),
            Some(0),
            "flag {flag}, stderr: {}",
            err(&output)
        );
        let json = parse_json(&output);
        assert_eq!(
            as_u64(field(&json, "rows"), "total"),
            expected_rows,
            "flag {flag}"
        );
        assert!(
            field(field(&json, "window"), "since").is_string(),
            "flag {flag} should populate window.since"
        );
    }
}

#[test]
fn since_filters_absolute_utc_inclusively() {
    let sandbox = Sandbox::new();
    sandbox.write(
        CONFIG_YAML,
        &build_config(None, &["rule-old", "rule-edge", "rule-after"], &[], &[]),
    );
    let abs_log = build_tsv_rows(&[
        (
            "2026-10-14T23:59:59.999Z",
            "advised",
            "rule-old",
            "src/x.rs",
            None,
        ),
        (
            "2026-10-14T23:59:59.999Z",
            "advised",
            "rule-after",
            "src/z.rs",
            None,
        ),
        (
            "2026-10-15T00:00:00.000Z",
            "passed",
            "rule-edge",
            "src/x.rs",
            None,
        ),
        (
            "2026-10-15T12:30:00.000Z",
            "passed",
            "rule-after",
            "src/z.rs",
            None,
        ),
        (
            "2026-10-15T12:30:00.500Z",
            "advised",
            "rule-after",
            "src/z.rs",
            None,
        ),
    ]);
    sandbox.write(DEFAULT_LOG, &abs_log);

    let day_out = sandbox.pdks_with_env(
        &["gain", "--since", "2026-10-15", "--json"],
        &[(TELEMETRY_ENV, None)],
    );
    assert_eq!(code(&day_out), Some(0), "stderr: {}", err(&day_out));
    let day_json = parse_json(&day_out);
    assert_eq!(as_u64(field(&day_json, "rows"), "total"), 3);
    assert_eq!(
        as_str(field(&day_json, "window"), "since"),
        "2026-10-15T00:00:00.000Z"
    );
    assert_eq!(
        string_array(&day_json, "deadDisciplines"),
        vec!["rule-old".to_string()]
    );
    // Pre-window advised row for (rule-after, src/z.rs) must NOT be counted as consumed.
    let day_cons = field(&day_json, "advisoryConsumption");
    assert_eq!(as_u64(day_cons, "advised"), 1);
    assert_eq!(as_u64(day_cons, "consumed"), 0);
    assert_eq!(as_u64(day_cons, "unconsumed"), 1);

    let sec_out = sandbox.pdks_with_env(
        &["gain", "--since", "2026-10-15T12:30:00Z", "--json"],
        &[(TELEMETRY_ENV, None)],
    );
    assert_eq!(code(&sec_out), Some(0), "stderr: {}", err(&sec_out));
    let sec_json = parse_json(&sec_out);
    assert_eq!(as_u64(field(&sec_json, "rows"), "total"), 2);
    assert_eq!(
        string_array(&sec_json, "deadDisciplines"),
        vec!["rule-old".to_string(), "rule-edge".to_string()]
    );

    let ms_out = sandbox.pdks_with_env(
        &["gain", "--since", "2026-10-15T12:30:00.500Z", "--json"],
        &[(TELEMETRY_ENV, None)],
    );
    assert_eq!(code(&ms_out), Some(0), "stderr: {}", err(&ms_out));
    let ms_json = parse_json(&ms_out);
    assert_eq!(as_u64(field(&ms_json, "rows"), "total"), 1);
    assert_eq!(
        as_str(field(&ms_json, "window"), "firstTimestamp"),
        "2026-10-15T12:30:00.500Z"
    );
}

#[test]
fn invalid_since_exits_two_with_empty_stdout() {
    let sandbox = Sandbox::new();
    for args in [
        &["gain", "--since", "0d"][..],
        &["gain", "--since", "-5d"][..],
        &["gain", "--since", "not-a-date"][..],
        &["gain", "--since", "2026-02-30"][..],
        &["gain", "--since", "999999999w"][..],
        &["gain", "--since", "--json"][..],
        &["gain", "--since"][..],
        &["gain", "--since", "1d", "--since", "2d"][..],
    ] {
        let output = sandbox.pdks_with_env(args, &[(TELEMETRY_ENV, None)]);
        assert_eq!(code(&output), Some(2), "args: {args:?}");
        assert_eq!(out(&output), "", "args: {args:?}");
        assert_ne!(err(&output).trim(), "", "args: {args:?}");
        assert!(!sandbox.exists(".polydeukes"), "args: {args:?}");
    }
}

#[test]
fn log_path_precedence_and_config_states() {
    // 1. Precedence: POLYDEUKES_TELEMETRY_PATH > config telemetry.logPath > .polydeukes/roi.log
    let sandbox = Sandbox::new();
    sandbox.write(
        CONFIG_YAML,
        &build_config(Some("custom/config.log"), &["rule-a"], &[], &[]),
    );
    sandbox.write(
        DEFAULT_LOG,
        &tsv_row("2026-11-20T00:00:00.000Z", "passed", "from-default", "a"),
    );
    sandbox.write(
        "custom/config.log",
        &tsv_row("2026-11-20T00:00:00.000Z", "blocked", "from-config", "b"),
    );
    sandbox.write(
        "env.log",
        &tsv_row("2026-11-20T00:00:00.000Z", "advised", "from-env", "c"),
    );

    let env_path = sandbox.path("env.log");
    let env_str = env_path.to_str().expect("temp path is UTF-8");
    let from_env = sandbox.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, Some(env_str))]);
    assert_eq!(code(&from_env), Some(0), "stderr: {}", err(&from_env));
    let env_json = parse_json(&from_env);
    assert_eq!(as_u64(field(&env_json, "totals"), "advised"), 1);
    assert_eq!(
        as_str(
            as_array(&env_json, "disciplines").first().expect("row"),
            "label"
        ),
        "from-env"
    );

    // Empty env var must fall back to config telemetry.logPath.
    let empty_env = sandbox.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, Some(""))]);
    assert_eq!(code(&empty_env), Some(0), "stderr: {}", err(&empty_env));
    let empty_env_json = parse_json(&empty_env);
    assert_eq!(as_u64(field(&empty_env_json, "totals"), "blocked"), 1);
    assert_eq!(
        as_str(
            as_array(&empty_env_json, "disciplines")
                .first()
                .expect("row"),
            "label"
        ),
        "from-config"
    );

    // Unset env var uses config telemetry.logPath.
    let from_cfg = sandbox.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&from_cfg), Some(0), "stderr: {}", err(&from_cfg));
    let cfg_json = parse_json(&from_cfg);
    assert_eq!(as_u64(field(&cfg_json, "totals"), "blocked"), 1);

    // 2. Missing config succeeds with deadDisciplines: [] and configured: false
    let no_cfg = Sandbox::new();
    no_cfg.write(
        DEFAULT_LOG,
        &tsv_row("2026-11-20T00:00:00.000Z", "passed", "from-default", "a"),
    );
    let no_cfg_out = no_cfg.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&no_cfg_out), Some(0), "stderr: {}", err(&no_cfg_out));
    let no_cfg_json = parse_json(&no_cfg_out);
    let empty: &[Value] = &[];
    assert_eq!(as_array(&no_cfg_json, "deadDisciplines"), empty);
    assert!(!as_bool(
        as_array(&no_cfg_json, "disciplines").first().expect("row"),
        "configured"
    ));

    // 3. Invalid config fails with exit 2 and empty stdout
    let bad_cfg = Sandbox::new();
    bad_cfg.write(CONFIG_YAML, "unknownKey: true\n");
    let bad_out = bad_cfg.pdks_with_env(&["gain"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&bad_out), Some(2));
    assert_eq!(out(&bad_out), "");
    assert_ne!(err(&bad_out).trim(), "");
    assert!(!bad_cfg.exists(".polydeukes"));

    // 4. Ambiguous config fails with exit 2 and empty stdout
    let ambig_cfg = Sandbox::new();
    ambig_cfg.write(CONFIG_YAML, "protectedPaths: []\n");
    ambig_cfg.write(CONFIG_JSON, "{\"protectedPaths\": []}\n");
    let ambig_out = ambig_cfg.pdks_with_env(&["gain"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&ambig_out), Some(2));
    assert_eq!(out(&ambig_out), "");
    assert_ne!(err(&ambig_out).trim(), "");
    assert!(!ambig_cfg.exists(".polydeukes"));
}

#[cfg(unix)]
#[test]
fn builtin_gain_rejects_bad_flags_without_running_extension() {
    use std::os::unix::fs::PermissionsExt;

    let sandbox = Sandbox::new();
    let bin_dir = sandbox.path("bin");
    fs::create_dir_all(&bin_dir).expect("bin directory is creatable");
    let marker = sandbox.path("extension-ran");
    let script_path = bin_dir.join("pdks-gain");
    fs::write(
        &script_path,
        format!(
            "#!/bin/sh\nprintf 'EXTENSION RAN\\n'\nprintf x > '{}'\n",
            marker.display()
        ),
    )
    .expect("extension script is writable");
    fs::set_permissions(&script_path, fs::Permissions::from_mode(0o755))
        .expect("extension script is chmod-able");

    let path_str = bin_dir.to_str().expect("bin path is UTF-8");
    for args in [
        &["gain", "--unknown"][..],
        &["gain", "extra"][..],
        &["gain", "--json", "--json"][..],
        &["Gain", "extra"][..],
    ] {
        let output = sandbox.pdks_with_env(args, &[("PATH", Some(path_str))]);
        assert_eq!(code(&output), Some(2), "args: {args:?}");
        assert_eq!(out(&output), "", "args: {args:?}");
        assert_ne!(err(&output).trim(), "", "args: {args:?}");
        assert!(
            !marker.exists(),
            "pdks-gain extension must not run for {args:?}"
        );
    }
}

#[test]
fn text_output_renders_summary_consumption_malformed_and_dead_disciplines() {
    let sandbox = Sandbox::new();
    sandbox.write(
        CONFIG_YAML,
        &build_config(None, &["rule-active", "rule-dead"], &[], &[]),
    );
    let recent = iso_utc(now_ms() - 3_600_000);
    let mut log = build_tsv_rows(&[
        (&recent, "advised", "rule-active", "src/a.rs", None),
        (&recent, "advised", "rule-active", "src/b.rs", None),
        (&recent, "passed", "rule-active", "src/a.rs", None),
        (&recent, "passed", "rule-active", "src/b.rs", None),
        (&recent, "advised", "rule-active", "src/c.rs", None),
        (&recent, "advised", "rule-active", "-", None),
        (&recent, "blocked", "rule-active", "src/d.rs", None),
        (&recent, "witnessed", "rule-active", "src/e.rs", None),
        (
            &recent,
            "skipped",
            "rule-active",
            "src/f.rs",
            Some("supply-pass"),
        ),
        (&recent, "unattributed", "rule-active", "-", None),
    ]);
    log.push_str("bad-line\n2026-11-30T00:00:00.000Z\tpassed\trule-active\n");
    sandbox.write(DEFAULT_LOG, &log);

    let output = sandbox.pdks_with_env(&["gain", "--since", "7d"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&output), Some(0), "stderr: {}", err(&output));
    let stdout = out(&output);
    assert!(stdout.contains("pdks gain —"), "stdout: {stdout}");
    assert!(stdout.contains("since"), "stdout: {stdout}");
    for token in [
        "passed",
        "blocked",
        "witnessed",
        "advised",
        "skipped",
        "unattributed",
        "2/3",
        "untrackable",
        "malformed: 2 skipped",
        "rule-active",
        "rule-dead",
    ] {
        assert!(
            stdout.contains(token),
            "expected '{token}' in text output:\n{stdout}"
        );
    }

    // Valid rows == 0 with malformed > 0 reports both no telemetry collected and skipped count.
    let only_bad = Sandbox::new();
    only_bad.write(DEFAULT_LOG, "bad-1\nbad-2\n");
    let bad_only_out = only_bad.pdks_with_env(&["gain"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(
        code(&bad_only_out),
        Some(0),
        "stderr: {}",
        err(&bad_only_out)
    );
    let bad_stdout = out(&bad_only_out);
    assert!(
        bad_stdout.contains("no telemetry collected"),
        "stdout: {bad_stdout}"
    );
    assert!(
        bad_stdout.contains("malformed: 2 skipped"),
        "stdout: {bad_stdout}"
    );
}

#[test]
fn rows_of_an_unknown_event_are_ignored_without_counting_as_malformed() {
    // Catches: an event added by a newer minor version reported as log damage, or counted.
    let sandbox = Sandbox::new();
    sandbox.write(
        DEFAULT_LOG,
        "2026-11-01T10:00:00.000Z\tpassed\talpha\tsrc/a.rs\n\
         2026-11-01T10:01:00.000Z\tdeferred\talpha\tsrc/a.rs\n\
         2026-11-01T10:02:00.000Z\tdeferred\tbeta\tsrc/b.rs\tnot-json\n",
    );
    let output = sandbox.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&output), Some(0), "stderr: {}", err(&output));
    let json = parse_json(&output);
    assert_eq!(as_u64(field(&json, "rows"), "total"), 1);
    assert_eq!(as_u64(field(&json, "rows"), "malformed"), 0);
    assert_eq!(as_array(&json, "disciplines").len(), 1);

    // Catches: an unknown event name excusing damage elsewhere in the row.
    let damaged = Sandbox::new();
    damaged.write(
        DEFAULT_LOG,
        "2026-11-01T10:00:00.000Z\tdeferred\talpha\n\
         2026-11-01T10:00:00.000Z\tdeferred\talpha\tsrc/a.rs\t[]\textra\n\
         2026-02-30T10:00:00.000Z\tdeferred\talpha\tsrc/a.rs\n\
         2026-11-01T10:00:00.000Z\t\talpha\tsrc/a.rs\n\
         2026-11-01T10:00:00.000Z\tdeferred\t\tsrc/a.rs\n\
         2026-11-01T10:00:00.000Z\tdeferred\talpha\t\n",
    );
    let output = damaged.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&output), Some(0), "stderr: {}", err(&output));
    let json = parse_json(&output);
    assert_eq!(as_u64(field(&json, "rows"), "total"), 0);
    assert_eq!(as_u64(field(&json, "rows"), "malformed"), 6);
}

#[test]
fn a_skipped_row_with_an_unknown_reason_counts_as_skipped() {
    // Catches: a skip reason added by a newer minor version reported as log damage.
    let sandbox = Sandbox::new();
    sandbox.write(
        DEFAULT_LOG,
        "2026-11-01T10:00:00.000Z\tskipped\talpha\tsrc/a.rs\tfuture-reason\n",
    );
    let output = sandbox.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&output), Some(0), "stderr: {}", err(&output));
    let json = parse_json(&output);
    assert_eq!(as_u64(field(&json, "totals"), "skipped"), 1);
    assert_eq!(as_u64(field(&json, "rows"), "malformed"), 0);
}

#[test]
fn crlf_logs_invalid_utf8_and_unreadable_paths_preserve_invariants() {
    // 1. CRLF log lines keep subject == "-" untrackable, ignore CRLF blank lines, and reject extra CR.
    let crlf = Sandbox::new();
    crlf.write(
        DEFAULT_LOG,
        "2026-11-10T01:00:00.000Z\tadvised\tshell-rule\t-\r\n\r\n2026-11-10T01:01:00.000Z\tpassed\tshell-rule\t-\r\n2026-11-10T01:02:00.000Z\tskipped\tshell-rule\t-\tno-observation\r\r\n",
    );
    let out_crlf = crlf.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&out_crlf), Some(0), "stderr: {}", err(&out_crlf));
    let json = parse_json(&out_crlf);
    assert_eq!(as_u64(field(&json, "rows"), "total"), 2);
    assert_eq!(as_u64(field(&json, "rows"), "malformed"), 1);
    let cons = field(&json, "advisoryConsumption");
    assert_eq!(as_u64(cons, "trackable"), 0);
    assert_eq!(as_u64(cons, "consumed"), 0);
    assert_eq!(as_u64(cons, "untrackable"), 1);
    assert!(field(cons, "rate").is_null());

    // 2. Invalid UTF-8 bytes in a log row count as malformed instead of colliding on U+FFFD.
    let bad_utf8 = Sandbox::new();
    let log_path = bad_utf8.dir.join(DEFAULT_LOG);
    fs::create_dir_all(log_path.parent().expect("log parent exists"))
        .expect("log parent is creatable");
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"2026-11-10T01:00:00.000Z\tadvised\trule-a\tsrc/\xff\n");
    bytes.extend_from_slice("2026-11-10T01:01:00.000Z\tpassed\trule-a\tsrc/\u{FFFD}\n".as_bytes());
    fs::write(&log_path, bytes).expect("raw log bytes writable");
    let out_utf8 = bad_utf8.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&out_utf8), Some(0), "stderr: {}", err(&out_utf8));
    let json_utf8 = parse_json(&out_utf8);
    assert_eq!(as_u64(field(&json_utf8, "rows"), "total"), 1);
    assert_eq!(as_u64(field(&json_utf8, "rows"), "malformed"), 1);
    assert_eq!(
        as_u64(field(&json_utf8, "advisoryConsumption"), "consumed"),
        0
    );

    // 3. Unreadable telemetry path (directory) exits 2 with empty stdout.
    let dir_log = Sandbox::new();
    let dir_target = dir_log.dir.join("not-a-file");
    fs::create_dir_all(&dir_target).expect("dir target creatable");
    let dir_str = dir_target.to_string_lossy().into_owned();
    let out_dir = dir_log.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, Some(&dir_str))]);
    assert_eq!(code(&out_dir), Some(2));
    assert_eq!(out(&out_dir), "");
    assert_ne!(err(&out_dir).trim(), "");

    // 4. Invalid UTF-8 in config file exits 2 with empty stdout.
    let bad_cfg = Sandbox::new();
    fs::write(
        bad_cfg.dir.join("polydeukes.config.json"),
        b"{\"telemetry\":{\"logPath\":\"a\xff.log\"}}\n",
    )
    .expect("raw config bytes writable");
    let out_cfg = bad_cfg.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&out_cfg), Some(2));
    assert_eq!(out(&out_cfg), "");
    assert_ne!(err(&out_cfg).trim(), "");
}

#[test]
fn advisory_coverage_distinguishes_trackable_share_from_followup_pass_rate() {
    let sandbox = Sandbox::new();
    let mut rows = vec![
        (
            "2026-12-01T00:00:01.000Z",
            "advised",
            "path-rule",
            "src/a.rs",
            None,
        ),
        (
            "2026-12-01T00:00:02.000Z",
            "passed",
            "path-rule",
            "src/a.rs",
            None,
        ),
        (
            "2026-12-01T00:00:03.000Z",
            "advised",
            "path-rule",
            "src/b.rs",
            None,
        ),
        (
            "2026-12-01T00:00:04.000Z",
            "passed",
            "path-rule",
            "src/b.rs",
            None,
        ),
        (
            "2026-12-01T00:00:05.000Z",
            "advised",
            "path-rule",
            "src/c.rs",
            None,
        ),
    ];
    for idx in 0..7 {
        rows.push((
            match idx {
                0 => "2026-12-01T00:00:06.000Z",
                1 => "2026-12-01T00:00:07.000Z",
                2 => "2026-12-01T00:00:08.000Z",
                3 => "2026-12-01T00:00:09.000Z",
                4 => "2026-12-01T00:00:10.000Z",
                5 => "2026-12-01T00:00:11.000Z",
                _ => "2026-12-01T00:00:12.000Z",
            },
            "advised",
            "shell-rule",
            "-",
            None,
        ));
    }
    sandbox.write(DEFAULT_LOG, &build_tsv_rows(&rows));

    let json_out = sandbox.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&json_out), Some(0), "stderr: {}", err(&json_out));
    let json = parse_json(&json_out);
    assert_eq!(as_u64(&json, "schemaVersion"), 1);
    let cons = field(&json, "advisoryConsumption");
    assert_eq!(as_u64(cons, "advised"), 10);
    assert_eq!(as_u64(cons, "trackable"), 3);
    assert_eq!(as_u64(cons, "consumed"), 2);
    assert_eq!(as_u64(cons, "unconsumed"), 1);
    assert_eq!(as_u64(cons, "untrackable"), 7);
    assert_eq!(field(cons, "trackableRate").as_f64(), Some(0.3));
    assert_eq!(field(cons, "rate").as_f64(), Some(0.6667));

    let text_out = sandbox.pdks_with_env(&["gain"], &[(TELEMETRY_ENV, None)]);
    assert_eq!(code(&text_out), Some(0), "stderr: {}", err(&text_out));
    let stdout = out(&text_out);
    assert!(
        stdout.contains("advisory consumption: tracked 3/10 (30.0%) · pass 2/3 (66.7%), 1 unconsumed, 7 untrackable"),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("tracked 3/3 (100.0%) · pass 2/3 (66.7%), 1 unconsumed, 0 untrackable"),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("tracked 0/7 (0.0%) · pass 0/0 (n/a), 0 unconsumed, 7 untrackable"),
        "stdout: {stdout}"
    );
}

#[test]
fn advisory_coverage_boundaries_mark_zero_denominators_as_undefined_in_json_and_text() {
    let check =
        |log: &str, expected_tracked: Option<f64>, expected_pass: Option<f64>, needle: &str| {
            let sandbox = Sandbox::new();
            sandbox.write(DEFAULT_LOG, log);
            let json =
                parse_json(&sandbox.pdks_with_env(&["gain", "--json"], &[(TELEMETRY_ENV, None)]));
            let cons = field(&json, "advisoryConsumption");
            assert_eq!(field(cons, "trackableRate").as_f64(), expected_tracked);
            assert_eq!(field(cons, "rate").as_f64(), expected_pass);
            let text = out(&sandbox.pdks_with_env(&["gain"], &[(TELEMETRY_ENV, None)]));
            assert!(text.contains(needle), "stdout: {text}");
        };

    // 1. Empty log: both denominators are 0 -> JSON null, text "no telemetry collected".
    check("", None, None, "no telemetry collected");

    // 2. Non-empty log with 0 advisories: both denominators are 0 -> JSON null, text n/a.
    check(
        &tsv_row(
            "2026-12-01T00:00:01.000Z",
            "passed",
            "clean-rule",
            "src/a.rs",
        ),
        None,
        None,
        "tracked 0/0 (n/a) · pass 0/0 (n/a), 0 unconsumed, 0 untrackable",
    );

    // 3. All untrackable: trackableRate = 0.0, rate = null / n/a.
    check(
        &[
            tsv_row("2026-12-01T00:00:01.000Z", "advised", "shell-rule", "-"),
            tsv_row("2026-12-01T00:00:02.000Z", "advised", "shell-rule", "-"),
        ]
        .concat(),
        Some(0.0),
        None,
        "tracked 0/2 (0.0%) · pass 0/0 (n/a), 0 unconsumed, 2 untrackable",
    );

    // 4. All trackable: trackableRate = 1.0, rate = 0.75.
    check(
        &[
            tsv_row(
                "2026-12-01T00:00:01.000Z",
                "advised",
                "path-rule",
                "src/a.rs",
            ),
            tsv_row(
                "2026-12-01T00:00:02.000Z",
                "passed",
                "path-rule",
                "src/a.rs",
            ),
            tsv_row(
                "2026-12-01T00:00:03.000Z",
                "advised",
                "path-rule",
                "src/b.rs",
            ),
            tsv_row(
                "2026-12-01T00:00:04.000Z",
                "passed",
                "path-rule",
                "src/b.rs",
            ),
            tsv_row(
                "2026-12-01T00:00:05.000Z",
                "advised",
                "path-rule",
                "src/c.rs",
            ),
            tsv_row(
                "2026-12-01T00:00:06.000Z",
                "passed",
                "path-rule",
                "src/c.rs",
            ),
            tsv_row(
                "2026-12-01T00:00:07.000Z",
                "advised",
                "path-rule",
                "src/d.rs",
            ),
        ]
        .concat(),
        Some(1.0),
        Some(0.75),
        "tracked 4/4 (100.0%) · pass 3/4 (75.0%), 1 unconsumed, 0 untrackable",
    );
}
