//! `pdks gain` — read-only telemetry summary across verdicts, disciplines, and advisory consumption.

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::check::TELEMETRY_ENV;
use crate::core::config::{DEFAULT_TELEMETRY_LOG_PATH, Surface};
use crate::core::path_text::resolve_from;
use crate::core::telemetry::{
    Event, Record, Scan, iso_utc, now_ms, parse_iso_date_utc_ms, parse_iso_utc_ms, scan_records,
};
use crate::load_config::{parse_config_source, present_config_names};

const GAIN_USAGE: &str = "usage: pdks gain [--since <duration|timestamp>] [--json]";

struct GainFlags {
    since: Option<String>,
    json: bool,
}

#[derive(Default)]
struct EventCounts {
    passed: u64,
    blocked: u64,
    witnessed: u64,
    advised: u64,
    skipped: u64,
    unattributed: u64,
}

impl EventCounts {
    fn record(&mut self, event: Event) {
        match event {
            Event::Passed => self.passed += 1,
            Event::Blocked => self.blocked += 1,
            Event::Witnessed => self.witnessed += 1,
            Event::Advised => self.advised += 1,
            Event::Skipped => self.skipped += 1,
            Event::Unattributed => self.unattributed += 1,
        }
    }

    fn total(&self) -> u64 {
        self.passed
            + self.blocked
            + self.witnessed
            + self.advised
            + self.skipped
            + self.unattributed
    }

    fn friction(&self) -> u64 {
        self.blocked + self.advised
    }
}

#[derive(Default)]
struct ConsumptionTracker {
    advised: u64,
    trackable: u64,
    consumed: u64,
    untrackable: u64,
    pending: HashMap<(String, String), u64>,
}

impl ConsumptionTracker {
    /// Subject `"-"` carries no target path, so subsequent `passed` rows cannot establish
    /// same-target consumption and it stays separated in `untrackable`.
    fn observe(&mut self, event: Event, label: &str, subject: &str) {
        match event {
            Event::Advised => {
                self.advised += 1;
                if subject == "-" {
                    self.untrackable += 1;
                } else {
                    self.trackable += 1;
                    *self
                        .pending
                        .entry((label.to_string(), subject.to_string()))
                        .or_insert(0) += 1;
                }
            }
            Event::Passed if subject != "-" => {
                if let Some(count) = self
                    .pending
                    .remove(&(label.to_string(), subject.to_string()))
                {
                    self.consumed += count;
                }
            }
            _ => {}
        }
    }

    fn unconsumed(&self) -> u64 {
        self.trackable - self.consumed
    }

    fn trackable_rate(&self) -> Option<f64> {
        rounded_ratio(self.trackable, self.advised)
    }

    fn rate(&self) -> Option<f64> {
        rounded_ratio(self.consumed, self.trackable)
    }

    fn to_json(&self) -> Value {
        json!({
            "advised": self.advised,
            "trackable": self.trackable,
            "trackableRate": self.trackable_rate(),
            "consumed": self.consumed,
            "unconsumed": self.unconsumed(),
            "untrackable": self.untrackable,
            "rate": self.rate(),
        })
    }
}

fn rounded_ratio(numerator: u64, denominator: u64) -> Option<f64> {
    if denominator == 0 {
        None
    } else {
        #[expect(
            clippy::cast_precision_loss,
            reason = "telemetry row counts fit within f64 exact integer range"
        )]
        let raw = numerator as f64 / denominator as f64;
        Some((raw * 10_000.0).round() / 10_000.0)
    }
}

#[derive(Default)]
struct DisciplineStats {
    counts: EventCounts,
    consumption: ConsumptionTracker,
}

struct DisciplineRow {
    label: String,
    configured: bool,
    stats: DisciplineStats,
}

struct ConfigContext {
    log_path: String,
    configured_ids: Vec<String>,
}

struct Report {
    display_log_path: String,
    log_present: bool,
    since_iso: Option<String>,
    first_timestamp: Option<String>,
    last_timestamp: Option<String>,
    total_rows: u64,
    malformed_rows: u64,
    totals: EventCounts,
    advisory_consumption: ConsumptionTracker,
    disciplines: Vec<DisciplineRow>,
    dead_disciplines: Vec<String>,
}

fn parse_flags(args: &[String]) -> Result<GainFlags, String> {
    let mut since: Option<String> = None;
    let mut json = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--json" => {
                if json {
                    return Err(format!("duplicate --json flag; {GAIN_USAGE}"));
                }
                json = true;
            }
            "--since" => {
                if since.is_some() {
                    return Err(format!("duplicate --since flag; {GAIN_USAGE}"));
                }
                let Some(value) = iter.next() else {
                    return Err(format!("missing value for --since; {GAIN_USAGE}"));
                };
                if value.is_empty() || value.starts_with("--") {
                    return Err(format!("missing value for --since; {GAIN_USAGE}"));
                }
                since = Some(value.clone());
            }
            _ => return Err(format!("unexpected argument '{arg}'; {GAIN_USAGE}")),
        }
    }
    Ok(GainFlags { since, json })
}

fn parse_since(value: &str, now: i64) -> Result<i64, String> {
    if let Some(unit) = value.chars().next_back()
        && let Some(num_str) = value.strip_suffix(unit)
        && !num_str.is_empty()
        && num_str.bytes().all(|byte| byte.is_ascii_digit())
    {
        let unit_ms: Option<i64> = match unit {
            'm' => Some(60_000),
            'h' => Some(3_600_000),
            'd' => Some(86_400_000),
            'w' => Some(604_800_000),
            _ => None,
        };
        if let Some(unit_ms) = unit_ms {
            let count: i64 = num_str
                .parse()
                .map_err(|error| format!("invalid --since duration '{value}': {error}"))?;
            if count < 1 {
                return Err(format!("--since duration must be at least 1: '{value}'"));
            }
            let duration_ms = count
                .checked_mul(unit_ms)
                .ok_or_else(|| format!("--since duration overflows range: '{value}'"))?;
            let cutoff_ms = now
                .checked_sub(duration_ms)
                .ok_or_else(|| format!("--since duration overflows range: '{value}'"))?;
            // Reject astronomical durations whose instant falls outside four-digit UTC years.
            if cutoff_ms < -62_167_219_200_000 {
                return Err(format!("--since duration overflows range: '{value}'"));
            }
            return Ok(cutoff_ms);
        }
    }

    if let Some(ms) = parse_iso_date_utc_ms(value).or_else(|| parse_iso_utc_ms(value)) {
        return Ok(ms);
    }

    Err(format!(
        "invalid --since '{value}'; expected <N><m|h|d|w> or UTC YYYY-MM-DD[THH:MM:SS[.sss]Z]"
    ))
}

fn load_config_context(root: &Path) -> Result<ConfigContext, String> {
    let found = present_config_names(root);
    match found.as_slice() {
        [] => Ok(ConfigContext {
            log_path: DEFAULT_TELEMETRY_LOG_PATH.to_string(),
            configured_ids: Vec::new(),
        }),
        [only] => {
            let source = fs::read_to_string(root.join(only))
                .map_err(|error| format!("failed to read {only}: {error}"))?;
            let config = parse_config_source(&source, only)?;
            let configured_ids = config
                .entries(Surface::Session)
                .iter()
                .map(|entry| entry.id.clone())
                .collect();
            Ok(ConfigContext {
                log_path: config.log_path,
                configured_ids,
            })
        }
        _ => Err(format!(
            "ambiguous Polydeukes config in {} — found {}; keep exactly one",
            root.display(),
            found.join(" and ")
        )),
    }
}

fn aggregate(
    scan: &Scan,
    cutoff_ms: Option<i64>,
    configured_ids: &[String],
    display_log_path: String,
) -> Report {
    let configured_set: HashSet<&str> = configured_ids.iter().map(String::as_str).collect();
    let mut totals = EventCounts::default();
    let mut advisory_consumption = ConsumptionTracker::default();
    let mut by_discipline: HashMap<String, DisciplineStats> = HashMap::new();
    let mut first_ms: Option<i64> = None;
    let mut last_ms: Option<i64> = None;

    for Record {
        timestamp,
        event,
        label,
        subject,
    } in &scan.records
    {
        let Some(ts_ms) = parse_iso_utc_ms(timestamp) else {
            continue;
        };
        if cutoff_ms.is_some_and(|cutoff| ts_ms < cutoff) {
            continue;
        }
        first_ms = Some(first_ms.map_or(ts_ms, |prev| prev.min(ts_ms)));
        last_ms = Some(last_ms.map_or(ts_ms, |prev| prev.max(ts_ms)));

        totals.record(*event);
        advisory_consumption.observe(*event, label, subject);

        let entry = by_discipline.entry(label.clone()).or_default();
        entry.counts.record(*event);
        entry.consumption.observe(*event, label, subject);
    }

    let dead_disciplines = configured_ids
        .iter()
        .filter(|id| !by_discipline.contains_key(id.as_str()))
        .cloned()
        .collect();

    let mut disciplines: Vec<DisciplineRow> = by_discipline
        .into_iter()
        .map(|(label, stats)| DisciplineRow {
            configured: configured_set.contains(label.as_str()),
            label,
            stats,
        })
        .collect();
    disciplines.sort_by(|left, right| {
        right
            .stats
            .counts
            .friction()
            .cmp(&left.stats.counts.friction())
            .then_with(|| right.stats.counts.total().cmp(&left.stats.counts.total()))
            .then_with(|| left.label.cmp(&right.label))
    });

    Report {
        display_log_path,
        log_present: scan.present,
        since_iso: cutoff_ms.map(iso_utc),
        first_timestamp: first_ms.map(iso_utc),
        last_timestamp: last_ms.map(iso_utc),
        total_rows: totals.total(),
        malformed_rows: scan.malformed,
        totals,
        advisory_consumption,
        disciplines,
        dead_disciplines,
    }
}

fn render_json(report: &Report) -> Result<String, String> {
    let disciplines: Vec<Value> = report
        .disciplines
        .iter()
        .map(|row| {
            let counts = &row.stats.counts;
            json!({
                "label": row.label,
                "configured": row.configured,
                "total": counts.total(),
                "passed": counts.passed,
                "blocked": counts.blocked,
                "witnessed": counts.witnessed,
                "advised": counts.advised,
                "skipped": counts.skipped,
                "unattributed": counts.unattributed,
                "advisoryConsumption": row.stats.consumption.to_json(),
            })
        })
        .collect();

    let payload = json!({
        "schemaVersion": 1,
        "logPath": report.display_log_path,
        "logPresent": report.log_present,
        "window": {
            "since": report.since_iso,
            "firstTimestamp": report.first_timestamp,
            "lastTimestamp": report.last_timestamp,
        },
        "rows": {
            "total": report.total_rows,
            "malformed": report.malformed_rows,
        },
        "totals": {
            "passed": report.totals.passed,
            "blocked": report.totals.blocked,
            "witnessed": report.totals.witnessed,
            "advised": report.totals.advised,
            "skipped": report.totals.skipped,
            "unattributed": report.totals.unattributed,
        },
        "advisoryConsumption": report.advisory_consumption.to_json(),
        "disciplines": disciplines,
        "deadDisciplines": report.dead_disciplines,
    });

    serde_json::to_string_pretty(&payload)
        .map(|text| format!("{text}\n"))
        .map_err(|error| error.to_string())
}

fn format_percent(ratio: Option<f64>) -> String {
    ratio.map_or_else(
        || "n/a".to_string(),
        |value| format!("{:.1}%", value * 100.0),
    )
}

fn format_consumption_summary(tracker: &ConsumptionTracker) -> String {
    let coverage = format_percent(tracker.trackable_rate());
    let pass = format_percent(tracker.rate());
    format!(
        "tracked {}/{} ({coverage}) · pass {}/{} ({pass}), {} unconsumed, {} untrackable",
        tracker.trackable,
        tracker.advised,
        tracker.consumed,
        tracker.trackable,
        tracker.unconsumed(),
        tracker.untrackable
    )
}

fn render_text(report: &Report) -> String {
    let mut lines = Vec::new();
    let header = match &report.since_iso {
        Some(since) => format!("pdks gain — {} · since {since}", report.display_log_path),
        None => format!("pdks gain — {}", report.display_log_path),
    };
    lines.push(header);

    if report.total_rows == 0 {
        lines.push("no telemetry collected".to_string());
        if report.malformed_rows > 0 {
            lines.push(format!("malformed: {} skipped", report.malformed_rows));
        }
        if !report.dead_disciplines.is_empty() {
            lines.push(format!(
                "dead disciplines ({}): {}",
                report.dead_disciplines.len(),
                report.dead_disciplines.join(", ")
            ));
        }
        lines.push(String::new());
        return lines.join("\n");
    }

    let totals = &report.totals;
    lines.push(format!(
        "rows: {} · passed {} · blocked {} · witnessed {} · advised {} · skipped {} · unattributed {}",
        report.total_rows,
        totals.passed,
        totals.blocked,
        totals.witnessed,
        totals.advised,
        totals.skipped,
        totals.unattributed
    ));
    lines.push(format!(
        "advisory consumption: {}",
        format_consumption_summary(&report.advisory_consumption)
    ));
    if report.malformed_rows > 0 {
        lines.push(format!("malformed: {} skipped", report.malformed_rows));
    }

    if !report.disciplines.is_empty() {
        let width = report
            .disciplines
            .iter()
            .map(|row| row.label.chars().count())
            .max()
            .unwrap_or(0);
        lines.push(String::new());
        lines.push("disciplines:".to_string());
        for row in &report.disciplines {
            let counts = &row.stats.counts;
            let cfg = if row.configured {
                ""
            } else {
                " (unconfigured)"
            };
            lines.push(format!(
                "  {:<width$}  total {:>4} · passed {:>4} · blocked {:>3} · witnessed {:>3} · advised {:>3} · skipped {:>3} · unattributed {:>3} · cons {}{cfg}",
                row.label,
                counts.total(),
                counts.passed,
                counts.blocked,
                counts.witnessed,
                counts.advised,
                counts.skipped,
                counts.unattributed,
                format_consumption_summary(&row.stats.consumption),
            ));
        }
    }

    if !report.dead_disciplines.is_empty() {
        lines.push(String::new());
        lines.push(format!(
            "dead disciplines ({}): {}",
            report.dead_disciplines.len(),
            report.dead_disciplines.join(", ")
        ));
    }

    lines.push(String::new());
    lines.join("\n")
}

/// Run `pdks gain [--since <duration|timestamp>] [--json]` against the current working directory.
pub fn run(args: &[String]) -> Result<String, String> {
    let flags = parse_flags(args)?;
    let cutoff_ms = flags
        .since
        .as_deref()
        .map(|value| parse_since(value, now_ms()))
        .transpose()?;

    let root = env::current_dir().map_err(|error| error.to_string())?;
    let context = load_config_context(&root)?;
    let (display_log_path, resolved_path) =
        if let Some(override_path) = env::var_os(TELEMETRY_ENV).filter(|value| !value.is_empty()) {
            let display = override_path.to_string_lossy().into_owned();
            let path = std::path::PathBuf::from(override_path);
            let resolved = if path.is_absolute() {
                path
            } else {
                root.join(path)
            };
            (display, resolved)
        } else {
            let resolved = resolve_from(&root, &context.log_path);
            (context.log_path, resolved)
        };
    let scan = scan_records(&resolved_path)?;
    let report = aggregate(&scan, cutoff_ms, &context.configured_ids, display_log_path);

    if flags.json {
        render_json(&report)
    } else {
        Ok(render_text(&report))
    }
}
