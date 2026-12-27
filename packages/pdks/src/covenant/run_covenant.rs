//! The execution wrapper: translate a judgment by enforce level, consult the witness valve,
//! write the break reason to stderr, and record exactly one telemetry row per call.

use std::path::Path;

use super::ttl_witness::Valve;
use crate::core::config::Level;
use crate::core::telemetry::{self, Event};

/// Whether a person takes part in the call; `session.userMessages` is read as human
/// utterances only when one does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attendance {
    Attended,
    Unattended,
}

/// The observer's posture. `Advise` records a break without stopping it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enforce {
    Advise,
    Block,
}

impl Enforce {
    pub fn for_entry(self, level: Level) -> Self {
        match level {
            Level::Advise => Self::Advise,
            Level::Block => self,
        }
    }
}

pub enum Judgment {
    Upheld,
    Broken(String),
    /// A break a declaration found: its witnesses are the row's fifth field, and its own
    /// witness block (`opens`) can relax a block like the valve does.
    Declared {
        reason: String,
        witnesses: String,
        opens: bool,
    },
    /// A declaration that could not read a source. It blocks whatever the enforce level is.
    Unjudgeable(String),
    /// A declaration whose absent source its own supply policy let pass.
    SupplyPass,
    /// A declaration that reads what this call does not carry: human utterances in a call no
    /// human is part of, the change set in one session call, or text of the file it does not show.
    Unobserved,
}

/// What one wrapped judgment recorded. `valve_refused` is set when the valve was asked to
/// relax a block and kept it. `lowered_by_run` is set when the entry declares
/// `enforce: block` and only the run's enforce level kept the break from blocking.
pub struct Verdict {
    pub event: Event,
    pub valve_refused: bool,
    pub lowered_by_run: bool,
}

impl Verdict {
    pub fn is_blocked(&self) -> bool {
        self.event == Event::Blocked
    }
}

impl Judgment {
    /// Translate before recording so a local case can use the same verdict without a log.
    pub fn verdict(&self, enforce: Enforce, valve: Option<&Valve>) -> Verdict {
        let event = match self {
            Self::Upheld => Event::Passed,
            Self::SupplyPass | Self::Unobserved => Event::Skipped,
            Self::Broken(_) | Self::Declared { .. } if enforce == Enforce::Advise => Event::Advised,
            Self::Declared { opens: true, .. } => Event::Witnessed,
            Self::Broken(_) | Self::Declared { .. } | Self::Unjudgeable(_) => {
                if valve.is_some_and(Valve::opens) {
                    Event::Witnessed
                } else {
                    Event::Blocked
                }
            }
        };
        Verdict {
            event,
            valve_refused: event == Event::Blocked && valve.is_some(),
            lowered_by_run: false,
        }
    }
}

/// The order is judge, translate, valve: only a break that would block is put to the valve,
/// and what remains is recorded once, so a witnessed break leaves no `blocked` row.
pub fn run_covenant(
    judgment: &Judgment,
    label: &str,
    subject: &str,
    enforce: Enforce,
    valve: Option<&Valve>,
    telemetry_path: &Path,
) -> Verdict {
    let verdict = judgment.verdict(enforce, valve);
    let event = verdict.event;
    match judgment {
        Judgment::Upheld => telemetry::append(telemetry_path, event, label, subject),
        Judgment::SupplyPass => {
            telemetry::append_skipped(telemetry_path, label, subject, "supply-pass");
        }
        Judgment::Unobserved => return record_skip(label, subject, telemetry_path),
        Judgment::Broken(reason) | Judgment::Unjudgeable(reason) => {
            eprintln!("{reason}");
            telemetry::append(telemetry_path, event, label, subject);
        }
        Judgment::Declared {
            reason, witnesses, ..
        } => {
            eprintln!("{reason}");
            telemetry::append_witnesses(telemetry_path, event, label, subject, witnesses);
        }
    }
    verdict
}

/// A registration with nothing to judge records the no-op: there is no verdict to relax, so
/// the valve is not consulted.
pub fn record_skip(label: &str, subject: &str, telemetry_path: &Path) -> Verdict {
    telemetry::append_skipped(telemetry_path, label, subject, "no-observation");
    Verdict {
        event: Event::Skipped,
        valve_refused: false,
        lowered_by_run: false,
    }
}
