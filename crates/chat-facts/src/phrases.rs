//! Small rules for words in a sentence, for every page and app: how several
//! names read one after the other, a capital first letter, and several short
//! texts read out as sentences.

/// `names` as a sentence lists them: "A", "A and B", "A, B and C". Nothing
/// when there are none.
pub fn and_list<T: AsRef<str>>(names: &[T]) -> String {
    listed(names, "and")
}

/// The same as a choice: "A", "A or B", "A, B or C".
pub fn or_list<T: AsRef<str>>(names: &[T]) -> String {
    listed(names, "or")
}

fn listed<T: AsRef<str>>(names: &[T], last_joined_by: &str) -> String {
    let mut said = String::new();
    for (at, name) in names.iter().enumerate() {
        if at > 0 && at + 1 == names.len() {
            said.push(' ');
            said.push_str(last_joined_by);
            said.push(' ');
        } else if at > 0 {
            said.push_str(", ");
        }
        said.push_str(name.as_ref());
    }
    said
}

/// `words` with its first letter a capital, to start a sentence or a title.
/// The other letters stay as they are.
pub fn capitalized(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// A reason given as a fragment, such as "this Fonso is paused", as a sentence of
/// its own: with a capital and a full stop.
pub fn sentence(reason: &str) -> String {
    let mut words = capitalized(reason.trim());
    if !words.is_empty() && !words.ends_with(['.', '!', '?', '\u{2026}']) {
        words.push('.');
    }
    words
}

/// Several short texts of a row, read out one after the other.
pub trait Sentences {
    /// The texts as sentences: "Weekly digest. Lists what was done. 3 Fonsos".
    /// One that ends with a stop of its own gets no second one, which some
    /// screen readers say aloud.
    fn sentences(&self) -> String;
}

impl<T: AsRef<str>> Sentences for [T] {
    fn sentences(&self) -> String {
        let mut said = String::new();
        for words in self.iter().map(AsRef::as_ref).filter(|w| !w.is_empty()) {
            if !said.is_empty() {
                let stopped = said.ends_with(['.', '!', '?', '\u{2026}', ':']);
                said.push_str(if stopped { " " } else { ". " });
            }
            said.push_str(words);
        }
        said
    }
}

#[cfg(test)]
#[path = "../tests/unit/phrases/tests.rs"]
mod tests;
