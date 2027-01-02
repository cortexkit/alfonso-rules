//! What both readers share.

use serde_json::Value;
use service_answers::answer;

/// The object that an answer holds, also inside of a `result`. `None` for a refusal and for everything else.
pub(crate) fn object(bytes: &[u8]) -> Option<Value> {
    let value: Value = answer::plain(answer::body(bytes).ok()?).ok()?;
    (value.is_object() && value.get("error").is_none()).then_some(value)
}

/// The code of a refusal. The vault has it inside of its `result`, and the body of a refused call is only its code and a message. Taken for an
/// answer, such a body would say that the change has happened.
pub(crate) fn refusal(bytes: &[u8]) -> Option<String> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    if let (Some(code), Some(_)) = (text(&value, "code"), text(&value, "message")) {
        return Some(code.to_owned());
    }
    let error = value
        .get("error")
        .or_else(|| value.get("result")?.get("error"))?;
    let code = error.get("code").unwrap_or(error);
    Some(code.as_str().unwrap_or_default().to_owned())
}

/// The code in the body of a call that was refused. Empty if there's none that can be read.
pub(crate) fn refusal_code(body: &[u8]) -> String {
    refusal(body)
        .or_else(|| {
            let value: Value = serde_json::from_slice(body).ok()?;
            Some(text(&value, "code")?.to_owned())
        })
        .unwrap_or_default()
}

/// A member that has to be there and hold something.
pub(crate) fn text<'a>(of: &'a Value, member: &str) -> Option<&'a str> {
    of.get(member)?
        .as_str()
        .filter(|text| !text.trim().is_empty())
}

/// A member that can be missing: `Some(None)` then, and `None` if it's there and can't be read.
pub(crate) fn maybe<'a>(of: &'a Value, member: &str) -> Option<Option<&'a str>> {
    match of.get(member) {
        None | Some(Value::Null) => Some(None),
        Some(value) => value.as_str().map(Some),
    }
}

/// A member that is `false` when it's missing.
pub(crate) fn flag(of: &Value, member: &str) -> Option<bool> {
    match of.get(member) {
        None | Some(Value::Null) => Some(false),
        Some(value) => value.as_bool(),
    }
}

/// A list of texts, none of them empty. `None` if it isn't one.
pub(crate) fn texts(of: &Value, member: &str) -> Option<Vec<String>> {
    let all = of.get(member)?.as_array()?;
    all.iter()
        .map(|one| one.as_str().filter(|text| !text.trim().is_empty()))
        .map(|one| one.map(str::to_owned))
        .collect()
}
