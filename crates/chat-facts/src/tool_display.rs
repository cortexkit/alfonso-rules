//! What a tool's provider serves for drawing its calls: the view a call is
//! pinned to and the call's record, as Occipital's replies carry them.
//!
//! Which of them to read when, and the templates that draw them, are
//! `alfonso-wire`'s, which passes this module on under its own.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::notices::view_writer;

/// A refusal is not an empty success: the last good data remains usable.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Refusal {
    pub code: String,
    pub message: String,
    pub detail: Option<Value>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    Refused(Refusal),
    Unreadable(String),
    /// The bytes arrived whole and are what was asked for, but they are
    /// written for a template catalog or profile this build does not draw.
    /// Reading them again gives the same bytes, so this is a final answer.
    Unsupported(String),
}

pub fn body(bytes: &[u8]) -> Result<Value, Failure> {
    let value: Value =
        serde_json::from_slice(bytes).map_err(|e| Failure::Unreadable(e.to_string()))?;
    if value.get("code").is_some() {
        return serde_json::from_value(value)
            .map(Failure::Refused)
            .map_err(|e| Failure::Unreadable(e.to_string()))
            .and_then(Err);
    }
    value
        .get("result")
        .filter(|v| v.is_object())
        .cloned()
        .ok_or_else(|| Failure::Unreadable("missing result object".into()))
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub provider: String,
    // A notice view has no tool record and no extra reads, so Occipital
    // leaves both out; a tool view without them is refused where its reply
    // is read (`views`), so the defaults never pass a partial tool view.
    #[serde(default)]
    pub record_schema: Value,
    #[serde(default)]
    pub reads: Vec<Value>,
    /// Optional rules for the words on the chat's activity line. Providers
    /// without rules omit them; the shared chat library chooses the wording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<Box<Value>>,
    pub template_revision: u64,
    // A rejected or unpublished template is deliberately absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PinView {
    View(View),
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ViewAnswer {
    Kept(PinView),
    Unavailable,
}

pub struct Rows<T> {
    pub values: BTreeMap<String, T>,
    pub skipped: Vec<String>,
}

pub fn rows<T>(
    value: &Value,
    member: &str,
    decode: impl Fn(&str, Value) -> Result<T, String>,
) -> Result<Rows<T>, Failure> {
    let entries = value
        .get(member)
        .and_then(Value::as_object)
        .ok_or_else(|| Failure::Unreadable(format!("missing {member} object")))?;
    let mut rows = Rows {
        values: BTreeMap::new(),
        skipped: Vec::new(),
    };
    for (key, value) in entries {
        match decode(key, value.clone()) {
            Ok(row) => {
                rows.values.insert(key.clone(), row);
            }
            Err(error) => rows.skipped.push(format!("{key}: {error}")),
        }
    }
    Ok(rows)
}

pub fn views(bytes: &[u8]) -> Result<Rows<ViewAnswer>, Failure> {
    rows(&body(bytes)?, "views", |pin, value| match value.as_str() {
        Some("unknown") => Ok(ViewAnswer::Kept(PinView::Unknown)),
        Some("unavailable") => Ok(ViewAnswer::Unavailable),
        _ => {
            let writer = view_writer(pin);
            // Notice views have no tool record or extra reads. Keep requiring
            // those fields for tool views rather than accepting a partial reply.
            if writer.is_none()
                && (value.get("recordSchema").is_none() || value.get("reads").is_none())
            {
                return Err("missing tool view fields".into());
            }
            let view: View = serde_json::from_value(value).map_err(|e| e.to_string())?;
            if writer.is_some_and(|writer| writer != view.provider) {
                return Err("notice view provider is not its writer".into());
            }
            Ok(ViewAnswer::Kept(PinView::View(view)))
        }
    })
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Record {
    // Missing record/completion means the provider has not supplied that value.
    pub record: Option<Value>,
    pub completion: Option<Value>,
    pub detail: bool,
}

impl Record {
    /// Whether the record is all its call will have: the provider's own
    /// record, and its completion too while the record's outcome is `held`.
    pub fn settled(&self) -> bool {
        self.record.as_ref().is_some_and(|record| {
            record.get("outcome").and_then(Value::as_str) != Some("held")
                || self.completion.is_some()
        })
    }

    /// Chat Views can serve a record before its completion or detail. Each
    /// member is immutable once published, not the whole reply. Reject a
    /// conflicting snapshot rather than joining two different answers, and
    /// say whether the snapshot was taken.
    pub fn extend(&mut self, next: Self) -> bool {
        if matches!((&self.record, &next.record), (Some(a), Some(b)) if a != b)
            || matches!((&self.completion, &next.completion), (Some(a), Some(b)) if a != b)
        {
            return false;
        }
        if self.record.is_none() {
            self.record = next.record;
        }
        if self.completion.is_none() {
            self.completion = next.completion;
        }
        self.detail |= next.detail;
        true
    }

    /// A view that grew may reinterpret each member the new reply serves.
    /// A reply that leaves a member out never takes a held one away.
    pub fn refresh(&mut self, next: Self) {
        if next.record.is_some() {
            self.record = next.record;
        }
        if next.completion.is_some() {
            self.completion = next.completion;
        }
        self.detail |= next.detail;
    }
}

pub struct Records {
    pub calls: Rows<Record>,
    pub loading_window_ms: u64,
    /// The start record served for each readable call that has no record
    /// yet: what its provider knew as the call started. It is provisional,
    /// so it is kept apart from [`Record`]. A call served with a record, or
    /// with a start that is not an object, has none here.
    pub starts: BTreeMap<String, Value>,
}

pub fn records(bytes: &[u8]) -> Result<Records, Failure> {
    let body = body(bytes)?;
    let loading_window_ms = body
        .get("loadingWindowMs")
        .and_then(Value::as_u64)
        .ok_or_else(|| Failure::Unreadable("missing loadingWindowMs".into()))?;
    let calls = rows(&body, "calls", |_, value| {
        serde_json::from_value::<Record>(value).map_err(|e| e.to_string())
    })?;
    // A final record beats the start served beside it. A start of a call
    // whose row can't be read is not taken either.
    let starts = calls
        .values
        .iter()
        .filter(|(_, record)| record.record.is_none())
        .filter_map(|(call, _)| {
            let start = body.get("calls")?.get(call)?.get("start")?;
            start.is_object().then(|| (call.clone(), start.clone()))
        })
        .collect();
    Ok(Records {
        calls,
        loading_window_ms,
        starts,
    })
}

/// What the entry of a call holds of its records: the record, and the start
/// record until there is one.
pub type EntryRecords = (Record, Option<Value>);

/// Reads the members that [`records`] reads of a call from the `content` of the
/// call's entry in the chat's list. None when it has none of them.
pub fn entry_records(content: &Map<String, Value>) -> Option<EntryRecords> {
    let object = |member: &str| {
        content
            .get(member)
            .filter(|value| value.is_object())
            .cloned()
    };
    let detail = content.get("detail").and_then(Value::as_bool);
    let record = Record {
        record: object("record"),
        completion: object("completion"),
        detail: detail.unwrap_or(false),
    };
    let start = object("start").filter(|_| record.record.is_none());
    let has_any = detail.is_some()
        || start.is_some()
        || record.record.is_some()
        || record.completion.is_some();
    has_any.then_some((record, start))
}
