//! A plain English term counts the words that share its stem. Paths, identifiers and other scripts
//! keep matching as written.

use std::collections::{HashMap, HashSet};

use rust_stemmers::{Algorithm, Stemmer};

use crate::normalize::is_hangul;

/// The tf of a term found only inside longer words. It counts once however often it occurs, so a
/// whole word outweighs it.
const INSIDE_WORD_TF: f64 = 0.25;

#[derive(Default)]
pub struct Counts {
    pub words: HashMap<String, usize>,
    pub ordered: bool,
}

/// Stems each distinct word once per run.
pub struct Index {
    stemmer: Stemmer,
    wanted: HashMap<String, usize>,
    /// The stems that follow one another in the query.
    pairs: HashSet<(usize, usize)>,
    initials: Vec<u8>,
    compound: Option<String>,
    seen: HashMap<String, Option<String>>,
}

impl Index {
    pub fn for_query(groups: &[Vec<String>]) -> Option<Self> {
        let wanted: HashMap<_, _> = groups
            .iter()
            .enumerate()
            .filter_map(|(i, group)| stem(group.first()?).map(|root| (root, i)))
            .collect();
        if wanted.is_empty() {
            return None;
        }
        let at = |group: &Vec<String>| wanted.get(&stem(group.first()?)?).copied();
        let pairs = groups
            .windows(2)
            .filter_map(|pair| match pair {
                [a, b] => Some((at(a)?, at(b)?)),
                _ => None,
            })
            .collect();
        let initials = wanted.keys().filter_map(|s| s.bytes().next()).collect();
        let compound = (wanted.len() == groups.len() && groups.len() > 1).then(|| {
            groups
                .iter()
                .filter_map(|group| group.first())
                .map(|s| s.to_ascii_lowercase())
                .collect()
        });
        Some(Self {
            compound,
            pairs,
            wanted,
            initials,
            stemmer: Stemmer::create(Algorithm::English),
            seen: HashMap::new(),
        })
    }

    /// Adds `weight` per word of `lowered` to that word's stem.
    pub fn add(&mut self, counts: &mut Counts, lowered: &str, weight: usize) {
        let mut previous = None;
        for word in lowered
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
        {
            let prior = previous.take();
            // Strip trailing Hangul to match English words followed by Korean particles.
            let word = word.trim_end_matches(is_hangul);
            // English suffix removal preserves the initial of an alphabetic word.
            if !word
                .as_bytes()
                .first()
                .is_some_and(|c| self.initials.contains(c))
            {
                continue;
            }
            // An exact compound spans the whole query without gaps between terms.
            if self.compound.as_deref() == Some(word) {
                for root in self.wanted.keys() {
                    *counts.words.entry(root.clone()).or_default() += weight;
                }
                continue;
            }
            if !self.seen.contains_key(word) {
                let root = self.stemmer.stem(word);
                self.seen.insert(
                    word.to_owned(),
                    self.wanted
                        .get_key_value(root.as_ref())
                        .map(|(key, _)| key.clone()),
                );
            }
            if let Some(Some(root)) = self.seen.get(word) {
                previous = self.wanted.get(root).copied();
                if weight == 1
                    && prior
                        .zip(previous)
                        .is_some_and(|pair| self.pairs.contains(&pair))
                {
                    counts.ordered = true;
                }
                if let Some(count) = counts.words.get_mut(root) {
                    *count += weight;
                } else {
                    counts.words.insert(root.clone(), weight);
                }
            }
        }
    }
}

/// The stem of a term that is one English word; `None` for anything matched as written,
/// `camelCase` identifiers included.
pub fn stem(term: &str) -> Option<String> {
    let camel = term
        .as_bytes()
        .windows(2)
        .any(|pair| matches!(pair, [a, b] if a.is_ascii_lowercase() && b.is_ascii_uppercase()));
    (!camel && !term.is_empty() && term.bytes().all(|byte| byte.is_ascii_alphabetic())).then(|| {
        Stemmer::create(Algorithm::English)
            .stem(&term.to_ascii_lowercase())
            .into_owned()
    })
}

/// A term's tf from its stem's word count, falling back to its presence inside a word.
pub fn tf(words: usize, substrings: usize) -> f64 {
    if words > 0 {
        f64::from(u32::try_from(words).unwrap_or(u32::MAX))
    } else if substrings > 0 {
        INSIDE_WORD_TF
    } else {
        0.0
    }
}
