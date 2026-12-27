//! A call's words in a stretch's line, as the shared chat library words
//! them from the view's `summary`. A provider whose view serves a summary
//! names the facts (what kind of work, the verb, the nouns, which record
//! field names the thing acted on); the library words the call from them
//! and the call's record, or its start record while it has none, the same
//! way for every app. A call whose view serves no summary is worded by the
//! app's own table instead.

use chat_words::{KnownSummary, Language};
use occipital_lang::chat::call_words;
pub use occipital_lang::chat::{Words, WorkKind};

use crate::transcript::CallFacts;

/// A service's four original words identify the meaning without relying on a translation.
pub fn known(words: &Words) -> Option<KnownSummary> {
    KnownSummary::find(
        &words.verb,
        &words.now,
        words.one.as_deref().unwrap_or_default(),
        words.many.as_deref().unwrap_or_default(),
    )
}

/// The legacy wording for a served summary that the app doesn't recognize.
/// It stays in the service's English rather than mixing it with translated pieces.
pub fn unknown_phrase(
    verb: &str,
    nouns: Option<(&str, &str)>,
    count: usize,
    language: Language,
) -> String {
    let _ = language;
    match nouns {
        Some((one, many)) => format!("{verb} {count} {}", if count == 1 { one } else { many }),
        None if count > 1 => format!("{verb} {count} times"),
        None => verb.to_owned(),
    }
}

/// The library's words for the call of `tool` keyed `key`, whose runner
/// named the view `pin`, from what `facts` holds: `None` while no summary
/// of that view is held. A held summary always words the call, even when
/// none of its cases holds yet for want of a record: the library then says
/// "Used" and the tool's name, and the words change once the record lands.
pub fn words(tool: &str, key: &str, pin: &str, facts: &dyn CallFacts) -> Option<Words> {
    let summary = facts.summary(pin)?;
    Some(call_words(
        tool,
        Some(summary),
        facts.record(key),
        facts.start(key),
    ))
}
