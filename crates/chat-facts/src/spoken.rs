//! The name of a button that stands in a row of a list. On the screen the row
//! around it says what it acts on, so its own word is short, and the same in
//! every row. A screen reader reads out the button alone: its name says both.
//! It starts with the word on the screen, which is what somebody who speaks to
//! their computer says to press it.

/// A verb with what it acts on: "Remove…" of `work laptop` is "Remove work
/// laptop".
pub fn on(words: &str, thing: &str, language: chat_words::Language) -> String {
    use chat_words::{Of, facts, name, text};
    text(&facts::spoken_on(
        language,
        name(bare(words), Of::Other),
        name(thing, Of::Other),
    ))
}

/// Words no thing can follow in one sentence, such as "Try again" or "Details":
/// "Try again: work laptop".
pub fn about(words: &str, thing: &str, language: chat_words::Language) -> String {
    use chat_words::{Of, facts, name, text};
    text(&facts::spoken_about(
        language,
        name(bare(words), Of::Other),
        name(thing, Of::Other),
    ))
}

/// [`about`] a longer text, by its first words: "Read the notice: The tests
/// passed on Linux…". A text that isn't there leaves the words alone.
pub fn about_text(words: &str, text: &str, language: chat_words::Language) -> String {
    match start(text, FIRST_WORDS) {
        text if text.is_empty() => bare(words).to_owned(),
        text => about(words, &text, language),
    }
}

/// How much of a message or a notice tells it from the others in a name.
const FIRST_WORDS: usize = 80;

/// What stands beside a row's title, as it is said after it. A background
/// command's number is 16 signs, which a screen reader spells one by one: its
/// first four tell the commands of a chat apart as well.
pub fn beside(words: &str) -> &str {
    match words.strip_prefix("bash-") {
        Some(number) if number.len() == 16 && number.bytes().all(|b| b.is_ascii_hexdigit()) => {
            &number[..4]
        }
        _ => words,
    }
}

/// `words` without the dots that say on the screen that a dialog opens.
fn bare(words: &str) -> &str {
    words.trim_end_matches('…').trim_end()
}

/// The start of a longer text, cut after a whole word, for a name that has to
/// stay short: at most about `most` letters, with "…" where it was cut. Line
/// breaks and repeated spaces become one space.
pub fn start(text: &str, most: usize) -> String {
    let mut start = String::new();
    let mut letters = 0;
    for word in text.split_whitespace() {
        let length = word.chars().count();
        if letters + length > most {
            // A first word longer than `most` letters is cut inside.
            if start.is_empty() {
                start.extend(word.chars().take(most));
            }
            start.push('…');
            return start;
        }
        if !start.is_empty() {
            start.push(' ');
        }
        start.push_str(word);
        letters += length + 1;
    }
    start
}

#[cfg(test)]
#[path = "../tests/unit/spoken/tests.rs"]
mod tests;
