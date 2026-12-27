//! `pdks explain` — render both surfaces' assembled registrations and the locks without judging.
//!
//! The registrations come from the same assembly the judge uses, so the text reports the table
//! that would judge. Nothing is written: no telemetry row, no baseline.

use std::fs;
use std::path::Path;

use crate::check::{assemble, staged_roster};
use crate::core::config::{Config, Entry, Level, Surface};
use crate::core::declaration::{ALL_AXES, ALL_RELATIONS, Binding};
use crate::core::review;
use crate::covenant::discipline::unobserved_on;
use crate::covenant::dispatch::{Judge, Registration};
use crate::host_support::format_hosts_line;
use crate::load_config::{discover_config_path, parse_config_source, parse_text};

/// Names the session evidence path; the assembly needs a present value to build the
/// conditional registration, and nothing prints it.
const EVIDENCE_PATH_KEY: &str = "session.evidencePath";

fn declare_description(entry: &Entry) -> String {
    let declaration = &entry.declaration;
    let (axes, relations) = declaration.shape();
    let axes = ALL_AXES.iter().filter(|axis| axes.contains(axis));
    let relations = ALL_RELATIONS
        .iter()
        .filter(|relation| relations.contains(relation));
    let relate: Vec<&str> = declaration
        .relate
        .iter()
        .map(|relate| relate.id.as_str())
        .collect();
    let (scope, include, exclude) = declaration.scope.as_ref().map_or_else(
        || ("scope every world".to_string(), 0, 0),
        |scope| {
            (
                format!("scope {}", scope.source),
                scope.include.len(),
                scope.exclude.len(),
            )
        },
    );
    let sidecar = declaration
        .sources
        .iter()
        .filter(|(_, binding)| matches!(binding, Binding::Sidecar))
        .count();
    let transcript = declaration
        .sources
        .iter()
        .filter(|(_, binding)| matches!(binding, Binding::Transcript))
        .count();
    let kinds: Vec<String> = [("sidecar", sidecar), ("transcript", transcript)]
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(kind, count)| format!("{kind} {count}"))
        .collect();
    let counted = if kinds.is_empty() {
        String::new()
    } else {
        format!(" ({})", kinds.join(", "))
    };
    let valve = if declaration.witness.is_some() {
        "✓"
    } else {
        "—"
    };
    let why = if entry.why.is_some() { "✓" } else { "—" };
    let level = if entry.level == Level::Block {
        " · enforce: block"
    } else {
        ""
    };
    format!(
        "{} · {} · {} {} · {scope} · include {include} · exclude {exclude} · sources {}{counted} \
         · valve {valve} · why {why}{level}",
        declaration.mechanism,
        axes.copied().collect::<Vec<_>>().join(","),
        relations.copied().collect::<Vec<_>>().join(","),
        relate.join(", "),
        declaration.sources.len(),
    )
}

fn row(kind: &str, label: &str, width: usize, description: &str) -> String {
    format!("  {kind:<8} {label:<width$} {description}")
}

/// How a session call without a human treats the entry: its body needs user text, or it is judged.
fn unattended_suffix(entry: &Entry) -> String {
    let declaration = &entry.declaration;
    let mode = if declaration.body_reads_user_texts() {
        "skip"
    } else {
        "judge"
    };
    let valve = if declaration.witness.is_some() && declaration.witness_reads_user_texts() {
        " · unattended: valve closed"
    } else {
        ""
    };
    format!(" · unattended: {mode}{valve}")
}

fn render_surface(
    header: &str,
    surface: Surface,
    registrations: &[Registration],
    drafts: &[String],
    hosts: &[String],
) -> String {
    let width = registrations
        .iter()
        .map(|registration| &registration.label)
        .chain(drafts)
        .map(|label| label.chars().count())
        .max()
        .unwrap_or(0);
    let (mut declare, mut skip, mut meta) = (0, 0, 0);
    let mut lines = Vec::new();
    for registration in registrations {
        let label = &registration.label;
        match &registration.judge {
            Judge::DisciplineSkip(_) | Judge::ShellMod { .. } => {}
            Judge::SelfMod {
                protected_paths, ..
            } => {
                meta += 1;
                let description = format!("paths {}", protected_paths.len());
                lines.push(row("meta", label, width, &description));
            }
            Judge::TranscriptMod(_) => {
                meta += 1;
                let description = format!("content predicate · conditional: {EVIDENCE_PATH_KEY}");
                lines.push(row("meta", label, width, &description));
            }
            Judge::ShellUnjudgeable => {
                skip += 1;
                let description = "a shell command whose write target this layer cannot determine";
                lines.push(row("skip", label, width, description));
            }
            Judge::Discipline(entry) => {
                if unobserved_on(surface, &entry.declaration) {
                    skip += 1;
                    let description = "reads changes — judged on the change-set surface";
                    lines.push(row("skip", label, width, description));
                    continue;
                }
                declare += 1;
                let mut description = declare_description(entry);
                if surface == Surface::Session {
                    description.push_str(&unattended_suffix(entry));
                }
                lines.push(row("declare", label, width, &description));
                if surface == Surface::Session
                    && let Some(host_line) = format_hosts_line(&entry.declaration, hosts)
                {
                    lines.push(host_line);
                }
            }
        }
    }
    for draft in drafts {
        lines.push(row("draft", draft, width, "unpromoted — no judgment"));
    }
    let tally = format!(
        "  registrations {} · declare {declare} · skip {skip} · meta {meta} · draft {}",
        meta + declare + skip,
        drafts.len()
    );
    let mut all = vec![header.to_string(), tally];
    all.extend(lines);
    all.join("\n")
}

const LOCK_HINT: &str =
    "  next: once an item judges as you intend, set `locked: true` on it. An agent can add a lock;
  from then on only a person can change, unlock or remove that item. A `protectedPaths` list takes
  its lock as `{ locked: true, paths: [...] }`.";

const SESSION_LIST_NOTE: &str = "note: entries under `sessionDisciplines:` can move to `disciplines:` as they are; what an entry
  reads decides the surface that judges it.";

/// Whether each policy block and discipline is locked, and how to lock the open ones.
pub fn render_locks(config: &Config) -> String {
    let items = review::items(config);
    let held = items.iter().filter(|item| item.held).count();
    let mut lines = vec![format!(
        "locks: {held} of {} locked · unlocked unless `locked: true`",
        items.len()
    )];
    if held > 0 && !items.iter().any(review::Item::is_witness) {
        lines.push(
            "  [locked]   block      witness · absent: only a person can add it while a lock exists"
                .to_string(),
        );
    }
    for item in &items {
        let status = if item.held { "[locked]" } else { "[unlocked]" };
        let kind = if item.is_block {
            "block"
        } else if item.is_draft() {
            "draft"
        } else {
            "discipline"
        };
        let implied = if item.held && !item.locked() {
            " · implied: it opens the other locks"
        } else {
            ""
        };
        lines.push(format!("  {status:<10} {kind:<10} {}{implied}", item.name));
    }
    if items.iter().any(|item| !item.held && !item.is_draft()) {
        lines.push(LOCK_HINT.to_string());
    }
    lines.join("\n")
}

pub fn explain(root: &Path, hosts: &[String]) -> Result<String, String> {
    let config_path = discover_config_path(root)?;
    let source = fs::read(root.join(&config_path)).map_err(|error| error.to_string())?;
    let source = String::from_utf8_lossy(&source);
    let config = parse_config_source(&source, &config_path)?;
    // The compiled config fills this list with routed entries, so only the text tells who wrote it.
    let session_list_note = if parse_text(&source, &config_path)?
        .get("sessionDisciplines")
        .is_some()
    {
        format!("\n\n{SESSION_LIST_NOTE}")
    } else {
        String::new()
    };

    let session = assemble(
        root,
        &config,
        &config_path,
        config.entries(Surface::Session),
        &staged_roster(),
        &[],
        Some(EVIDENCE_PATH_KEY),
    );
    let change_set = assemble(
        root,
        &config,
        &config_path,
        config.entries(Surface::ChangeSet),
        &staged_roster(),
        &[],
        None,
    );

    let shared = config.shared_count;
    let session_only = config.entries(Surface::Session).len() - shared;
    let session_header = format!(
        "input: call IR (one call, stdin) · disciplines {shared} · sessionDisciplines \
         {session_only} · disciplines: advise unless enforce: block · meta: block"
    );
    let change_set_header = format!(
        "input: --diff (change set, stdin) · disciplines {shared} · disciplines: advise unless \
         enforce: block and the run passes --enforce block"
    );
    Ok(format!(
        "pdks explain — {config_path}\n\n{}\n\n{}\n\n{}{session_list_note}\n",
        render_surface(
            &session_header,
            Surface::Session,
            &session,
            &config.drafts,
            hosts
        ),
        render_surface(
            &change_set_header,
            Surface::ChangeSet,
            &change_set,
            &config.drafts,
            &[]
        ),
        render_locks(&config)
    ))
}
