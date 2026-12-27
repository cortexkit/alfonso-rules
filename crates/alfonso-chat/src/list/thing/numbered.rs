//! The number that a Fonso writes in front of its words.
//!
//! Magic Context numbers what a model sees ("§12§ "), and the model puts such a
//! number in front of what it writes. The programs that run a chat take it out of
//! a reply they store. Words that are still being written, and those of a reply
//! that was stopped, can come with it.

/// `text` without the number at its start and the spaces after it. Nothing while
/// the start may still become one, so that no part of a number shows.
pub(super) fn without_number(text: &str) -> &str {
    let Some(rest) = text.trim_start().strip_prefix('§') else {
        return text;
    };
    let after = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    if after.is_empty() {
        return "";
    }
    match after.strip_prefix('§') {
        Some(words) if after.len() < rest.len() => words.trim_start(),
        _ => text,
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/list/thing/numbered/tests.rs"]
mod tests;
