//! One row of a page, told as the entries that Chat Views makes of it.
//!
//! The other way round is `messages/telling.rs`. An entry's content keeps the
//! members of the row or of its part by the same names, apart from those that
//! an entry has members of its own for.

use occipital_chat_list::{Entry, Kind, State};
use occipital_lang::chat::who::{self, Speaker};
use serde_json::{Map, Value, json};

/// A message with what the chat it is in makes of it.
#[derive(Clone, Debug)]
pub(super) struct Row {
    pub value: Value,
    /// The name its blocks go by: the message's first one. Some runners store
    /// a step under another name than it was written under.
    pub name: String,
    pub ordinal: u64,
    pub turn: String,
    /// It ended its turn. None when nobody says.
    pub ended: Option<bool>,
    /// In a turn without a recorded reply method, its plain text spoke to the
    /// person.
    pub closes: bool,
    pub is_stored: bool,
}

/// What an entry has members of its own for, and what only a page needs.
const ROW_ONLY: [&str; 11] = [
    "messageId",
    "liveID",
    "ordinal",
    "createdAtMs",
    "role",
    "parts",
    "text",
    "blockSummaries",
    "toolCalls",
    "clientMessageId",
    "turnSaid",
];

const PART_ONLY: [&str; 3] = ["type", "partKey", "order"];

/// What says something of a whole reply.
const STEP: [&str; 7] = [
    "completedAtMs",
    "completion",
    "model",
    "modelFallback",
    "runnerEntry",
    "replyMethod",
    "error",
];

/// Where a message begins, before all its blocks.
pub(super) fn first_place(ordinal: u64) -> String {
    format!("{ordinal:010}")
}

fn place(ordinal: u64, slot: u64) -> String {
    format!("{ordinal:010}.{slot:05}")
}

pub(super) fn word<'a>(value: &'a Value, member: &str) -> Option<&'a str> {
    value.get(member).and_then(Value::as_str)
}

fn is(value: &Value, member: &str) -> bool {
    value.get(member).is_some_and(|value| !value.is_null())
}

pub(super) fn parts(row: &Value) -> &[Value] {
    row["parts"].as_array().map_or(&[], Vec::as_slice)
}

fn without(value: &Value, members: &[&str]) -> Map<String, Value> {
    let mut map = value.as_object().cloned().unwrap_or_default();
    map.retain(|name, _| !members.contains(&name.as_str()));
    map
}

/// What a part of a reply is told as, or `None` if the list doesn't tell it.
fn kind_of(part: &Value, is_stored: bool) -> Option<Kind> {
    Some(match word(part, "type")? {
        "reasoning" => Kind::Thinking,
        "message" => Kind::Say,
        "tool" => Kind::Call,
        // These two are told once their message is stored.
        "unreadable" if is_stored => Kind::Unreadable,
        "file" if is_stored => Kind::File,
        "text" => Kind::Passage,
        _ => return None,
    })
}

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

/// Whether the Fonso was given it: by the person or by anyone else.
pub(super) fn is_given(row: &Value) -> bool {
    row["role"] == "user"
}

/// Whether a wake's record holds the person's answer to an ask.
fn answers_an_ask(row: &Value) -> bool {
    let items = row
        .get("wake")
        .and_then(|wake| wake.get("items"))
        .and_then(Value::as_array);
    items.is_some_and(|items| items.iter().any(|item| item["kind"] == "ask_answer"))
}

impl Row {
    fn entry(&self, id: String, kind: Kind, slot: u64) -> Entry {
        let mut entry = Entry::new(id, kind);
        entry.place = place(self.ordinal, slot);
        entry.turn = Some(self.turn.clone());
        entry.message = word(&self.value, "messageId").map(str::to_owned);
        if self.is_stored {
            entry.ordinal = Some(self.ordinal);
            entry.at_ms = self.value.get("createdAtMs").and_then(Value::as_i64);
        }
        entry
    }

    /// Its entries, without versions. `passed`: a later step is being
    /// written, so nothing more comes in this one.
    pub fn entries(&self, passed: bool) -> Vec<Entry> {
        let (row, message) = (&self.value, word(&self.value, "messageId"));
        let Some(message) = message.map(str::to_owned) else {
            return Vec::new();
        };
        if row["unreadable"] == true || row["role"] == "unknown" {
            let mut entry = self.entry(message, Kind::Unreadable, 0);
            entry.simple = true;
            entry.content = without(row, &ROW_ONLY);
            return vec![entry];
        }
        if row["role"] == "system" {
            // What a run was told before its first message.
            let mut entry = self.entry(message, Kind::Instructions, 0);
            let texts = parts(row).iter().filter_map(|part| word(part, "text"));
            let text = texts.collect::<Vec<_>>().join("\n");
            entry.content.insert("text".into(), text.into());
            return vec![entry];
        }
        let kind = match who::speaker(row, answers_an_ask(row)) {
            Speaker::Agent => return self.reply(passed),
            Speaker::Person => Kind::Person,
            Speaker::HandOff => Kind::HandOff,
            Speaker::AskAnswer => Kind::AskAnswer,
            Speaker::Other if is_given(row) && self.arrives() => Kind::Arrival,
            Speaker::Other => return Vec::new(),
        };
        let client = word(row, "clientMessageId").map(str::to_owned);
        let mut own = parts(row).to_vec();
        if kind == Kind::Person {
            let joined = self.joined();
            if !joined.is_empty() {
                return joined;
            }
            // What the host wrote around the person's words isn't theirs.
            own.retain(who::persons_own);
        }
        vec![self.given(client.unwrap_or(message), kind, 0, own)]
    }

    /// Whether what isn't the person's came from someone else, or is a note
    /// that the host program wrote there itself.
    fn arrives(&self) -> bool {
        let marks = ["notice", "speaksFor", "sentBy", "origin"];
        marks.iter().any(|mark| self.value.get(*mark).is_some())
            || parts(&self.value).iter().any(|part| part["host"] == true)
    }

    fn given(&self, id: String, kind: Kind, slot: u64, parts: Vec<Value>) -> Entry {
        let texts = parts
            .iter()
            .filter(|part| matches!(word(part, "type"), Some("text" | "injected")));
        let texts: Vec<&str> = texts.filter_map(|part| word(part, "text")).collect();
        let text = texts.join("\n");
        let mut entry = self.entry(id, kind, slot);
        entry.simple = kind != Kind::Arrival;
        entry.content = without(&self.value, &ROW_ONLY);
        entry.content.insert("text".into(), text.into());
        entry.content.insert("parts".into(), parts.into());
        entry
    }

    /// The person's messages that a host stored in one, each an entry of its
    /// own. Empty when it holds only one.
    fn joined(&self) -> Vec<Entry> {
        let frames = self.value.get("hostFrames").and_then(Value::as_array);
        let frames = frames.filter(|frames| frames.len() > 1);
        let own = frames.into_iter().flatten().zip(0..);
        let own = own.filter_map(|(frame, index)| {
            let key = word(frame, "partKey")?;
            let mut parts = parts(&self.value).iter();
            let part = parts.find(|part| part["partKey"] == key)?;
            let id = match word(frame, "clientMessageId") {
                Some(client) => client.to_owned(),
                None => format!("{}#k{key}", self.name),
            };
            let slot = part["partIndex"].as_u64().unwrap_or(index);
            Some(self.given(id, Kind::Person, slot, vec![part.clone()]))
        });
        own.collect()
    }

    /// The blocks of a reply.
    fn reply(&self, passed: bool) -> Vec<Entry> {
        let row = &self.value;
        let mut step = row.as_object().cloned().unwrap_or_default();
        step.retain(|name, _| match self.is_stored {
            true => STEP.contains(&name.as_str()),
            false => name == "replyMethod",
        });
        let speaks = match word(row, "replyMethod") {
            Some(method) => method == "text",
            None => self.closes,
        };
        let parts = parts(row);
        // A stored reply numbers all of its parts or none. A sample that numbers
        // only some would put two of them on one place.
        let is_numbered = parts
            .iter()
            .filter(|part| kind_of(part, self.is_stored).is_some())
            .all(|part| part["order"].is_u64());
        let mut entries = Vec::new();
        let (mut closed, mut next) = (false, 0);
        for (at, part) in parts.iter().enumerate() {
            let Some(kind) = kind_of(part, self.is_stored) else {
                continue;
            };
            let text = word(part, "text").unwrap_or_default();
            let has_words = matches!(kind, Kind::Thinking | Kind::Say | Kind::Passage);
            if is_blank(text) && (kind == Kind::Passage || has_words && !self.is_stored) {
                // Nothing to see, or only the line that closed the turn.
                closed |= part["closingRemoved"] == true;
                continue;
            }
            // A page numbers the parts of each message. A sample may leave
            // that to this.
            let key = word(part, "partKey").map(str::to_owned);
            let key = key.unwrap_or_else(|| {
                let index = part["partIndex"].as_u64().unwrap_or(at as u64);
                index.to_string()
            });
            let order = part["order"].as_u64().filter(|_| is_numbered);
            let id = match (order, word(part, "callId")) {
                (Some(order), _) => format!("{}#{order}", self.name),
                (None, Some(call)) => format!("{}#c{call}", self.name),
                (None, None) => format!("{}#k{key}", self.name),
            };
            // Where the runner doesn't number a step's blocks, thinking and a
            // text can still turn up before one that is known already. There
            // is room for them.
            let slot = order.unwrap_or_else(|| match kind {
                Kind::Thinking => next,
                Kind::Passage => next.max(1),
                _ => next.max(2),
            });
            next = slot.saturating_add(1);
            let mut entry = self.entry(id, kind, slot);
            entry.part = Some(key);
            entry.content = without(part, &PART_ONLY);
            if !self.is_stored {
                // Which part of the stored message it will be, nobody knows yet.
                entry.content.remove("partIndex");
            }
            if has_words && !self.is_stored && !passed && at + 1 == parts.len() {
                entry.state = State::Writing;
            }
            match kind {
                Kind::Call => self.call(part, &mut entry),
                Kind::Say => entry.simple = true,
                Kind::Passage => {
                    // Some hosts write empty lines first and store none.
                    let text = text.trim_start_matches(['\n', '\r']);
                    entry.content.insert("text".into(), text.into());
                    if speaks {
                        entry.content.insert("final".into(), true.into());
                        entry.simple = true;
                    }
                    if self.is_stored && is(row, "network") {
                        entry
                            .content
                            .insert("network".into(), row["network"].clone());
                    }
                }
                _ => {}
            }
            if matches!(kind, Kind::Say | Kind::Passage) && is(row, "richUi") {
                entry.content.insert("richUi".into(), row["richUi"].clone());
            }
            if !step.is_empty() {
                entry.content.insert("step".into(), step.clone().into());
            }
            entries.push(entry);
        }
        if entries.is_empty() && self.is_stored {
            let id = word(row, "messageId").unwrap_or_default().to_owned();
            // A step that only closed its turn isn't an empty reply.
            let kind = if closed { Kind::Closing } else { Kind::Empty };
            let mut entry = self.entry(id, kind, 0);
            if !step.is_empty() {
                entry.content.insert("step".into(), step.into());
            }
            entries.push(entry);
        }
        entries
    }

    fn call(&self, part: &Value, entry: &mut Entry) {
        entry.state = call_state(part);
        if !self.is_stored {
            // The runner's events carry the input and not the text it was
            // sent as.
            let sent = entry.content.remove("arguments");
            let sent = sent.as_ref().and_then(Value::as_str);
            let input = sent.and_then(|sent| serde_json::from_str::<Value>(sent).ok());
            if let Some(input) = input.filter(|_| !is(part, "input")) {
                entry.content.insert("input".into(), input);
            }
            if part["argumentsTruncated"] == false {
                entry.content.remove("argumentsTruncated");
            }
        }
        let mut known = part.clone();
        if let Some(fields) = known.as_object_mut() {
            fields.insert(
                "input".into(),
                entry.content.get("input").cloned().unwrap_or_default(),
            );
        }
        let is_known = self.is_stored || is(&known, "input");
        if is_known && who::said_to_person(&known) {
            entry.content.insert("ask".into(), true.into());
            entry.simple = true;
        }
    }
}

/// How far a call is, by what its part says. Chat Views goes by the times and
/// the size of the result. `status` and `content` are on pages of before there
/// were those, and say the same.
fn call_state(part: &Value) -> State {
    let has_result = ["finishedAtMs", "outputBytes", "content"]
        .iter()
        .any(|member| is(part, member));
    let status = word(part, "status");
    if part["isError"] == true || status == Some("error") {
        State::Failed
    } else if is(part, "unanswered") {
        State::Unanswered
    } else if has_result || part["providerExecuted"] == true || status == Some("completed") {
        State::Settled
    } else {
        State::Running
    }
}

/// Makes an entry of each notice that came with a call's result, and leaves
/// its call with their number. It stands behind the last call of the step that
/// had begun when its own one ended: the lowest on the screen at that moment.
pub(super) fn riders(entries: &mut Vec<Entry>) {
    let time = |entry: &Entry, member: &str| entry.content.get(member).and_then(Value::as_u64);
    let mut arrivals = Vec::new();
    for at in 0..entries.len() {
        let notices = entries
            .get_mut(at)
            .and_then(|entry| entry.content.remove("notices"));
        let Some(Value::Array(notices)) = notices else {
            continue;
        };
        let Some(call) = entries.get(at) else {
            continue;
        };
        if call.state == State::Running {
            // They come with its result.
            continue;
        }
        let ended = time(call, "finishedAtMs");
        let had_begun = |entry: &&Entry| {
            entry.message == call.message
                && matches!((time(entry, "startedAtMs"), ended), (Some(from), Some(to)) if from <= to)
        };
        let behind = entries.iter().filter(had_begun).map(|entry| &entry.place);
        let behind = behind.max().map_or(&call.place, |it| it.max(&call.place));
        let slot = call.place.get(11..).unwrap_or_default();
        let ended = ended.unwrap_or(0);
        for (index, notice) in notices.iter().enumerate() {
            let sender = word(notice, "sender").unwrap_or_default();
            let id = match word(notice, "sendId") {
                Some(send) => format!("rode/{sender}/{send}"),
                None => format!("rode/{sender}/{}/{index}", call.id),
            };
            let answers = answers_an_ask(notice);
            let kind = match answers {
                true => Kind::AskAnswer,
                false => Kind::Arrival,
            };
            let mut entry = Entry::new(id, kind);
            entry.place = format!("{behind}.{ended:013}.{slot}.{index:03}");
            entry.simple = answers;
            entry.turn.clone_from(&call.turn);
            entry.message.clone_from(&call.message);
            entry.ordinal = call.ordinal;
            entry.at_ms = i64::try_from(ended).ok().filter(|at| *at > 0);
            entry.at_ms = entry.at_ms.or(call.at_ms);
            let came = json!({"sender": notice["sender"], "deliveredAs": notice["deliveredAs"]});
            let content = &mut entry.content;
            content.insert("text".into(), notice["text"].clone());
            content.insert("rode".into(), call.id.as_str().into());
            content.insert("notice".into(), came);
            for member in ["speaksFor", "wake", "noticeRecord"] {
                if is(notice, member) {
                    content.insert(member.into(), notice[member].clone());
                }
            }
            arrivals.push(entry);
        }
        let rode = notices.len().into();
        if let Some(call) = entries.get_mut(at) {
            call.content.insert("rode".into(), rode);
        }
    }
    entries.extend(arrivals);
}
