//! A call's words in a stretch's line, as the shared chat library words
//! them from the view's `summary`. A provider whose view serves a summary
//! names the facts (what kind of work, the verb, the nouns, which record
//! field names the thing acted on); the library words the call from them
//! and the call's record, or its start record while it has none, the same
//! way for every app. A call whose view serves no summary is worded by the
//! app's own table instead.

use occipital_lang::chat::call_words;
pub use occipital_lang::chat::{Words, WorkKind};

use crate::transcript::CallFacts;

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
