//! English words match as words and by stem, while literal paths and identifiers keep matching as
//! written.

use crate::common::{Project, page};

fn topic(body: &str) -> String {
    page("Same doc", &[("Topic", body)])
}

fn ids(project: &Project, query: &str) -> Vec<String> {
    project
        .found(&[query])
        .into_iter()
        .map(|(id, _)| id)
        .collect()
}

// Catches scoring every substring occurrence like a whole word. The other section may still be
// returned, only not first.
#[test]
fn an_exact_english_word_outranks_unrelated_internal_substrings() {
    let project = Project::corpus(&[
        ("exact", topic("The cat sleeps on the warm mat.")),
        ("inner", topic("Concatenate each category, then truncate.")),
    ]);

    assert_eq!(
        ids(&project, "cat").first().map(String::as_str),
        Some("notes/exact#topic")
    );
}

// Catches no stemming, and stemming only the query or only the text: neither form is a substring
// of the other.
#[test]
fn an_inflected_english_word_and_its_base_find_each_other() {
    let project = Project::corpus(&[
        ("base", topic("We study the logs.")),
        ("inflected", topic("She wrote two studies.")),
    ]);

    for query in ["study", "studies"] {
        let mut got = ids(&project, query);
        got.sort();
        assert_eq!(
            got,
            ["notes/base#topic", "notes/inflected#topic"],
            "{query}"
        );
    }
}

// Catches stemming or splitting a path or identifier, which would confuse it with its sibling.
#[test]
fn a_path_or_identifier_is_not_stemmed() {
    let project = Project::corpus(&[
        (
            "plural",
            topic("See src/studies_index.rs for parse_entries."),
        ),
        ("single", topic("See src/study_index.rs for parse_entry.")),
    ]);

    for query in ["src/studies_index.rs", "parse_entries"] {
        assert_eq!(ids(&project, query), ["notes/plural#topic"], "{query}");
    }
}

// Equal lengths and frequencies make both directions tie if ranking ignores phrase order.
#[test]
fn an_inflected_phrase_outranks_the_same_words_in_reverse() {
    let project = Project::corpus(&[
        ("backward", topic("Studies session.")),
        ("forward", topic("Session studies.")),
    ]);

    for (query, first) in [
        ("session study", "notes/forward#topic"),
        ("study session", "notes/backward#topic"),
    ] {
        assert_eq!(
            ids(&project, query).first().map(String::as_str),
            Some(first)
        );
    }
}

// Counting both halves of "catalog" as query words would outrank the only real "cat".
#[test]
fn a_rare_word_outranks_full_query_coverage_by_substrings() {
    let project = Project::corpus(&[
        ("embedded", topic("Catalog.")),
        ("whole", topic("The cat.")),
        ("first", topic("Log one.")),
        ("second", topic("Log two.")),
        ("third", topic("Log six.")),
    ]);

    assert_eq!(
        ids(&project, "cat log").first().map(String::as_str),
        Some("notes/whole#topic")
    );
}

// Scoring only the shared stem would leave both queries in the same order.
#[test]
fn the_requested_spelling_ranks_first_within_a_rare_stem_family() {
    let project = Project::corpus(&[
        ("singular", topic("Access policy.")),
        ("plural", topic("Access policies.")),
        ("audit", topic("Audit log.")),
        ("session", topic("Session expiry.")),
        ("token", topic("Token rotation.")),
    ]);

    let singular = "notes/singular#topic";
    let plural = "notes/plural#topic";
    assert_eq!(ids(&project, "policies"), [plural, singular]);
    assert_eq!(ids(&project, "policy"), [singular, plural]);
}

// The sections tie without the file name, and ties follow the id, so the other one would be first.
#[test]
fn a_word_of_the_file_name_ranks_a_section_higher() {
    let project = Project::corpus(&[
        ("general-notes", topic("Session expiry.")),
        ("rollbacks-plan", topic("Session expiry.")),
    ]);

    assert_eq!(
        ids(&project, "session rollback"),
        ["notes/rollbacks-plan#topic", "notes/general-notes#topic"]
    );
}

// Both `Topic` sections hold the same text, so only the rest of their documents tells them apart.
#[test]
fn a_section_ranks_higher_when_its_document_covers_more_of_the_query() {
    let document = |other: &str| page("Same doc", &[("Topic", "Session expiry."), ("More", other)]);
    let project = Project::corpus(&[
        ("first", document("Nothing about it here.")),
        ("second", document("Rollback of a migration.")),
        ("third", topic("Token rotation.")),
    ]);

    let topics: Vec<String> = ids(&project, "session rollback")
        .into_iter()
        .filter(|id| id.ends_with("#topic"))
        .collect();
    assert_eq!(topics, ["notes/second#topic", "notes/first#topic"]);
}

// Counting the file name once per section would let unrelated sections outvote a real match.
#[test]
fn a_file_name_counts_once_however_many_sections_its_document_has() {
    for more in 0..3 {
        let document = |body: &'static str| {
            let mut sections = vec![("Topic", body)];
            sections.extend(vec![("Extra", "zzzzzzzz"); more]);
            page("Same doc", &sections)
        };
        let project = Project::corpus(&[
            ("a", document("rollback")),
            ("rollback", document("zzzzzzzz")),
        ]);

        assert_eq!(
            ids(&project, "rollbacks").first().map(String::as_str),
            Some("notes/a#topic"),
            "{more} more sections"
        );
    }
}

// Keeping one position per stem would forget that `study` came right before `reports`.
#[test]
fn repeating_a_word_keeps_the_order_of_the_earlier_ones() {
    let project = Project::corpus(&[
        ("a", topic("study other report")),
        ("z", topic("study report other")),
    ]);

    for query in ["study reports", "study reports studies"] {
        assert_eq!(
            ids(&project, query).first().map(String::as_str),
            Some("notes/z#topic"),
            "{query}"
        );
    }
}

// Texts under three characters have no measurable length, which must not void the document score.
#[test]
fn documents_too_short_to_measure_are_still_ranked_by_their_matches() {
    let document = |second| page("X", &[("A", "go"), ("B", second)]);
    let project = Project::notes();
    project.write("notes/a.md", &document("xx"));
    project.write("notes/z.md", &document("go"));

    assert_eq!(
        ids(&project, "go").first().map(String::as_str),
        Some("notes/z#a")
    );
}

// Stemming an identifier would return its sibling too.
#[test]
fn a_camel_case_identifier_is_not_stemmed() {
    let project = Project::corpus(&[
        ("plural", topic("Call parseEntries.")),
        ("single", topic("Call parseEntry.")),
    ]);

    assert_eq!(ids(&project, "parseEntries"), ["notes/plural#topic"]);
}
