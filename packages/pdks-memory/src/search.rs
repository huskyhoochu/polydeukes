//! Finds sections by the query's terms and ranks them with one bm25 formula over 2,000-character
//! chunks.

use std::cmp::Ordering;
use std::collections::HashMap;

use memchr::memmem::Finder;
use serde_json::{Value, json};

use crate::config::Settings;
use crate::corpus::{Corpus, Doc, Section};
use crate::english;
use crate::expand;
use crate::log::now_millis;
use crate::normalize::{has_hangul, is_js_space, normalize_query, query_words};
use crate::output::pairs;
use crate::parallel::map_runs;

const MAX_CHUNK: usize = 2000;
const K1: f64 = 1.2;
const B: f64 = 0.75;
const IDF_FLOOR: f64 = 1e-6;
const PROXIMITY_ALPHA: f64 = 0.3;
/// How much the whole document's bm25 adds to each of its sections. From 0.7 up, long documents
/// push the best sections down.
const DOCUMENT_WEIGHT: f64 = 0.2;

pub struct Hit {
    pub id: String,
    pub concept_id: String,
    pub doc_title: String,
    pub section_title: String,
    pub status: String,
    pub trust: &'static str,
    pub stale: bool,
    pub match_path: &'static str,
    pub superseded_by: Vec<String>,
}

impl Hit {
    pub fn json(&self) -> Value {
        json!({
            "id": self.id,
            "conceptId": self.concept_id,
            "docTitle": self.doc_title,
            "sectionTitle": self.section_title,
            "status": self.status,
            "trust": self.trust,
            "stale": self.stale,
            "matchPath": self.match_path,
            "supersededBy": self.superseded_by,
        })
    }
}

fn as_f64(count: usize) -> f64 {
    f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}

/// The offsets just after each separator of the level found inside `chars[start..end]`: blank
/// lines, then line breaks, then whitespace runs.
fn cuts(chars: &[char], start: usize, end: usize, level: usize) -> Vec<usize> {
    let mut found = Vec::new();
    let mut at = start;
    while at < end {
        let here = chars.get(at).copied().unwrap_or_default();
        let mut next = at + 1;
        match level {
            0 if here == '\n' => {
                let mut blank = next;
                while blank < end && matches!(chars.get(blank), Some(' ' | '\t')) {
                    blank += 1;
                }
                if blank < end && chars.get(blank) == Some(&'\n') {
                    found.push(blank + 1);
                    next = blank + 1;
                }
            }
            1 if here == '\n' => found.push(next),
            2 if is_js_space(here) => {
                while next < end && chars.get(next).copied().is_some_and(is_js_space) {
                    next += 1;
                }
                found.push(next);
            }
            _ => {}
        }
        at = next;
    }
    found
}

/// Splits `chars[start..end]` into spans of at most 2,000 characters, cutting after a separator
/// and packing pieces greedily. A piece over the limit is re-split at the next level and its parts
/// are packed among themselves only; a run with no whitespace stays whole.
fn place(chars: &[char], start: usize, end: usize, level: usize, spans: &mut Vec<(usize, usize)>) {
    if end - start <= MAX_CHUNK || level > 2 {
        spans.push((start, end));
        return;
    }
    let mut edges = cuts(chars, start, end, level);
    if edges.last() != Some(&end) {
        edges.push(end);
    }
    let mut from = start;
    let mut packed = start;
    for cut in edges {
        if packed > from && cut - from > MAX_CHUNK {
            place(chars, from, packed, level + 1, spans);
            from = packed;
        }
        packed = cut;
    }
    place(chars, from, packed, level + 1, spans);
}

/// One passage of a section body, its ASCII-lowercased text and its trigram count.
struct Chunk {
    len: usize,
    /// Word counts by stem, titles included; `None` leaves every term matched as written.
    stems: Option<english::Counts>,
    text: String,
}

/// One section with the lowercased fields a term is looked up in.
struct Entry<'a> {
    doc: &'a Doc,
    section: &'a Section,
    id: String,
    concept: String,
    doc_title: String,
    title: String,
    /// Word counts by stem of the file name, with the same condition as a chunk's.
    file: Option<english::Counts>,
    chunks: Vec<Chunk>,
}

fn trigrams(text: &str) -> usize {
    text.chars().count().saturating_sub(2)
}

/// The sections of the corpus. `groups` are the terms to count by English stem, if any.
fn entries<'a>(corpus: &'a Corpus, groups: Option<&[Vec<String>]>) -> Vec<Entry<'a>> {
    map_runs(&corpus.docs, 16, |docs| {
        let mut index = groups.and_then(english::Index::for_query);
        let mut found = Vec::new();
        for doc in docs {
            for section in &doc.sections {
                // The newline that ends a body's last line is a terminator, not text to measure.
                let body = section.body.strip_suffix('\n').unwrap_or(&section.body);
                let chars: Vec<char> = body.chars().collect();
                let mut spans = Vec::new();
                place(&chars, 0, chars.len(), 0, &mut spans);
                let titles = trigrams(&doc.title) + trigrams(&section.title);
                let doc_title = doc.title.to_ascii_lowercase();
                let title = section.title.to_ascii_lowercase();
                let file = doc
                    .id
                    .rsplit('/')
                    .next()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let file = index.as_mut().map(|index| {
                    let mut counts = english::Counts::default();
                    index.add(&mut counts, &file, 1);
                    counts
                });
                let chunks = spans
                    .into_iter()
                    .map(|(start, end)| {
                        let text: String =
                            chars.get(start..end).unwrap_or_default().iter().collect();
                        let len = titles + trigrams(&text);
                        let text = text.to_ascii_lowercase();
                        Chunk {
                            len,
                            stems: index.as_mut().map(|index| {
                                let mut counts = english::Counts::default();
                                index.add(&mut counts, &doc_title, 2);
                                index.add(&mut counts, &title, 2);
                                index.add(&mut counts, &text, 1);
                                counts
                            }),
                            text,
                        }
                    })
                    .collect();
                found.push(Entry {
                    doc,
                    section,
                    id: section.id.to_ascii_lowercase(),
                    concept: doc.id.to_ascii_lowercase(),
                    doc_title,
                    title,
                    file,
                    chunks,
                });
            }
        }
        found
    })
}

/// What one term matched: its bm25 score in each chunk it is in, and the sections whose id it
/// starts.
struct TermMatch {
    scores: Vec<Vec<Option<Score>>>,
    /// Its bm25 score in each whole document, in corpus order.
    documents: Vec<f64>,
    by_id: Vec<bool>,
}

struct Score {
    value: f64,
    whole: bool,
}

impl TermMatch {
    fn covered(&self, entry: usize) -> bool {
        self.by_id(entry)
            || self
                .scores
                .get(entry)
                .is_some_and(|chunks| chunks.iter().flatten().any(|score| score.whole))
    }

    fn in_text(&self, entry: usize) -> bool {
        self.scores
            .get(entry)
            .is_some_and(|chunks| chunks.iter().any(Option::is_some))
    }

    fn by_id(&self, entry: usize) -> bool {
        self.by_id.get(entry).copied().unwrap_or_default()
    }
}

fn coverage(matches: &[Vec<TermMatch>], index: usize) -> usize {
    matches
        .iter()
        .filter(|group| group.iter().any(|term| term.covered(index)))
        .count()
}

struct Frequency {
    tf: f64,
    literal: usize,
    /// The larger of its counts as spelled and by stem, without the file name.
    most: usize,
}

fn relative_length(len: usize, avglen: f64) -> f64 {
    if avglen > 0.0 {
        as_f64(len) / avglen
    } else {
        0.0
    }
}

fn stem_count(counts: Option<&english::Counts>, stem: Option<&String>) -> usize {
    counts
        .zip(stem)
        .and_then(|(counts, stem)| counts.words.get(stem).copied())
        .unwrap_or_default()
}

fn idf(total: f64, frequency: usize) -> f64 {
    let matched = as_f64(frequency);
    let value = ((total - matched + 0.5) / (matched + 0.5)).ln();
    if value <= 0.0 { IDF_FLOOR } else { value }
}

fn bm25(idf: f64, tf: f64, ratio: f64) -> f64 {
    -idf * tf * (K1 + 1.0) / (tf + K1 * (1.0 - B + B * ratio))
}

/// The runs of entries that belong to one document.
fn documents<'e, 'a>(entries: &'e [Entry<'a>]) -> impl Iterator<Item = &'e [Entry<'a>]> {
    entries.chunk_by(|a, b| std::ptr::eq(a.doc, b.doc))
}

/// One term's bm25 score in each document, its sections read as one text.
fn document_scores(
    entries: &[Entry],
    counts: &[Vec<Frequency>],
    stem: Option<&String>,
) -> Vec<f64> {
    let mut counts = counts.iter();
    let found: Vec<(usize, usize)> = documents(entries)
        .map(|sections| {
            let text: usize = counts
                .by_ref()
                .take(sections.len())
                .flatten()
                .map(|count| count.most)
                .sum();
            let file = sections.first().and_then(|entry| entry.file.as_ref());
            let chunks = sections.iter().flat_map(|entry| &entry.chunks);
            (
                text + stem_count(file, stem),
                chunks.map(|chunk| chunk.len).sum(),
            )
        })
        .collect();
    let total = as_f64(found.len());
    let avglen = as_f64(found.iter().map(|(_, len)| len).sum()) / total;
    let idf = idf(total, found.iter().filter(|(tf, _)| *tf > 0).count());
    found
        .iter()
        .map(|(tf, len)| bm25(idf, as_f64(*tf), relative_length(*len, avglen)))
        .collect()
}

fn term_match(entries: &[Entry], total: f64, avglen: f64, term: &str) -> TermMatch {
    let lower = term.to_ascii_lowercase();
    let finder = Finder::new(&lower);
    let count = |text: &str| finder.find_iter(text.as_bytes()).count();
    let stem = english::stem(term);
    let counts: Vec<Vec<Frequency>> = entries
        .iter()
        .map(|entry| {
            let file = stem_count(entry.file.as_ref(), stem.as_ref());
            let titles = 2 * (count(&entry.doc_title) + count(&entry.title));
            entry
                .chunks
                .iter()
                .map(|chunk| {
                    let found = titles + count(&chunk.text);
                    let words = stem_count(chunk.stems.as_ref(), stem.as_ref());
                    let english = stem.is_some() && chunk.stems.is_some();
                    let tf = if english {
                        english::tf(words + file, found)
                    } else {
                        as_f64(found)
                    };
                    // Inside longer words only: weak evidence for the passage, none for its document.
                    if english && words == 0 {
                        Frequency {
                            tf,
                            literal: found.min(1),
                            most: 0,
                        }
                    } else {
                        Frequency {
                            tf,
                            literal: found,
                            most: words.max(found),
                        }
                    }
                })
                .collect()
        })
        .collect();
    // Substrings are fallback evidence. They must not dilute the IDF of whole words.
    let words = counts
        .iter()
        .flatten()
        .filter(|count| count.tf >= 1.0)
        .count();
    let matched = if words > 0 {
        words
    } else {
        counts
            .iter()
            .flatten()
            .filter(|count| count.tf > 0.0)
            .count()
    };
    let term_idf = idf(total, matched);
    let literal_idf = stem.as_ref().map(|_| {
        idf(
            total,
            counts.iter().flatten().filter(|c| c.literal > 0).count(),
        )
    });
    let scores = entries
        .iter()
        .zip(&counts)
        .map(|(entry, counts)| {
            entry
                .chunks
                .iter()
                .zip(counts)
                .map(|(chunk, count)| {
                    let tf = count.tf;
                    if tf <= 0.0 {
                        return None;
                    }
                    let ratio = relative_length(chunk.len, avglen);
                    let whole = tf >= 1.0;
                    let tf = if !whole && words > 0 { 0.05 } else { tf };
                    let value = bm25(term_idf, tf, ratio);
                    let value = if let Some(exact) = literal_idf.filter(|_| count.literal > 0) {
                        // Lower scores rank first. Count the best spelling once per term.
                        value.min(bm25(exact, as_f64(count.literal), ratio))
                    } else {
                        value
                    };
                    Some(Score { value, whole })
                })
                .collect()
        })
        .collect();
    let by_id = entries
        .iter()
        .map(|entry| entry.id.starts_with(&lower) || entry.concept.starts_with(&lower))
        .collect();
    TermMatch {
        scores,
        documents: document_scores(entries, &counts, stem.as_ref()),
        by_id,
    }
}

fn trust_of(doc: &Doc) -> &'static str {
    let verified = doc.metadata.get("verified");
    let entries: Vec<&Value> = match verified {
        Some(Value::Array(items)) => items.iter().collect(),
        Some(value) => vec![value],
        None => Vec::new(),
    };
    let mut machine = false;
    for entry in entries {
        let Some(by) = entry.get("by").and_then(Value::as_str) else {
            continue;
        };
        if by.trim().is_empty() {
            continue;
        }
        if by.starts_with("human:") {
            return "human-reviewed";
        }
        machine = true;
    }
    if machine {
        "machine-verified"
    } else {
        "unverified"
    }
}

fn digits(text: &str, len: usize) -> Option<i64> {
    (text.len() == len && text.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

/// Days from 1970-01-01 to a proleptic Gregorian date.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let of_day = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + of_day - 719_468
}

fn days_in_month(year: i64, month: i64) -> i64 {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The milliseconds since the epoch of `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM[:SS[.sss]]` followed by
/// `Z` or `±HH:MM`. A date alone and a time with no zone read as UTC.
fn iso_millis(text: &str) -> Option<i64> {
    let (date, time) = match text.split_once('T') {
        Some((date, time)) => (date, Some(time)),
        None => (text, None),
    };
    let mut parts = date.split('-');
    let (year, month, day) = (
        digits(parts.next()?, 4)?,
        digits(parts.next()?, 2)?,
        digits(parts.next()?, 2)?,
    );
    if parts.next().is_some()
        || !(1..=12).contains(&month)
        || !(1..=days_in_month(year, month)).contains(&day)
    {
        return None;
    }
    let midnight = days_from_civil(year, month, day) * 86_400_000;
    let Some(time) = time else {
        return Some(midnight);
    };
    let (clock, offset) = match time.find(['+', '-', 'Z']) {
        Some(at) => (time.get(..at)?, time.get(at..)?),
        None => (time, ""),
    };
    let offset_minutes = match offset {
        "" | "Z" => 0,
        zone => {
            let sign = if zone.starts_with('-') { -1 } else { 1 };
            let (hours, minutes) = zone.get(1..)?.split_once(':')?;
            let (hours, minutes) = (digits(hours, 2)?, digits(minutes, 2)?);
            if hours > 23 || minutes > 59 {
                return None;
            }
            sign * (hours * 60 + minutes)
        }
    };
    let mut fields = clock.split(':');
    let hours = digits(fields.next()?, 2)?;
    let minutes = digits(fields.next()?, 2)?;
    let (seconds, millis) = match fields.next() {
        None => (0, 0),
        Some(field) => match field.split_once('.') {
            None => (digits(field, 2)?, 0),
            Some((whole, fraction)) => {
                let kept: String = fraction.chars().take(3).collect();
                let padded = format!("{kept:0<3}");
                (
                    digits(whole, 2)?,
                    digits(&padded, 3).filter(|_| digits(fraction, fraction.len()).is_some())?,
                )
            }
        },
    };
    if fields.next().is_some() || hours > 23 || minutes > 59 || seconds > 59 {
        return None;
    }
    Some(midnight + ((hours * 60 + minutes - offset_minutes) * 60 + seconds) * 1000 + millis)
}

fn is_stale(doc: &Doc, now: i64) -> bool {
    doc.metadata
        .get("stale_after")
        .and_then(Value::as_str)
        .and_then(iso_millis)
        .is_some_and(|at| at <= now)
}

/// The terms to search, and whether they are the query's own words (searched as written,
/// where sections holding more of them rank first).
fn query_terms(words: &[&str]) -> (Vec<String>, bool) {
    let mut raw: Vec<String> = Vec::new();
    for word in words {
        if !raw.iter().any(|seen| seen == word) {
            raw.push((*word).to_string());
        }
    }
    let normalized = normalize_query(words);
    let literal = normalized.is_empty()
        || (normalized.len() == words.len()
            && normalized
                .iter()
                .zip(words)
                .all(|(term, word)| term == word));
    if literal {
        (raw, true)
    } else {
        (normalized, false)
    }
}

struct Ranked<'a> {
    entry: usize,
    match_path: &'static str,
    status: &'a str,
    retired: bool,
    matched: usize,
    score: f64,
}

fn rank(a: &Ranked, b: &Ranked, entries: &[Entry]) -> Ordering {
    let id = |ranked: &Ranked| {
        entries
            .get(ranked.entry)
            .map(|entry| entry.section.id.as_str())
    };
    a.retired
        .cmp(&b.retired)
        .then_with(|| b.matched.cmp(&a.matched))
        .then_with(|| a.score.partial_cmp(&b.score).unwrap_or(Ordering::Equal))
        .then_with(|| id(a).cmp(&id(b)))
}

/// How much a chunk's score is lowered for its two different terms sitting `δ` words apart
/// (Tao & Zhai's `MinDist`, `ln(α + e^-δ)`). `ln α` is subtracted so that a chunk whose terms are
/// far apart is lowered by nothing.
fn proximity(text: &str, terms: &[&[String]]) -> f64 {
    let mut last: Vec<Option<usize>> = vec![None; terms.len()];
    let mut nearest: Option<usize> = None;
    for (at, word) in text.split_whitespace().enumerate() {
        let here: Vec<usize> = terms
            .iter()
            .enumerate()
            .filter(|(_, group)| group.iter().any(|term| word.contains(term.as_str())))
            .map(|(k, _)| k)
            .collect();
        if here.len() >= 2 {
            nearest = Some(0);
        }
        for &k in &here {
            for (other, seen) in last.iter().enumerate() {
                if other != k
                    && let Some(from) = seen
                {
                    let gap = at - from;
                    nearest = Some(nearest.map_or(gap, |best| best.min(gap)));
                }
            }
        }
        for &k in &here {
            if let Some(slot) = last.get_mut(k) {
                *slot = Some(at);
            }
        }
    }
    nearest.map_or(0.0, |gap| {
        (PROXIMITY_ALPHA + (-as_f64(gap)).exp()).ln() - PROXIMITY_ALPHA.ln()
    })
}

/// The lowest score among an entry's chunks that hold a matched term, with the proximity lowering
/// applied to chunks holding at least two.
fn best_chunk(
    entry: &Entry,
    index: usize,
    matches: &[Vec<TermMatch>],
    lowered: &[Vec<String>],
) -> f64 {
    entry
        .chunks
        .iter()
        .enumerate()
        .filter_map(|(chunk, body)| {
            let mut sum = 0.0;
            let mut found = false;
            let mut whole = Vec::new();
            for (group, terms) in matches.iter().zip(lowered) {
                if let Some(score) = group
                    .iter()
                    .filter_map(|term| term.scores.get(index)?.get(chunk)?.as_ref())
                    .min_by(|a, b| a.value.total_cmp(&b.value))
                {
                    sum += score.value;
                    found = true;
                    if score.whole {
                        whole.push(terms.as_slice());
                    }
                }
            }
            if whole.len() >= 2 {
                let in_order = [&body.stems, &entry.file];
                if in_order.into_iter().flatten().any(|counts| counts.ordered) {
                    // Scale with lexical evidence so a common phrase cannot dominate rare words.
                    sum *= 1.1;
                }
                sum -= proximity(&body.text, &whole);
            }
            found.then_some(sum)
        })
        .reduce(f64::min)
        .unwrap_or_default()
}

/// What each entry's document adds to its score: the best term of every group, over the whole
/// document.
fn context(entries: &[Entry], matches: &[Vec<TermMatch>]) -> Vec<f64> {
    documents(entries)
        .enumerate()
        .flat_map(|(at, sections)| {
            let sum: f64 = matches
                .iter()
                .map(|group| {
                    let scores = group.iter().filter_map(|term| term.documents.get(at));
                    scores.copied().fold(0.0, f64::min)
                })
                .sum();
            std::iter::repeat_n(DOCUMENT_WEIGHT * sum, sections.len())
        })
        .collect()
}

fn group_matches(
    entries: &[Entry],
    total: f64,
    avglen: f64,
    groups: &[Vec<String>],
) -> (Vec<Vec<String>>, Vec<Vec<TermMatch>>) {
    let lowered = groups
        .iter()
        .map(|group| group.iter().map(|term| term.to_ascii_lowercase()).collect())
        .collect();
    let matches = map_runs(groups, 1, |groups| {
        groups
            .iter()
            .map(|group| {
                group
                    .iter()
                    .map(|term| term_match(entries, total, avglen, term))
                    .collect()
            })
            .collect()
    });
    (lowered, matches)
}

fn chunk_stats(entries: &[Entry]) -> (f64, f64) {
    let total = as_f64(entries.iter().map(|entry| entry.chunks.len()).sum());
    let avglen = as_f64(
        entries
            .iter()
            .flat_map(|entry| entry.chunks.iter().map(|chunk| chunk.len))
            .sum(),
    ) / total;
    (total, avglen)
}

/// The documents that directly replace each superseded one.
fn replacements(corpus: &Corpus) -> HashMap<String, Vec<String>> {
    let mut found: HashMap<String, Vec<String>> = HashMap::new();
    for (newer, older) in pairs(corpus, false) {
        found.entry(older).or_default().push(newer);
    }
    found
}

/// The sections that match, best first, at most `limit` of them.
pub fn find(corpus: &Corpus, settings: &Settings, query: &str, limit: usize) -> Vec<Hit> {
    let words = query_words(query);
    if words.is_empty() {
        return Vec::new();
    }
    let (terms, literal) = query_terms(&words);
    let korean = has_hangul(query);
    let groups = if korean {
        terms.into_iter().map(|term| vec![term]).collect()
    } else {
        expand::groups(corpus, terms)
    };
    let entries = entries(corpus, (!korean).then_some(&groups));
    if entries.is_empty() {
        return Vec::new();
    }
    let (total, avglen) = chunk_stats(&entries);
    let (lowered, matches) = group_matches(&entries, total, avglen, &groups);

    let superseded_by = replacements(corpus);
    let context = context(&entries, if korean { &[] } else { &matches });
    let score = |index: usize| -> Option<Ranked> {
        let entry = entries.get(index)?;
        let hits = matches
            .iter()
            .filter(|group| {
                group
                    .iter()
                    .any(|term| term.in_text(index) || term.by_id(index))
            })
            .count();
        if hits == 0 {
            return None;
        }
        let id_only = matches.iter().any(|group| {
            group.iter().any(|term| term.by_id(index))
                && !group.iter().any(|term| term.in_text(index))
        });
        let match_path = if hits < groups.len() {
            "or"
        } else if id_only {
            "like"
        } else {
            "and"
        };
        let best = best_chunk(entry, index, &matches, &lowered);
        let best = best + context.get(index).copied().unwrap_or_default();
        let weight = entry
            .doc
            .metadata
            .get("type")
            .and_then(Value::as_str)
            .map(|kind| settings.type_map.get(kind).map_or(kind, String::as_str))
            .and_then(|kind| settings.weights.get(kind))
            .copied()
            .unwrap_or_default();
        let status = status_of(entry.doc);
        Some(Ranked {
            entry: index,
            match_path,
            status,
            retired: status == "deprecated" || superseded_by.contains_key(&entry.doc.id),
            matched: if literal {
                coverage(&matches, index)
            } else {
                0
            },
            score: best - weight,
        })
    };
    let indexes: Vec<usize> = (0..entries.len()).collect();
    let mut ranked = map_runs(&indexes, 64, |run| {
        run.iter().copied().filter_map(score).collect()
    });
    ranked.sort_by(|a, b| rank(a, b, &entries));
    let now = now_millis();
    ranked
        .iter()
        .take(limit)
        .filter_map(|row| {
            let entry = entries.get(row.entry)?;
            Some(Hit {
                id: entry.section.id.clone(),
                concept_id: entry.doc.id.clone(),
                doc_title: entry.doc.title.clone(),
                section_title: entry.section.title.clone(),
                status: row.status.to_string(),
                trust: trust_of(entry.doc),
                stale: is_stale(entry.doc, now),
                match_path: row.match_path,
                superseded_by: superseded_by
                    .get(&entry.doc.id)
                    .cloned()
                    .unwrap_or_default(),
            })
        })
        .collect()
}

fn status_of(doc: &Doc) -> &str {
    doc.metadata
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("stable")
}
