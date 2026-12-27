//! A web search resumed after the person approved its spending. The search
//! that waited on the spending card ended refused, and the call that ran it
//! afterwards was given only the resume's id (`{"resume_id": …}`), never the
//! query. The query is named only by the resumed call's own record, as its
//! provider stored it, and the shared chat library words it from the
//! search view's `summary` as it words every other search.
//!
//! Nothing here borrows the earlier call's input or words, or reads the
//! call's output: a resumed search the app holds no stored record of says
//! "Web search".

use occipital_lang::chat::call_words;
use serde_json::{Map, Value};

/// The tool a resumed search is a call of.
pub const TOOL: &str = "web_search";

/// Whether a call's input asks only to resume a search: it holds the
/// resume's id, a string, and nothing else. The row of such a call has no
/// query to show from its input.
pub fn resumes_only(input: &Map<String, Value>) -> bool {
    input.len() == 1 && input.get("resume_id").is_some_and(Value::is_string)
}

/// Whether `pin` names a web search's view: `tp1:web_search:<digest>:<revision>`,
/// or `tp2:…` where the tool names a version of its own.
/// A record served under another tool's view is not a search's record.
fn web_search_pin(pin: &str) -> bool {
    let mut parts = pin.split(':');
    let (Some("tp1" | "tp2"), Some(TOOL), Some(digest), Some(revision), None) = (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) else {
        return false;
    };
    !digest.is_empty()
        && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
        && !revision.is_empty()
        && revision.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether the call pinned to `pin` with `input`, of which the chat cut
/// the fields `truncated`, is a resumed web search whose stored record may
/// name its query: its pin names a web search's view, and its whole input
/// asks only to resume.
pub fn is_resumed(pin: &str, input: &Map<String, Value>, truncated: &[String]) -> bool {
    web_search_pin(pin) && truncated.is_empty() && resumes_only(input)
}

/// The query a resumed search's stored facts name, in the shared chat
/// library's words ([`call_words`]): from the view's `summary`, and the
/// call's final `record`, or its `start` record while no final record is
/// held. A final record always stands over a start, even when it names no
/// query or is not an object: the start's words are not used then. `None`
/// when no words remain, and the call is then called "Web search".
pub fn stored_query(
    summary: Option<&Value>,
    record: Option<&Value>,
    start: Option<&Value>,
) -> Option<String> {
    let start = if record.is_some() { None } else { start };
    call_words(TOOL, summary, record, start)
        .what
        .filter(|what| !what.trim().is_empty())
}

#[cfg(test)]
#[path = "../tests/unit/resumed/tests.rs"]
mod tests;
