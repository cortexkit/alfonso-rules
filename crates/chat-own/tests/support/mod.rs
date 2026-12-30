use std::collections::BTreeMap;

use chat_outbox::{Address, ComputerId, Message, MessageId, Outcome, Shows, State, To};
use chat_own::{Call, List};
use serde_json::{Value, json};

pub fn id(name: &str) -> MessageId {
    MessageId::new(name)
}

pub fn chat() -> Address {
    Address {
        computer: ComputerId::new("example-computer"),
        harness: "opencode2".into(),
        session: "example-session".into(),
    }
}

pub fn sent(name: &str) -> Message {
    Message {
        id: id(name),
        first_id: id(name),
        to: To::Chat {
            chat: chat(),
            mode: None,
        },
        went_to: Some(chat()),
        refused_by: None,
        text: "A message".into(),
        files: Vec::new(),
        written: 0,
        state: State::Taken { awaits: None },
        has_left_unanswered: false,
        taking_back: None,
        offers: Default::default(),
    }
}

pub const WAITS: Shows = Shows::Waits { awaits: None };

#[derive(Clone, Debug)]
pub struct Feed {
    pub entries: BTreeMap<MessageId, Shows>,
    pub end: Option<(String, u64)>,
    pub gives_back: bool,
}

impl Default for Feed {
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
            end: Some(("log".into(), 1)),
            gives_back: true,
        }
    }
}

impl List for Feed {
    fn shows(&self, id: &MessageId) -> Option<Shows> {
        self.entries.get(id).cloned()
    }

    fn end(&self) -> Option<(&str, u64)> {
        self.end.as_ref().map(|(log, pos)| (log.as_str(), *pos))
    }

    fn gives_back(&self) -> bool {
        self.gives_back
    }
}

pub fn ids(call: &Call) -> Vec<MessageId> {
    ids_in(&call.params)
}

pub fn ids_in(params: &str) -> Vec<MessageId> {
    let value: Value = serde_json::from_str(params).unwrap();
    value["ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| MessageId::new(id.as_str().unwrap()))
        .collect()
}

pub fn answer(log: &str, pos: u64, entries: &[Value], never: &[&str]) -> Outcome {
    Outcome::Answered(
        json!({"result": {"log": log, "asOf": pos, "entries": entries, "neverSeen": never}})
            .to_string(),
    )
}
