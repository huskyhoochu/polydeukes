//! `memory_search` is one `pdks memory search <query> --json [--limit n]` spawn in the memory
//! root and the child's stdout back as a value. The CLI already separates "nothing found"
//! (exit 0, `results: []`) from "could not run" (exit 2, stderr); this verb's whole job is
//! to keep that separation as two enum arms, and to parse the hits into the type generated
//! from core's schema. Every case injects the `spawn` seam and reads what it was handed, and
//! every row of the status → outcome table has a case, because `Empty` is the one arm a
//! failure must never land in.
#![expect(
    clippy::panic,
    clippy::unwrap_used,
    reason = "test assertions fail loudly by design"
)]

mod common;

use std::io;
use std::path::Path;

use common::{FIXTURE_PDKS, QUERY, RecordingSeam, fixture_root, unavailable};
use polydeukes_sdk::{
    MemorySearchOutcome, MemorySearchSpec, SpawnOutcome, SpawnSpec, memory_search,
};
use serde_json::{Value, json};

/// Injected fixture values — the section ids the fake CLI answers with.
const FIRST_ID: &str = "notes/decisions#cognee";
const SECOND_ID: &str = "notes/log#cleanup";
const THIRD_ID: &str = "notes/log#triage";

/// One result in the nine-field shape `pdks memory search --json` prints.
fn result(id: &str, trust: &str, match_path: &str, superseded_by: &[&str]) -> Value {
    json!({
        "id": id,
        "conceptId": id.split('#').next().unwrap(),
        "docTitle": "Decisions",
        "sectionTitle": "Cognee",
        "status": "active",
        "trust": trust,
        "stale": false,
        "matchPath": match_path,
        "supersededBy": superseded_by,
    })
}

fn three_hits() -> Vec<Value> {
    vec![
        result(FIRST_ID, "human-reviewed", "and", &[]),
        result(SECOND_ID, "unverified", "like", &["notes/newer"]),
        result(THIRD_ID, "machine-verified", "or", &[]),
    ]
}

fn output(results: &[Value]) -> String {
    json!({ "results": results }).to_string()
}

fn spec<'a>(
    root: &'a Path,
    spawn: &'a dyn Fn(SpawnSpec) -> io::Result<SpawnOutcome>,
) -> MemorySearchSpec<'a> {
    MemorySearchSpec {
        root,
        query: QUERY,
        limit: None,
        executable: Some(Path::new(FIXTURE_PDKS)),
        timeout: None,
        spawn: Some(spawn),
    }
}

#[test]
fn status_0_with_hits_is_found_with_every_field_in_the_clis_order() {
    // The hits are the value: a verb that returns only the first, sorts by id, or drops
    // a hit whose `supersededBy` is non-empty hands the host a different answer than
    // the CLI gave. Serializing the parsed hits back compares every field at once.
    let (_dir, root) = fixture_root();
    let seam = RecordingSeam::answering(Some(0), &output(&three_hits()), "");

    let MemorySearchOutcome::Found { hits } = memory_search(spec(&root, &|s| seam.spawn(s))) else {
        panic!("expected found");
    };

    assert_eq!(
        serde_json::to_value(&hits).expect("hits serialize"),
        Value::Array(three_hits())
    );
}

#[test]
fn every_failed_status_is_unavailable_with_its_stderr_or_a_line_naming_it() {
    // The status decides before stdout: an empty result list or hits printed before a failure
    // are not an answer. The covenant verbs' split between exit 2 and the rest does not apply.
    let (_dir, root) = fixture_root();
    let config = "pdks memory: invalid config in polydeukes.config.json\n";
    for (status, stdout, stderr, expected) in [
        (Some(2), output(&[]), config, config),
        (
            Some(1),
            String::new(),
            "node: out of memory\n",
            "node: out of memory\n",
        ),
        (
            Some(1),
            String::new(),
            "",
            "pdks memory exited with status 1 and wrote nothing on stderr",
        ),
        (
            None,
            output(&three_hits()),
            "",
            "pdks memory was killed by a signal before it answered",
        ),
    ] {
        let seam = RecordingSeam::answering(status, &stdout, stderr);

        let outcome = memory_search(spec(&root, &|s| seam.spawn(s)));

        assert_eq!(unavailable(outcome), expected, "status {status:?}");
    }
}
