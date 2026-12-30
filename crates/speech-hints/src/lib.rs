//! Rank spelling hints for one recording without sending its visible text.

#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod index;
mod words;

use std::{collections::HashSet, fmt};

use index::Index;
use sentences::Language;
use serde::{Deserialize, Serialize};
use serde_json::Number;

const MAX_TERM_CHARS: usize = 256;
const MAX_VISIBLE_BYTES: usize = 32 * 1024;
const MAX_PUBLIC_NAMES: usize = 10;
const PUBLIC_NAMES: [(&str, &str); 5] = [
    ("fonso", "Fonso"),
    ("fonsos", "Fonsos"),
    ("alfonso", "Alfonso"),
    ("cortexkit", "CortexKit"),
    ("claude", "Claude"),
];

/// A spelling and its weight in a serialized recognition hint.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Term {
    /// The spelling as supplied by the service, or the canonical public name.
    pub text: String,
    /// A JSON number in the inclusive range 0 to 1.
    pub weight: Number,
}

impl fmt::Debug for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Term")
            .field("weight", &self.weight)
            .finish_non_exhaustive()
    }
}

/// An in-memory word index for one recording. It is not serializable.
///
/// ```compile_fail
/// use sentences::Language;
/// use speech_hints::Context;
///
/// let context = Context::new(Language::English, ["Visible question"]);
/// let _ = serde_json::to_value(context);
/// ```
pub struct Context {
    index: Index,
}

impl fmt::Debug for Context {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Context").finish_non_exhaustive()
    }
}

impl Context {
    /// Index visible fragments, such as a question and its options, in display order.
    /// Do not pass answers, drafts or transcripts. Matching uses the same Unicode
    /// lowercase rules in every language, including Turkish.
    pub fn new<'a>(_language: Language, visible: impl IntoIterator<Item = &'a str>) -> Self {
        let mut index = Index::default();
        let mut remaining = MAX_VISIBLE_BYTES;
        let mut fragments = visible.into_iter();
        while remaining != 0 {
            let Some(fragment) = fragments.next() else {
                break;
            };
            let complete = fragment.len() <= remaining;
            let end = fragment.floor_char_boundary(remaining);
            if let Some(prefix) = fragment.get(..end) {
                words::scan(prefix, complete, &mut index);
                index.barrier();
            }
            if !complete {
                break;
            }
            remaining -= end;
        }
        index.finish();
        Self { index }
    }

    /// Return matched terms first, then public names, then the remaining valid
    /// terms. Keep the first spelling and weight of each supplied term.
    pub fn rank(&self, terms: &[Term]) -> Vec<Term> {
        let mut seen = HashSet::new();
        let mut ranked = Vec::new();
        let mut unmatched = Vec::new();
        for term in terms {
            if !term.valid() {
                continue;
            }
            let key = term.text.trim().to_lowercase();
            if !seen.insert(key.clone()) {
                continue;
            }
            let group = if self.index.contains(&key) {
                &mut ranked
            } else {
                &mut unmatched
            };
            group.push(term.clone());
        }

        let mut names: Vec<_> = PUBLIC_NAMES
            .into_iter()
            .filter(|(lowercase, _)| !seen.contains(*lowercase))
            .filter_map(|(lowercase, name)| Some((self.index.first_seen(lowercase)?, name)))
            .collect();
        names.sort_unstable_by_key(|&(first, _)| first);
        ranked.extend(
            names
                .into_iter()
                .take(MAX_PUBLIC_NAMES)
                .map(|(_, name)| Term {
                    text: name.to_owned(),
                    // JSON can always represent 1.0; the fallback is the same weight.
                    weight: Number::from_f64(1.0).unwrap_or_else(|| Number::from(1)),
                }),
        );
        ranked.extend(unmatched);
        ranked
    }
}

impl Term {
    fn valid(&self) -> bool {
        self.text.chars().take(MAX_TERM_CHARS + 1).count() <= MAX_TERM_CHARS
            && !self.text.trim().is_empty()
            && self
                .weight
                .as_f64()
                .is_some_and(|weight| (0.0..=1.0).contains(&weight))
    }
}

/// Build a recording context and rank the supplied terms in one call.
pub fn rank<'a>(
    language: Language,
    visible: impl IntoIterator<Item = &'a str>,
    terms: &[Term],
) -> Vec<Term> {
    Context::new(language, visible).rank(terms)
}
