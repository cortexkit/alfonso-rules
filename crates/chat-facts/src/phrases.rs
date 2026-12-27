//! Small rules for words in a sentence, for every page and app: how several
//! names read one after the other, a capital first letter, and several short
//! texts read out as sentences.

/// `names` as a sentence lists them: "A", "A and B", "A, B and C". Nothing
/// when there are none.
pub fn and_list<T: AsRef<str>>(names: &[T], language: chat_words::Language) -> String {
    let names = chat_words::Filling::names(
        language,
        names.iter().map(AsRef::as_ref),
        chat_words::Of::Other,
    );
    listed(names, language)
}

/// The same as a choice: "A", "A or B", "A, B or C".
pub fn or_list<T: AsRef<str>>(names: &[T], language: chat_words::Language) -> String {
    let names = chat_words::Filling::alternatives(
        language,
        names.iter().map(AsRef::as_ref),
        chat_words::Of::Other,
    );
    listed(names, language)
}

fn listed(names: Option<chat_words::Filling>, language: chat_words::Language) -> String {
    let Some(names) = names else {
        return String::new();
    };
    chat_words::text(&chat_words::Sentence {
        language,
        pieces: names.pieces().to_vec(),
    })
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
