//! The inputs a run's transcript shows on their own: the system's
//! instructions and a module's prompt. Such an input can run to pages, so
//! its row lays out only its opening, the same bound for every one of
//! them, and offers the whole message in the Step reader.

use std::sync::Arc;

use crate::transcript::{Message, Part};

use super::items::{Prompt, PromptFrom};

/// The most lines of an input's text that its row shows.
const LINES: usize = 3;
/// The most characters of an input's text that its row shows.
const CHARS: usize = 280;

/// The opening of `whole` that a row shows: at most its first [`LINES`]
/// lines and [`CHARS`] characters, cut inside a line longer than that,
/// and whether `whole` goes on past it.
fn excerpt(whole: &str) -> (&str, bool) {
    let mut end = whole.len();
    let mut lines = 1;
    for (count, (at, c)) in whole.char_indices().enumerate() {
        if count == CHARS {
            end = at;
            break;
        }
        if c == '\n' {
            if lines == LINES {
                end = at;
                break;
            }
            lines += 1;
        }
    }
    let shown = whole[..end].trim_end();
    (shown, !whole[end..].trim().is_empty())
}

/// `message` as one entry from `from`, sent at `time`: every text part in
/// order, exactly as written, with one line break between parts, of which
/// the entry shows the opening. Copying the entry copies all of it. The
/// entry takes its id from the first part with words; `None` for a
/// message with no words in any part.
pub fn prompt(message: &Message, from: PromptFrom, time: String) -> Option<Prompt> {
    let mut first = None;
    let mut texts = Vec::new();
    for (n, part) in message.parts.iter().enumerate() {
        if let Part::Text(text) = part {
            if first.is_none() && !text.trim().is_empty() {
                first = Some(n);
            }
            texts.push(text.as_str());
        }
    }
    let first = first?;
    let whole = texts.join("\n");
    let (shown, more) = excerpt(&whole);
    Some(Prompt {
        id: format!("{}:{first}", message.message_id),
        message: message.message_id.clone(),
        from,
        time,
        excerpt: shown.to_owned(),
        more,
        whole: Arc::from(whole),
    })
}

#[cfg(test)]
#[path = "../../tests/unit/rows/excerpt/tests.rs"]
mod tests;
