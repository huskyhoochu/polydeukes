//! The telemetry log: the one place the judge modules touch a file.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Passed,
    Blocked,
    Witnessed,
    Advised,
    Skipped,
    Unattributed,
}

impl Event {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Blocked => "blocked",
            Self::Witnessed => "witnessed",
            Self::Advised => "advised",
            Self::Skipped => "skipped",
            Self::Unattributed => "unattributed",
        }
    }

    /// `bypassed` is the name `witnessed` was written under in older logs.
    fn parse(text: &str) -> Option<Self> {
        match text {
            "passed" => Some(Self::Passed),
            "blocked" => Some(Self::Blocked),
            "witnessed" | "bypassed" => Some(Self::Witnessed),
            "advised" => Some(Self::Advised),
            "skipped" => Some(Self::Skipped),
            "unattributed" => Some(Self::Unattributed),
            _ => None,
        }
    }
}

pub struct Record {
    pub timestamp: String,
    pub event: Event,
    pub label: String,
    pub subject: String,
}

pub struct Scan {
    pub records: Vec<Record>,
    pub malformed: u64,
    pub present: bool,
}

/// A well-formed row. A newer minor version may write an event this one does not know.
enum Row<'a> {
    Known(Record),
    UnknownEvent { timestamp: &'a str },
}

/// A tab or line break inside a field would fabricate fields or lines.
fn sanitize(value: &str) -> String {
    value.replace(['\t', '\n', '\r'], " ")
}

/// Append one timestamped row, creating the log's directory. A logging failure never
/// changes a verdict, so it is dropped here.
pub fn append(path: &Path, event: Event, label: &str, subject: &str) {
    append_row(path, event, label, subject, "");
}

/// A `skipped` row carries its skip reason as the fifth field.
pub fn append_skipped(path: &Path, label: &str, subject: &str, reason: &str) {
    append_row(path, Event::Skipped, label, subject, &format!("\t{reason}"));
}

/// A break row carries its witness list, already serialized, as the fifth field.
pub fn append_witnesses(path: &Path, event: Event, label: &str, subject: &str, witnesses: &str) {
    append_row(
        path,
        event,
        label,
        subject,
        &format!("\t{}", sanitize(witnesses)),
    );
}

fn append_row(path: &Path, event: Event, label: &str, subject: &str, tail: &str) {
    let line = format!(
        "{}\t{}\t{}\t{}{tail}\n",
        iso_utc(now_ms()),
        event.as_str(),
        sanitize(label),
        sanitize(subject)
    );
    #[expect(
        clippy::let_underscore_must_use,
        reason = "telemetry is fail-open: a missing row must not alter the verdict"
    )]
    let _ = write_line(path, &line);
}

fn write_line(path: &Path, line: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)?
        .write_all(line.as_bytes())
}

fn parse_line(line: &str) -> Option<Row<'_>> {
    let fields: Vec<&str> = line
        .strip_suffix('\n')
        .unwrap_or(line)
        .split('\t')
        .collect();
    let (timestamp, event, label, subject, fifth) = match fields.as_slice() {
        [timestamp, event, label, subject] => (*timestamp, *event, *label, *subject, None),
        [timestamp, event, label, subject, fifth] => {
            (*timestamp, *event, *label, *subject, Some(*fifth))
        }
        _ => return None,
    };
    let Some(known) = Event::parse(event) else {
        let complete = !event.is_empty() && !label.is_empty() && !subject.is_empty();
        return complete.then_some(Row::UnknownEvent { timestamp });
    };
    if let Some(fifth) = fifth {
        let valid = if known == Event::Skipped {
            // Any reason a newer minor version may add; a stray CR is a damaged line ending.
            !fifth.is_empty() && !fifth.contains('\r')
        } else {
            serde_json::from_str::<Value>(fifth).is_ok_and(|value| value.is_array())
        };
        if !valid {
            return None;
        }
    }
    Some(Row::Known(Record {
        timestamp: timestamp.to_string(),
        event: known,
        label: label.to_string(),
        subject: subject.to_string(),
    }))
}

/// Every well-formed row of a known event; an absent or unreadable log is an empty one.
pub fn read_records(path: &Path) -> Vec<Record> {
    let Ok(bytes) = fs::read(path) else {
        return Vec::new();
    };
    String::from_utf8_lossy(&bytes)
        .split('\n')
        .filter(|line| !line.is_empty())
        .filter_map(|line| match parse_line(line)? {
            Row::Known(record) => Some(record),
            Row::UnknownEvent { .. } => None,
        })
        .collect()
}

/// Read a telemetry log, validating UTF-8, row syntax, and ISO-8601 UTC timestamps.
/// A well-formed row of an unknown event is neither a record nor malformed.
/// An absent file is `Ok(Scan { present: false, .. })`; other I/O errors return `Err`.
pub fn scan_records(path: &Path) -> Result<Scan, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Scan {
                records: Vec::new(),
                malformed: 0,
                present: false,
            });
        }
        Err(error) => {
            return Err(format!(
                "cannot read telemetry log {}: {error}",
                path.display()
            ));
        }
    };
    let mut records = Vec::new();
    let mut malformed = 0_u64;
    for raw_line in bytes.split(|&byte| byte == b'\n') {
        let raw_line = raw_line.strip_suffix(b"\r").unwrap_or(raw_line);
        if raw_line.is_empty() {
            continue;
        }
        match std::str::from_utf8(raw_line).ok().and_then(parse_line) {
            Some(Row::Known(record)) if parse_iso_utc_ms(&record.timestamp).is_some() => {
                records.push(record);
            }
            Some(Row::UnknownEvent { timestamp }) if parse_iso_utc_ms(timestamp).is_some() => {}
            _ => malformed += 1,
        }
    }
    Ok(Scan {
        records,
        malformed,
        present: true,
    })
}

fn parse_ascii_digits(bytes: &[u8]) -> Option<i64> {
    let mut value = 0_i64;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value * 10 + i64::from(byte - b'0');
    }
    Some(value)
}

fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i64, month: i64) -> Option<i64> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => Some(if is_leap_year(year) { 29 } else { 28 }),
        _ => None,
    }
}

/// Days since 1970-01-01 for a validated proleptic Gregorian (year, month, day).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let adjusted_year = year - i64::from(month <= 2);
    let era = adjusted_year.div_euclid(400);
    let year_of_era = adjusted_year.rem_euclid(400);
    let month_adj = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * month_adj + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn validate_civil_days(year: i64, month: i64, day: i64) -> Option<i64> {
    let max_day = days_in_month(year, month)?;
    if !(1..=max_day).contains(&day) {
        return None;
    }
    Some(days_from_civil(year, month, day))
}

/// Parse `YYYY-MM-DD` at `00:00:00.000Z` into milliseconds since the Unix epoch.
pub(crate) fn parse_iso_date_utc_ms(text: &str) -> Option<i64> {
    let [y0, y1, y2, y3, b'-', m0, m1, b'-', d0, d1] = text.as_bytes() else {
        return None;
    };
    let year = parse_ascii_digits(&[*y0, *y1, *y2, *y3])?;
    let month = parse_ascii_digits(&[*m0, *m1])?;
    let day = parse_ascii_digits(&[*d0, *d1])?;
    let days = validate_civil_days(year, month, day)?;
    Some(days * 86_400_000)
}

/// Parse `YYYY-MM-DDTHH:MM:SSZ` or `YYYY-MM-DDTHH:MM:SS.sssZ` into milliseconds since the Unix epoch.
pub fn parse_iso_utc_ms(text: &str) -> Option<i64> {
    let [
        y0,
        y1,
        y2,
        y3,
        b'-',
        m0,
        m1,
        b'-',
        d0,
        d1,
        b'T',
        h0,
        h1,
        b':',
        min0,
        min1,
        b':',
        s0,
        s1,
        tail @ ..,
    ] = text.as_bytes()
    else {
        return None;
    };
    let millis = match tail {
        [b'Z'] => 0_i64,
        [b'.', f0, f1, f2, b'Z'] => parse_ascii_digits(&[*f0, *f1, *f2])?,
        _ => return None,
    };
    let year = parse_ascii_digits(&[*y0, *y1, *y2, *y3])?;
    let month = parse_ascii_digits(&[*m0, *m1])?;
    let day = parse_ascii_digits(&[*d0, *d1])?;
    let hour = parse_ascii_digits(&[*h0, *h1])?;
    let minute = parse_ascii_digits(&[*min0, *min1])?;
    let second = parse_ascii_digits(&[*s0, *s1])?;
    if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) || !(0..=59).contains(&second) {
        return None;
    }
    let days = validate_civil_days(year, month, day)?;
    Some(days * 86_400_000 + hour * 3_600_000 + minute * 60_000 + second * 1_000 + millis)
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or(0)
}

/// `Date.prototype.toISOString` for a millisecond instant.
pub fn iso_utc(ms: i64) -> String {
    const DAY_MS: i64 = 86_400_000;
    let (year, month, day) = civil_from_days(ms.div_euclid(DAY_MS));
    let in_day = ms.rem_euclid(DAY_MS);
    let year = if (0..=9999).contains(&year) {
        format!("{year:04}")
    } else {
        format!(
            "{}{:06}",
            if year < 0 { '-' } else { '+' },
            year.unsigned_abs()
        )
    };
    format!(
        "{year}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        in_day / 3_600_000,
        in_day / 60_000 % 60,
        in_day / 1000 % 60,
        in_day % 1000
    )
}

/// Days since 1970-01-01 to a proleptic Gregorian (year, month, day).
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
