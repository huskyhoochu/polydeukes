//! Dispatcher: route one tool call to the registrations that claim it, and run each routed
//! judge. A registration claims a call by a protected-path mention (self-mod) or decides for
//! itself (the shell and transcript covenants); one registration only records a skip.

use std::path::Path;

use super::bash_line::{Tokenized, tokenize_command_line};
use super::run_covenant::{Attendance, Enforce, Judgment, Verdict, record_skip, run_covenant};
use super::transcript_mod::TranscriptMod;
use super::ttl_witness::Valve;
use super::{discipline, self_mod, shell_mod, transcript_mod};
use crate::core::config::{Entry, Level};
use crate::core::declaration::Scope;
use crate::core::path_text::separator_reading;
use crate::core::protocol::ToolCall;
use crate::core::telemetry::Event;

pub enum Judge {
    SelfMod {
        protected_paths: Vec<String>,
        mutating_tool_names: Vec<String>,
    },
    ShellMod {
        protected_paths: Vec<String>,
        config_path: String,
    },
    TranscriptMod(TranscriptMod),
    /// A discipline entry: routed and judged by its own declaration.
    Discipline(Box<Entry>),
    /// The entry's shell writes in scope, which no judgment observes.
    DisciplineSkip(Option<Scope>),
    ShellUnjudgeable,
}

/// One registered covenant. A judge's `protected_paths` are literal normalized paths, not globs.
pub struct Registration {
    pub label: String,
    pub judge: Judge,
}

pub struct Context<'a> {
    pub enforce: Enforce,
    pub attendance: Attendance,
    pub valve: Option<&'a Valve<'a>>,
    pub telemetry_path: &'a Path,
    pub shell_tools: &'a [String],
    pub command_args: &'a [String],
    pub supply: &'a discipline::Supply<'a>,
}

/// A call's command lines, tokenized once for every registration that reads them. `lines`
/// holds one entry per string under a command-arg name, in that order, each followed by its
/// `separator_reading` when it has one: the call does not say which shell reads it.
pub struct ShellCall {
    pub is_shell: bool,
    pub lines: Vec<Tokenized>,
    /// The command-arg strings as written, joined by line feeds.
    pub command: Option<String>,
}

impl ShellCall {
    fn new(call: &ToolCall, context: &Context) -> Self {
        let is_shell = context
            .shell_tools
            .iter()
            .any(|name| !name.is_empty() && *name == call.name);
        let commands: Vec<&str> = if is_shell {
            context
                .command_args
                .iter()
                .filter(|name| !name.is_empty())
                .filter_map(|name| call.args.as_ref()?.get(name)?.as_str())
                .collect()
        } else {
            Vec::new()
        };
        Self {
            is_shell,
            lines: commands
                .iter()
                .flat_map(|command| {
                    std::iter::once(tokenize_command_line(command)).chain(
                        separator_reading(command)
                            .as_deref()
                            .map(tokenize_command_line),
                    )
                })
                .collect(),
            command: (!commands.is_empty()).then(|| commands.join("\n")),
        }
    }
}

/// Whether a block run would stop a break of an entry at block. Judging it at that level leaves
/// out a break the entry's own witness opens, which would not stop there either.
fn stops_at_block(judge: &Judge, judgment: &Judgment, valve: Option<&Valve>) -> bool {
    matches!(judge, Judge::Discipline(entry) if entry.level == Level::Block)
        && judgment.verdict(Enforce::Block, valve).is_blocked()
}

/// Run every registration the call mentions, in registration order and without
/// short-circuiting.
pub fn dispatch(
    call: &ToolCall,
    registrations: &[Registration],
    context: &Context,
) -> Vec<Verdict> {
    let shell = ShellCall::new(call, context);
    let root = context.supply.root.to_string_lossy();
    let mut verdicts = Vec::new();
    for registration in registrations {
        // `None` as the judgment records a skip instead of judging.
        let mut enforce = context.enforce;
        let (subject, judgment): (String, Option<Judgment>) = match &registration.judge {
            Judge::SelfMod {
                protected_paths,
                mutating_tool_names,
            } => {
                if !mutating_tool_names
                    .iter()
                    .any(|name| !name.is_empty() && *name == call.name)
                {
                    continue;
                }
                let Some((subject, judgment)) = self_mod::judge(call, protected_paths, &root)
                else {
                    continue;
                };
                (subject, Some(judgment))
            }
            Judge::ShellMod {
                protected_paths,
                config_path,
            } => {
                let judge = |paths: &[String]| {
                    shell_mod::judge(&call.name, &shell, paths, call.cwd.as_deref())
                };
                // Asked first and alone: another path in the same command would hide the config,
                // and one write to it can remove every lock, so no posture softens that.
                let config = judge(std::slice::from_ref(config_path))
                    .filter(|(subject, _)| subject == config_path);
                if config.is_some() {
                    enforce = Enforce::Block;
                }
                let Some((subject, judgment)) = config.or_else(|| judge(protected_paths)) else {
                    continue;
                };
                (subject, Some(judgment))
            }
            Judge::TranscriptMod(spec) => {
                let Some(judgment) = transcript_mod::judge(spec, call, &shell) else {
                    continue;
                };
                (spec.subject().to_string(), Some(judgment))
            }
            Judge::Discipline(entry) => {
                let Some((subject, judgment)) =
                    discipline::judge(entry, call, &shell, context.supply, context.attendance)
                else {
                    continue;
                };
                enforce = enforce.for_entry(entry.level);
                (subject, Some(judgment))
            }
            Judge::DisciplineSkip(scope) => {
                let Some(path) = discipline::first_written_path(
                    scope.as_ref(),
                    call,
                    &shell,
                    context.supply.root,
                ) else {
                    continue;
                };
                (path, None)
            }
            Judge::ShellUnjudgeable => {
                if !discipline::shell_unjudgeable(&shell) {
                    continue;
                }
                ("-".to_string(), None)
            }
        };
        verdicts.push(match judgment {
            Some(judgment) => {
                let mut verdict = run_covenant(
                    &judgment,
                    &registration.label,
                    &subject,
                    enforce,
                    context.valve,
                    context.telemetry_path,
                );
                verdict.lowered_by_run = verdict.event == Event::Advised
                    && stops_at_block(&registration.judge, &judgment, context.valve);
                verdict
            }
            None => record_skip(&registration.label, &subject, context.telemetry_path),
        });
    }
    verdicts
}
