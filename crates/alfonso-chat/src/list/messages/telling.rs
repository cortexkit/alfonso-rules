//! The entries of one stored message, told as that message.
//!
//! The message is put together in the form in which the reader of stored
//! messages serves one, and read by its decoder. An entry's content has the
//! members of the stored message and its part by the same names. What the entry
//! has members of its own for is put back in here.

use std::hash::{DefaultHasher, Hash, Hasher};

use occipital_chat_list::{Entry, Kind, State};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use super::super::commands::{self, Command};
use crate::transcript::{Marks, Message, Role};

/// An entry that a message is made of.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Of {
    pub entry: String,
    /// The first part of the message that is from it. An entry that tells only
    /// why there is no reply has none, and the index is that of the next one.
    pub part: usize,
    /// The key of the call it is or was sent with.
    pub key: Option<String>,
    /// Whether it still runs. Set for a call only.
    pub runs: Option<bool>,
    /// How long its text is in all, when the entry holds only the beginning.
    pub whole: Option<u64>,
    /// Which part of the stored message it is.
    pub stored: Option<usize>,
    /// Stands for what is recorded of the call. The message doesn't have it, but
    /// whoever shows the call has to look at its entry again when it changes.
    recorded: u64,
    /// The command it left running in the background.
    pub began: Option<Command>,
}

/// Everything a message is made of.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Made {
    pub of: Vec<Of>,
    /// For each of its parts, which part of the stored message that is.
    pub stored: Vec<Option<usize>>,
    /// The message itself is stored, and not only begun.
    pub is_stored: bool,
}

/// What an entry's content holds beside the members of a stored part. The
/// records can be large and no part has them.
const BESIDE: [&str; 6] = [
    "step",
    "record",
    "start",
    "completion",
    "detail",
    "resultMessage",
];

/// Members that say something of a whole reply.
const OF_THE_STEP: [&str; 4] = ["replyMethod", "modelFallback", "runnerEntry", "error"];

/// Whose message it was. A stored message has a role, and an entry a kind
/// instead.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    /// It was given to the Fonso, by the person or anyone else.
    Given,
    /// What a run was told before its first message.
    Instructions,
    Reply,
}

fn side(entry: &Entry) -> Option<Side> {
    match entry.kind {
        Kind::Person | Kind::HandOff | Kind::AskAnswer | Kind::Arrival => Some(Side::Given),
        Kind::Instructions => Some(Side::Instructions),
        Kind::Say
        | Kind::Passage
        | Kind::Thinking
        | Kind::Call
        | Kind::File
        | Kind::Empty
        | Kind::Closing => Some(Side::Reply),
        // Only a block of a reply has a key of its own or a step.
        _ => (entry.part.is_some() || entry.content.contains_key("step")).then_some(Side::Reply),
    }
}

/// Whether the entry belongs to a message at all.
pub(super) fn is_told(entry: &Entry) -> bool {
    let is_given = side(entry) == Some(Side::Given);
    // It came with the result of the call this names. On a call the same
    // member says how many did.
    let rode = is_given && word(entry, "rode").is_some();
    let isnt_stored = match entry.state {
        State::Waiting | State::Unknown | State::Refused => true,
        // The person stopped the Fonso there. No model gets it, so no message has it.
        State::Stopped => true,
        // A message that isn't stored, in a state this version doesn't know,
        // may never have reached the Fonso.
        State::Other => is_given && entry.message.is_none(),
        _ => false,
    };
    entry.kind != Kind::Chat && !entry.is_withdrawn() && !rode && !isnt_stored
}

/// The name of the message the entry belongs to.
pub(super) fn message(entry: &Entry) -> &str {
    entry.message.as_deref().unwrap_or(&entry.id)
}

fn word<'a>(entry: &'a Entry, member: &str) -> Option<&'a str> {
    entry.content.get(member).and_then(Value::as_str)
}

fn read<T: DeserializeOwned>(entry: &Entry, member: &str) -> Option<T> {
    serde_json::from_value(entry.content.get(member)?.clone()).ok()
}

/// The message `name` that these entries make, in their order, and what each
/// of them is in it.
pub(super) fn told(name: &str, entries: &[&Entry]) -> (Message, Made) {
    let marks: Vec<Marks> = entries.iter().copied().map(marks).collect();
    // A host can store several messages in one, from different senders. Then
    // no mark holds for all of it.
    let is_mixed = marks
        .first()
        .is_some_and(|first| marks.iter().any(|one| one != first));
    let mut parts: Vec<Value> = Vec::new();
    let mut made = Vec::new();
    for (entry, marks) in entries.iter().zip(&marks) {
        made.push(Of {
            entry: entry.id.clone(),
            part: parts.len(),
            key: word(entry, "callKey").map(str::to_owned),
            runs: (entry.kind == Kind::Call)
                .then_some(matches!(entry.state, State::Writing | State::Running)),
            whole: whole(entry),
            stored: stored_part(entry),
            recorded: recorded(entry),
            began: commands::began(entry),
        });
        match side(entry) {
            Some(Side::Given) => {
                let is_others = is_mixed && *marks != Marks::default();
                parts.extend(given(entry, is_others));
            }
            Some(Side::Instructions) => parts.extend(given(entry, false)),
            _ => parts.extend(block(entry)),
        }
    }
    let stored = parts.iter().map(|part| index(part.get("partIndex")));
    let made = Made {
        of: made,
        stored: stored.collect(),
        is_stored: entries.iter().any(|entry| entry.ordinal.is_some()),
    };
    let role = match entries.iter().copied().find_map(side) {
        Some(Side::Given) => "user",
        Some(Side::Instructions) => "system",
        Some(Side::Reply) => "assistant",
        // As the reader of stored messages calls one it can't read.
        None => "unknown",
    };
    let mut stored = Map::from_iter([
        ("messageId".into(), name.into()),
        ("role".into(), role.into()),
    ]);
    let step = |entry: &&Entry, member: &str| entry.content.get("step")?.get(member).cloned();
    for member in OF_THE_STEP {
        if let Some(value) = entries.iter().find_map(|entry| step(entry, member)) {
            stored.insert(member.into(), value);
        }
    }
    let first = |member: &str| entries.iter().find_map(|entry| entry.content.get(member));
    if let Some(rich) = first("richUi") {
        stored.insert("richUi".into(), rich.clone());
    }
    if let Some(Value::Array(frames)) = first("hostFrames") {
        // Each entry names all of them, and a stretch can end between two.
        let is_here = |frame: &&Value| {
            let key = frame.get("partKey");
            key.is_some() && parts.iter().any(|part| part.get("partKey") == key)
        };
        stored.insert(
            "hostFrames".into(),
            frames.iter().filter(is_here).cloned().collect(),
        );
    }
    stored.insert("parts".into(), parts.into());
    let mut message: Message =
        serde_json::from_value(Value::Object(stored)).unwrap_or_else(|_| Message {
            message_id: name.into(),
            ordinal: None,
            role: Role::Other("unknown".into()),
            reply_method: Default::default(),
            parts: Vec::new(),
            orders: Vec::new(),
            host_frames: Vec::new(),
            rich_ui: None,
            created_at_ms: None,
            client_message_id: None,
            marks: Marks::default(),
            error: None,
            model_fallback: None,
            runner_entry: None,
        });
    message.ordinal = entries.iter().find_map(|entry| entry.ordinal);
    message.created_at_ms = entries.iter().find_map(|entry| entry.at_ms);
    message.client_message_id = entries.iter().find_map(|entry| sent_as(entry));
    message.marks = match is_mixed {
        true => Marks::default(),
        false => marks.into_iter().next().unwrap_or_default(),
    };
    (message, made)
}

/// The name an app gave the message when it sent it. Such an entry goes by
/// that name, and one that no app sent by the stored message's, with a number
/// or a key behind it where that holds several.
fn sent_as(entry: &Entry) -> Option<String> {
    if side(entry) != Some(Side::Given) {
        return None;
    }
    let is_stored = entry.message.as_ref().is_some_and(|message| {
        let rest = entry.id.strip_prefix(message.as_str());
        rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('#'))
    });
    (!is_stored).then(|| entry.id.clone())
}

/// Each mark is read by itself, so that one this version can't read hides none
/// of the others.
fn marks(entry: &Entry) -> Marks {
    Marks {
        speaks_for: read(entry, "speaksFor"),
        notice: read(entry, "notice"),
        sent_by: read(entry, "sentBy"),
        hand_off: read(entry, "handOff").unwrap_or_default(),
    }
}

/// Which part of the stored message the entry is, counted from zero with the
/// parts that have no entry. Of a message given to the Fonso, which can have
/// several, it is the first.
fn stored_part(entry: &Entry) -> Option<usize> {
    let first = || entry.content.get("parts")?.get(0)?.get("partIndex");
    index(entry.content.get("partIndex").or_else(first))
}

/// A number that is another one when something else is recorded of a call.
fn recorded(entry: &Entry) -> u64 {
    let mut hasher = DefaultHasher::new();
    for member in ["record", "start", "completion", "detail"] {
        let value = entry.content.get(member);
        value.map(Value::to_string).hash(&mut hasher);
    }
    hasher.finish()
}

fn index(value: Option<&Value>) -> Option<usize> {
    value?.as_u64()?.try_into().ok()
}

/// How long the entry's text is in all, when it holds only the beginning.
fn whole(entry: &Entry) -> Option<u64> {
    let length = entry.content.get("length").and_then(Value::as_u64)?;
    let holds = entry.text().map_or(0, str::len) as u64;
    (length > holds).then_some(length)
}

/// The parts of what was given to the Fonso, or told to its run, as they are
/// stored. `is_others`: it isn't the person's but shares its message with theirs,
/// and nothing but its parts can say so.
fn given(entry: &Entry, is_others: bool) -> Vec<Value> {
    let parts = entry.content.get("parts").and_then(Value::as_array);
    let mut parts = parts.cloned().unwrap_or_default();
    let is_plain = matches!(
        entry.kind,
        Kind::Person | Kind::HandOff | Kind::Instructions
    );
    let text = entry.text().filter(|text| !text.is_empty());
    if let Some(text) = text.filter(|_| parts.is_empty()) {
        let kind = if is_plain { "text" } else { "injected" };
        parts.push(json!({"type": kind, "text": text}));
    }
    for part in &mut parts {
        if is_others && part["type"] == "text" {
            part["type"] = "injected".into();
        }
    }
    parts
}

/// The part of a reply that the entry is. None for one that only says why a
/// step has none.
fn block(entry: &Entry) -> Option<Value> {
    let named = serde_json::to_value(entry.kind).ok();
    let kind = match entry.kind {
        Kind::Empty => return None,
        Kind::Passage | Kind::Closing => "text",
        Kind::Thinking => "reasoning",
        Kind::Say => "message",
        Kind::Call => "tool",
        Kind::File => "file",
        Kind::Unreadable => "unreadable",
        _ => named.as_ref().and_then(Value::as_str).unwrap_or("other"),
    };
    let content = entry.content.iter();
    let content = content.filter(|(member, _)| !BESIDE.contains(&member.as_str()));
    let mut part: Map<String, Value> = content
        .map(|(member, value)| (member.clone(), value.clone()))
        .collect();
    part.insert("type".into(), kind.into());
    if let Some(key) = &entry.part {
        part.insert("partKey".into(), key.as_str().into());
    }
    match entry.kind {
        // A message that has no words yet is no damaged one.
        Kind::Say => _ = part.entry("text").or_insert_with(|| "".into()),
        Kind::Call => call(entry, &mut part),
        // A stored message tells by these two that nothing but the closing of a
        // turn stood there.
        Kind::Closing => {
            part.insert("text".into(), "".into());
            part.insert("closingRemoved".into(), true.into());
        }
        _ => {}
    }
    Some(part.into())
}

/// A call's entry says how it stands by its state, and a stored part by its
/// members.
fn call(entry: &Entry, part: &mut Map<String, Value>) {
    let has = |part: &Map<String, Value>, member: &str| {
        part.get(member).is_some_and(|value| !value.is_null())
    };
    if entry.state == State::Failed && !has(part, "isError") {
        part.insert("isError".into(), true.into());
    }
    if entry.state == State::Unanswered && !has(part, "unanswered") {
        let why = word(entry, "reason").unwrap_or("no answer");
        part.insert("unanswered".into(), why.into());
    }
    // Until its step is stored, a call has only the input that a row shows.
    // Whoever shows the arguments shows that, and says when it was cut.
    if !has(part, "arguments")
        && let Some(input) = part.get("input").filter(|input| input.is_object()).cloned()
    {
        let cut = part.get("inputTruncatedFields").and_then(Value::as_array);
        if cut.is_some_and(|cut| !cut.is_empty()) {
            part.insert("argumentsTruncated".into(), true.into());
        }
        part.insert("arguments".into(), input);
    }
}
