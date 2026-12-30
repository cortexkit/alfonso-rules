use std::collections::HashMap;

use crate::MAX_TERM_CHARS;

// Every pair of words has at least one separator in a term.
const MAX_TERM_WORDS: usize = MAX_TERM_CHARS.div_ceil(2);
const BARRIER: usize = 0;

#[derive(Default)]
pub(crate) struct Index {
    ids: HashMap<String, usize>,
    sequence: Vec<usize>,
    starts: Vec<usize>,
}

impl Index {
    pub(crate) fn word(&mut self, word: &str) {
        let next = self.ids.len() + 1;
        let id = *self.ids.entry(word.to_lowercase()).or_insert(next);
        self.starts.push(self.sequence.len());
        self.sequence.push(id);
    }

    pub(crate) fn barrier(&mut self) {
        if self.sequence.last().is_some_and(|&id| id != BARRIER) {
            self.sequence.push(BARRIER);
        }
    }

    pub(crate) fn finish(&mut self) {
        // Sort word starts by what follows them so even a common first word
        // doesn't require searching the fragments again for each phrase.
        let sequence = &self.sequence;
        self.starts
            .sort_unstable_by(|&a, &b| prefix(sequence, a).cmp(prefix(sequence, b)));
    }

    pub(crate) fn first_seen(&self, word: &str) -> Option<usize> {
        self.ids.get(word).copied()
    }

    pub(crate) fn contains(&self, phrase: &str) -> bool {
        if !phrase.chars().any(char::is_whitespace) {
            return self.ids.contains_key(phrase);
        }
        let Some(ids): Option<Vec<_>> = phrase
            .split_whitespace()
            .map(|word| self.first_seen(word))
            .collect()
        else {
            return false;
        };
        self.starts
            .binary_search_by(|&at| {
                let words = prefix(&self.sequence, at);
                words.get(..ids.len()).unwrap_or(words).cmp(&ids)
            })
            .is_ok()
    }
}

fn prefix(sequence: &[usize], start: usize) -> &[usize] {
    let end = (start + MAX_TERM_WORDS).min(sequence.len());
    sequence.get(start..end).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::Index;

    #[test]
    fn indexes_distinct_phrases_with_the_same_first_word_without_crossing_a_barrier() {
        let mut index = Index::default();
        for word in ["Green", "Room", "Green", "Team"] {
            index.word(word);
        }
        index.barrier();
        for word in ["Green", "Room", "Team"] {
            index.word(word);
        }
        index.finish();

        assert!(index.contains("green room team"));
        assert!(index.contains("green team"));
        assert!(index.contains("team"));
        assert!(!index.contains("green team green"));
        assert!(!index.contains("green green"));
        assert!(!index.contains("team room"));
    }
}
