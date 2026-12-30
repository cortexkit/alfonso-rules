//! The requests that this crate makes, ready for the wire.

use serde_json::{Map, Value, json};

use crate::events::{Request, RequestId};
use crate::files::{Part, text_with_paths};
use crate::names::{Address, Door, MessageId, Mode, To};

/// How many bytes a request may have until the computer says otherwise.
pub fn default_request_bytes(operation: &str) -> usize {
    match operation {
        ENQUEUE | RETRY_UNSENT => 1024 * 1024,
        _ => LEGACY_REQUEST_BYTES,
    }
}

/// The request by which a message enters the computer's chat queue.
pub const ENQUEUE: &str = "session.enqueue_user_message";
/// Atomically replaces a terminal account-limit refusal with a held message. The request names only the chat and the two
/// message ids. The computer finds the original's text and files itself.
pub const RETRY_UNSENT: &str = "session.retry_unsent";
/// What an older computer takes for any operation.
pub const LEGACY_REQUEST_BYTES: usize = 64 * 1024;

/// The exact normalized model selection reported by the chat's current watch. It only decides on this device whether a
/// retry may leave, and is never sent with it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetryModel {
    /// The provider's id.
    pub provider: String,
    /// The model's id.
    pub model: String,
    /// The selected variant, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    /// The selected service tier, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<String>,
}

/// The size of a refused request and the limit it exceeded, in JSON bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RequestTooLong {
    /// What the body took, including its envelope.
    pub bytes: usize,
    /// What the computer takes.
    #[serde(rename = "maxBytes")]
    pub max_bytes: usize,
}

impl RequestTooLong {
    /// Other invalid requests say nothing about the limit.
    pub fn from_refusal(code: &str, detail: &Map<String, Value>) -> Option<Self> {
        if code != "invalid_request" || detail.get("reason")?.as_str()? != "request_too_large" {
            return None;
        }
        let bytes = usize::try_from(detail.get("bytes")?.as_u64()?).ok()?;
        let max_bytes = usize::try_from(detail.get("maxBytes")?.as_u64()?).ok()?;
        (bytes > max_bytes && max_bytes > 0).then_some(Self { bytes, max_bytes })
    }

    /// Hands a measured length back to the outbox in the same form as a computer's refusal.
    pub fn outcome(self) -> crate::Outcome {
        crate::Outcome::Refused {
            code: "invalid_request".into(),
            detail: Some(json!({"reason": "request_too_large", "bytes": self.bytes, "maxBytes": self.max_bytes}).to_string()),
        }
    }
}

/// The byte length of the compact JSON envelope sent to the computer.
pub fn request_body_bytes(operation: &str, params_bytes: usize) -> usize {
    // These operation names contain no bytes that JSON escapes.
    r#"{"method":"","params":}"#.len() + operation.len() + params_bytes
}

/// Bytes added by a string's contents in JSON, not including its surrounding quotes.
pub fn json_text_bytes(text: &str) -> usize {
    text.bytes()
        .map(|one| match one {
            b'"' | b'\\' | b'\n' | b'\r' | b'\t' | 8 | 12 => 2,
            0..=31 => 6,
            _ => 1,
        })
        .sum()
}

/// The body size of a plain message. File ids and paths are counted once they are known at send time.
pub fn message_body_bytes(
    id: &MessageId,
    harness: &str,
    session: &str,
    mode: Option<Mode>,
    text_bytes: usize,
) -> usize {
    let mut params = chat_params(id, harness, session, mode);
    params.insert("text".into(), "".into());
    request_body_bytes(ENQUEUE, Value::Object(params).to_string().len()) + text_bytes
}

/// The operation for a door, as service and operation.
pub(crate) fn operation(door: &Door) -> (&'static str, &'static str) {
    match door {
        Door::Chat(_) => ("occipital", ENQUEUE),
        Door::Room(_) => ("prefrontal", "rooms.post"),
    }
}

fn chat_params(
    id: &MessageId,
    harness: &str,
    session: &str,
    mode: Option<Mode>,
) -> Map<String, Value> {
    let mut params = Map::new();
    params.insert("clientMessageId".into(), id.as_str().into());
    params.insert("harness".into(), harness.into());
    params.insert("session".into(), session.into());
    if let Some(mode) = mode {
        let word = match mode {
            Mode::Steer => "steer",
            Mode::Queue => "queue",
        };
        params.insert("mode".into(), word.into());
    }
    params
}

/// Asks for a message that waits in this chat. The computer answers a repeat as it has answered the first one.
pub(crate) fn take_back(number: RequestId, chat: &Address, id: &MessageId) -> Request {
    let params = json!({
        "harness": chat.harness,
        "session": chat.session,
        "ids": [id.as_str()],
    });
    Request {
        number,
        computer: chat.computer.clone(),
        door: Door::Chat(chat.clone()),
        service: "occipital",
        operation: "session.chat_take_back",
        params: params.to_string(),
        first_try: None,
    }
}

/// The parameters of [`RETRY_UNSENT`]. The same ids always make the same bytes.
pub(crate) fn retry_unsent(chat: &Address, previous_id: &MessageId, new_id: &MessageId) -> String {
    json!({
        "harness": chat.harness,
        "session": chat.session,
        "previousClientMessageId": previous_id.as_str(),
        "clientMessageId": new_id.as_str(),
    })
    .to_string()
}

/// A repeat keeps the client message id and contents, even when its age is newer.
pub(crate) fn request(
    number: RequestId,
    door: &Door,
    id: &MessageId,
    live: &crate::message::Live,
    age: Option<crate::Millis>,
) -> Request {
    let (to, text, parts) = (&live.to, &live.text, &live.files.given);
    let mut params = match door {
        Door::Chat(chat) => {
            let mode = match to {
                To::Fonso { mode, .. } | To::Chat { mode, .. } => *mode,
                _ => None,
            };
            let mut params = chat_params(id, &chat.harness, &chat.session, mode);
            if let Some(age) = age {
                params.insert("ageMs".into(), age.into());
            }
            params
        }
        Door::Room(room) => {
            let mut params = Map::new();
            let mut put = |name: &str, value: Value| params.insert(name.to_owned(), value);
            put("sendId", id.as_str().into());
            put("roomId", room.room.as_str().into());
            if let To::Room {
                urgent, answers, ..
            } = to
            {
                if *urgent {
                    put("urgent", true.into());
                }
                if let Some(seq) = answers {
                    put("replyToSeq", (*seq).into());
                }
            }
            params
        }
    };
    params.insert("text".into(), text_with_paths(text, parts).into());
    let attachments: Vec<Value> = parts
        .iter()
        .filter_map(|part| match part {
            Part::Attachment { id, name, mime } => Some(json!({
                "type": "file",
                "attachment_id": id,
                "filename": name,
                "mime": mime,
            })),
            Part::Path(_) => None,
        })
        .collect();
    if !attachments.is_empty() {
        params.insert("parts".into(), attachments.into());
    }
    let (service, operation) = operation(door);
    Request {
        number,
        computer: door.computer().clone(),
        door: door.clone(),
        service,
        operation,
        params: Value::Object(params).to_string(),
        first_try: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_draft_size_counts_the_same_escapes_and_envelope_as_a_plain_request() {
        let id = MessageId::new("abcdef0123456789");
        let text = "A\"B\\C\nD\rE\tF\u{8}\u{c}\0\u{1f}ä🚲";
        let params = json!({
            "harness": "my\\harness", "session": "my\"session", "mode": "steer",
            "clientMessageId": id.as_str(), "text": text,
        });
        let actual =
            json!({"method": "session.enqueue_user_message", "params": params}).to_string();
        assert_eq!(
            message_body_bytes(
                &id,
                "my\\harness",
                "my\"session",
                Some(Mode::Steer),
                json_text_bytes(text)
            ),
            actual.len()
        );
        assert_eq!(
            request_body_bytes(ENQUEUE, params.to_string().len()),
            actual.len()
        );
    }
}
