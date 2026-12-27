//! Decode a part in place. Even a part that draws nothing still occupies
//! its original position during handover from a live reply.

use super::{HostNote, Part, SayMessage, ToolFile, page_video};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

impl<'de> Deserialize<'de> for Part {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Self::of(&Value::deserialize(d)?))
    }
}

impl Part {
    pub(super) fn of(value: &Value) -> Self {
        let text = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_string);
        match value.get("type").and_then(Value::as_str) {
            Some("text")
                if value.get("closingRemoved") == Some(&Value::Bool(true))
                    && value.get("text").and_then(Value::as_str) == Some("") =>
            {
                Part::ClosingOnly
            }
            Some("text") => Part::Text(text("text").unwrap_or_default()),
            Some("reasoning") => Part::Reasoning {
                text: text("text").unwrap_or_default(),
                part_key: text("partKey"),
            },
            Some("injected") => {
                let host = value.get("host").and_then(Value::as_bool) == Some(true);
                // Older runners and ordinary notices carry no host code.
                // A code only identifies host text when the host also marks it as such.
                let host_code = if host { text("hostCode") } else { None };
                match host_code.as_deref().and_then(HostNote::of) {
                    Some(note) => Part::HostNote(note),
                    None => Part::Injected {
                        text: text("text").unwrap_or_default(),
                        host_code,
                    },
                }
            }
            Some("unreadable") => Part::Unreadable,
            // A message part this app can't read still marks its place,
            // since the agent said something there.
            Some("message") => {
                SayMessage::of(value).map_or(Part::Unreadable, |said| Part::Message(Box::new(said)))
            }
            Some("tool") => Part::Tool {
                tool: text("tool").unwrap_or_default(),
                arguments: value.get("arguments").and_then(|args| match args {
                    Value::String(text) => Some(text.clone()),
                    Value::Object(_) => Some(args.to_string()),
                    _ => None,
                }),
                content: text("content"),
                media: value
                    .get("media")
                    .and_then(Value::as_array)
                    .map(|files| files.iter().filter_map(ToolFile::of).collect())
                    .unwrap_or_default(),
                arguments_truncated: value
                    .get("argumentsTruncated")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                output_bytes: value.get("outputBytes").and_then(Value::as_u64),
                status: text("status").map(Into::into),
                is_error: value.get("isError").and_then(Value::as_bool),
                started_at_ms: value.get("startedAtMs").and_then(Value::as_u64),
                finished_at_ms: value.get("finishedAtMs").and_then(Value::as_u64),
                unanswered: text("unanswered").map(Into::into),
                call_key: text("callKey"),
                call_id: text("callId").map(Into::into),
                schema_pin: text("schemaPin"),
                input: value
                    .get("input")
                    .and_then(Value::as_object)
                    .cloned()
                    .map(Box::new),
                // Older runners send neither input nor truncation metadata.
                input_truncated_fields: value
                    .get("inputTruncatedFields")
                    .and_then(|fields| serde_json::from_value(fields.clone()).ok())
                    .unwrap_or_default(),
                part_key: text("partKey"),
                provider_executed: value
                    .get("providerExecuted")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            },
            Some("file") => {
                let pixels = |key: &str| {
                    value
                        .get(key)
                        .and_then(Value::as_u64)
                        .and_then(|n| u32::try_from(n).ok())
                };
                Part::File {
                    name: text("filename"),
                    mime: text("mime"),
                    bytes: value.get("byteCount").and_then(Value::as_u64),
                    sha256: text("sha256"),
                    width: pixels("width"),
                    height: pixels("height"),
                    video: value.get("video").and_then(page_video),
                }
            }
            other => Part::Other(other.unwrap_or("").to_string()),
        }
    }
}
