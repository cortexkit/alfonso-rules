//! What a card or records reply says.

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::Answer;

/// The body of an answer, out of its `{"result": ...}` if it stands in one.
pub(crate) fn body(bytes: &[u8]) -> Option<&RawValue> {
    // A null in the envelope is an answer, too: there is no such thing. An optional member would lose it.
    #[derive(Deserialize)]
    struct Envelope<'a> {
        #[serde(borrow)]
        result: &'a RawValue,
    }
    let whole: &RawValue = serde_json::from_slice(bytes).ok()?;
    if whole.get().starts_with('{')
        && let Ok(Envelope { result }) = serde_json::from_str(whole.get())
    {
        return Some(result);
    }
    Some(whole)
}

/// Reads a JSON object. A derived reader would also take an array and fill the fields by their position.
pub(crate) fn object<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Option<T> {
    if !raw.get().starts_with('{') {
        return None;
    }
    serde_json::from_str(raw.get()).ok()
}

impl Answer {
    /// The code of a refusal, whichever way the service has put it: in place of an answer, or as `ok: false` in one.
    pub fn refusal_in_the_body(raw: &RawValue) -> Option<String> {
        #[derive(Deserialize)]
        struct Said {
            ok: Option<bool>,
            code: Option<String>,
        }
        let said: Said = object(raw)?;
        (said.ok == Some(false)).then(|| said.code.unwrap_or_default())
    }
}
