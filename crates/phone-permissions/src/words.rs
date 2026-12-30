//! Texts: how they're cleaned before a person reads them, and how they're compared.

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Characters that end a line or turn the direction of the text around. With them, a permission could read as another one.
fn misleads(one: char) -> bool {
    one.is_control()
        || matches!(
            one,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}'
        )
        || matches!(one, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// A text for the person, with a space for each character that would mislead them. Approvals does the same when it asks at
/// the computer. `None` if there is nothing to read. A cut text says so with its last character.
pub fn readable(text: &str, most: usize) -> Option<String> {
    let mut clean: String = text
        .trim()
        .chars()
        .take(most)
        .map(|one| if misleads(one) { ' ' } else { one })
        .collect();
    if text.trim().chars().nth(most).is_some() {
        clean.push('…');
    }
    (!clean.trim().is_empty()).then_some(clean)
}

/// A module's own sentence, if it's a single line of at most so many characters without anything that misleads. Another one
/// is as if it weren't there.
pub(crate) fn message(text: &str, most: usize) -> Option<&str> {
    let fits = !text.is_empty() && text.trim() == text && text.chars().count() <= most;
    (fits && !text.chars().any(misleads)).then_some(text)
}

/// How a text is compared in a search and in an order: without capitals and accents.
pub fn folded(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    text.nfd()
        .filter(|one| !is_combining_mark(*one))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether there is something in the text that looks like a mail address.
pub(crate) fn has_address(text: &str) -> bool {
    text.match_indices('@').any(|(at, _)| {
        let is_named = text[..at].chars().next_back().is_some_and(|one| {
            one.is_alphanumeric() || matches!(one, '.' | '_' | '%' | '+' | '-' | '"')
        });
        let domain: String = text[at + 1..]
            .chars()
            .take_while(|one| one.is_alphanumeric() || matches!(one, '.' | '-'))
            .collect();
        let ending = domain.trim_end_matches('.').rsplit_once('.');
        is_named && ending.is_some_and(|(_, last)| last.chars().any(char::is_alphabetic))
    })
}
