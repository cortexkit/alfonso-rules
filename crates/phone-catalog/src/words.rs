//! Texts: which ones may stand on the screen, and how they're compared.

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::limits;

/// Characters that end a line or turn the direction of the text around. With them, one package could look like another.
fn misleads(one: char) -> bool {
    one.is_control()
        || matches!(
            one,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}'
        )
        || matches!(one, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// A text for the person, with a space for each character that would mislead them. `None` if there is nothing to read. A cut
/// text says so with its last character.
pub(crate) fn readable(text: &str, most: usize) -> Option<String> {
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

/// Whether this can be the name or the version of a package. It has to be shown exactly as it is, so one that would mislead
/// is none.
pub(crate) fn is_exact(text: &str) -> bool {
    !text.trim().is_empty() && text.len() <= limits::ID && !text.chars().any(misleads)
}

/// Whether a title follows the registry's rules. Another one is as if it weren't there, and the package has its name.
pub(crate) fn is_title(text: &str) -> bool {
    (1..=limits::TITLE).contains(&text.len()) && text.trim() == text && !text.chars().any(misleads)
}

/// How a text is compared in a search: without capitals and accents.
pub(crate) fn folded(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    text.nfd()
        .filter(|one| !is_combining_mark(*one))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether it's an id of so many small hexadecimal digits.
pub(crate) fn is_hex(text: &str, length: usize) -> bool {
    text.len() == length && (text.bytes()).all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
