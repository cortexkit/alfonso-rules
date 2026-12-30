//! What a computer says about a request.

use crate::reading::{Notes, Reader};
use crate::texts::body;

/// What a computer says that became of a request.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Word {
    /// It's done.
    Applied,
    /// It was refused, with this code.
    Refused(String),
    /// It never arrived. The computer writes every request down as soon as it comes, so this is sure.
    NeverHeardOf,
    /// It's still being done, or the answer can't be read.
    NotSaid,
}

/// Whether the answer to a request says that it's done. **"Installed" is only said after this or [`Word::Applied`].**
pub(crate) fn applied(answer: &[u8]) -> bool {
    let notes = Notes::default();
    let known = ["state", "generation", "pin_digest"];
    let Some(mut answer) =
        body(answer).and_then(|raw| Reader::of(raw, String::new(), &known, &notes))
    else {
        return false;
    };
    answer.need::<String>("state").as_deref() == Some("applied")
}

/// Reads the answer to the question what became of a request.
pub(crate) fn word_of(answer: &[u8]) -> Word {
    let notes = Notes::default();
    let known = ["state", "generation", "code"];
    let Some(mut answer) =
        body(answer).and_then(|raw| Reader::of(raw, String::new(), &known, &notes))
    else {
        return Word::NotSaid;
    };
    let state: Option<String> = answer.need("state");
    match state.as_deref() {
        Some("applied") => Word::Applied,
        Some("refused") => answer.need("code").map_or(Word::NotSaid, Word::Refused),
        Some("unknown") => Word::NeverHeardOf,
        _ => Word::NotSaid,
    }
}
