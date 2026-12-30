//! The service behind the chats, as a phone sees it: calls go in, answers come out.

use chat_outbox::{ChatShows, MessageId, Millis, Outcome, Shows, Unsent};
use serde_json::{Value, json};

use super::rules::{Chat, Computers};

/// Every operation that [`ChatViews::answer`] knows.
pub const OPERATIONS: [&str; 10] = [
    "session.enqueue_user_message",
    "session.details",
    "session.chat_read",
    "session.chat_take_back",
    "upload.begin",
    "upload.chunk",
    "upload.status",
    "upload.finish",
    "upload.place",
    "upload.abort",
];

/// How a message stands in its chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InChat {
    /// It waits for its turn.
    Waits,
    /// The chat shows it.
    Shown,
    /// It has ended for this reason, and the Fonso never gets it.
    Unsent(&'static str),
    /// Somebody has taken it back after that.
    TakenBack,
}

/// A message that a computer has taken.
#[derive(Clone, Debug)]
pub struct Arrived {
    /// Its `clientMessageId`.
    pub id: String,
    /// The place of its chat in [`ChatViews::chats`].
    pub chat: usize,
    /// Its text.
    pub text: String,
    /// The bytes of its files, without those that the text only names.
    pub parts: Vec<Vec<u8>>,
    /// When it came.
    pub at: Millis,
    /// How it stands.
    pub state: InChat,
    /// The computer will find out only later that the chat takes no such message.
    ends_because: Option<&'static str>,
}

/// All computers of a phone with the chats on them. A chat keeps its session's name wherever it goes.
pub struct ChatViews {
    /// The uploads and the receipts.
    pub computers: Computers,
    /// The chats.
    pub chats: Vec<Chat>,
    /// What has arrived, in its order.
    pub arrived: Vec<Arrived>,
    /// Takes a message whose files the chat can't have, and ends it afterwards.
    pub finds_out_late: bool,
}

fn no(code: &str) -> Outcome {
    Outcome::Refused {
        code: code.to_owned(),
        detail: None,
    }
}

impl ChatViews {
    /// Computers with these chats, that remember each message for a month.
    pub fn new(chats: Vec<Chat>) -> Self {
        let computers = Computers::new(30 * 24 * 60 * 60 * 1_000, 1024 * 1024);
        Self {
            computers,
            chats,
            arrived: Vec::new(),
            finds_out_late: false,
        }
    }

    /// The answer to a call at this computer. `bytes` is what came along with it.
    ///
    /// # Panics
    ///
    /// When the call is one that no app may ever send, such as another message under an id that was used.
    pub fn answer(
        &mut self,
        computer: &str,
        operation: &str,
        params: &Value,
        bytes: &[u8],
        now: Millis,
    ) -> Outcome {
        let upload = params["upload_id"].as_str().unwrap_or_default();
        let (rules, chats) = (&mut self.computers, &self.chats[..]);
        match operation {
            "upload.chunk" => {
                let offset = params["offset"].as_u64().expect("a place");
                rules.piece(upload, computer, chats, (offset, bytes), now)
            }
            "upload.status" => rules.status(upload, computer, chats, now),
            "upload.finish" => rules.finish(upload, computer, chats, now),
            "upload.place" => rules.place(upload, computer, chats, now),
            "upload.abort" => rules.abort(upload),
            _ => {
                let is_it = |chat: &Chat| params["session"] == chat.address.session.as_str();
                let Some(chat) = chats.iter().position(is_it) else {
                    return no("session_on_other_machine");
                };
                match operation {
                    "upload.begin" => rules.begin(&chats[chat], computer, params, now),
                    "session.enqueue_user_message" => self.takes(chat, computer, params, now),
                    "session.details" => self.details(chat, computer),
                    "session.chat_read" => self.reads(chat, computer, params),
                    "session.chat_take_back" => self.takes_back(chat, computer, params),
                    other => panic!("nobody offers {other}"),
                }
            }
        }
    }

    fn takes(&mut self, chat: usize, computer: &str, params: &Value, now: Millis) -> Outcome {
        let how = (now, self.finds_out_late);
        let its = &self.chats[chat];
        let taken = self
            .computers
            .message(its, &self.chats, computer, params, how);
        match taken {
            Err(outcome) => outcome,
            Ok((taken, outcome)) => {
                let id = params["clientMessageId"].as_str().expect("an id");
                self.arrived.push(Arrived {
                    id: id.to_owned(),
                    chat,
                    text: taken.text,
                    parts: taken.parts,
                    at: now,
                    state: InChat::Waits,
                    ends_because: taken.ends_because,
                });
                outcome
            }
        }
    }

    /// Why this computer says nothing about this chat, if that is so.
    fn is_elsewhere(&self, chat: usize, computer: &str) -> Option<Outcome> {
        let its = &self.chats[chat];
        if its.is_moving {
            return Some(no("session_moving"));
        }
        (its.address.computer.as_str() != computer).then(|| no("session_on_other_machine"))
    }

    fn details(&self, chat: usize, computer: &str) -> Outcome {
        let its = &self.chats[chat];
        if let Some(outcome) = self.is_elsewhere(chat, computer) {
            return outcome;
        }
        let mut details = self.list(chat);
        if its.takes.is_known {
            let mut limits = json!({"maxImages": 4, "maxFiles": 4});
            if let Some(photo) = its.takes.photo {
                limits["imageBytes"] = photo.into();
            }
            details["attachments"] = limits;
        }
        Outcome::Answered(json!({ "result": details }).to_string())
    }

    /// The messages with these ids, as entries of the chat's list. These chats have nothing else to read: whoever shows a whole
    /// chat has a computer of its own for it.
    fn reads(&self, chat: usize, computer: &str, params: &Value) -> Outcome {
        if let Some(outcome) = self.is_elsewhere(chat, computer) {
            return outcome;
        }
        let ids = params["ids"]
            .as_array()
            .expect("only messages are read here");
        let (mut entries, mut never_seen) = (Vec::new(), Vec::new());
        for (id, nth) in ids.iter().zip(1..) {
            let mut its = self.arrived.iter().filter(|message| message.chat == chat);
            let Some(message) = its.find(|message| *id == message.id.as_str()) else {
                never_seen.push(id.clone());
                continue;
            };
            let mut entry = json!({"id": id, "rev": nth, "kind": "person", "simple": true});
            entry["place"] = "0000000001.00000".into();
            entry["content"] = json!({"text": message.text});
            match message.state {
                InChat::Shown => {}
                InChat::Waits => entry["state"] = "waiting".into(),
                InChat::Unsent(reason) => {
                    entry["state"] = "refused".into();
                    entry["content"]["reason"] = reason.into();
                    entry["content"]["endedAtMs"] = message.at.into();
                }
                InChat::TakenBack => {
                    entry = json!({"id": id, "rev": nth, "kind": "person", "state": "withdrawn"});
                }
            }
            entries.push(entry);
        }
        let answer = json!({
            "log": self.chats[chat].address.session, "asOf": ids.len(), "atMs": 0,
            "entries": entries, "neverSeen": never_seen,
        });
        Outcome::Answered(json!({ "result": answer }).to_string())
    }

    /// Takes back what has ended. What still waits is left out of the answer, and what isn't listed counts as gone.
    fn takes_back(&mut self, chat: usize, computer: &str, params: &Value) -> Outcome {
        if let Some(outcome) = self.is_elsewhere(chat, computer) {
            return outcome;
        }
        let ids = params["ids"].as_array().expect("the messages");
        let gone = ids.iter().filter(|id| {
            let mut its = self.arrived.iter_mut().filter(|it| it.chat == chat);
            let message = its.find(|message| **id == message.id.as_str());
            message.is_none_or(|message| match message.state {
                InChat::Waits | InChat::Shown => false,
                InChat::Unsent(_) | InChat::TakenBack => {
                    message.state = InChat::TakenBack;
                    true
                }
            })
        });
        let gone: Vec<&Value> = gone.collect();
        Outcome::Answered(json!({"result": {"gone": gone}}).to_string())
    }

    /// What waits in a chat or has ended without reaching the Fonso.
    fn list(&self, chat: usize) -> Value {
        let its = self.arrived.iter().filter(|message| message.chat == chat);
        let list = its.filter_map(|message| {
            let mut entry = json!({"clientMessageId": message.id, "acceptedAtMs": message.at});
            match message.state {
                InChat::Shown | InChat::TakenBack => return None,
                InChat::Waits => entry["state"] = "queued".into(),
                InChat::Unsent(reason) => {
                    entry["state"] = "unsent".into();
                    entry["reason"] = reason.into();
                    entry["endedAtMs"] = message.at.into();
                }
            }
            Some(entry)
        });
        let list: Vec<Value> = list.collect();
        if list.is_empty() {
            json!({})
        } else {
            json!({ "queuedSends": list })
        }
    }

    /// The oldest message that waits in this chat has its turn. The Fonso gets it, or it ends for this reason.
    pub fn goes_on(&mut self, chat: usize, ends: Option<&'static str>) {
        let mut its = self.arrived.iter_mut();
        let next = its.find(|message| message.chat == chat && message.state == InChat::Waits);
        if let Some(message) = next {
            message.state = match message.ends_because.or(ends) {
                Some(reason) => InChat::Unsent(reason),
                None => InChat::Shown,
            };
        }
    }

    /// What the list of this chat says of all messages that have come to it.
    pub fn shows(&self, chat: usize) -> ChatShows {
        let its = self.arrived.iter().filter(|message| message.chat == chat);
        let messages = its.map(|message| {
            let shows = match message.state {
                InChat::Waits => Shows::Waits { awaits: None },
                InChat::Shown => Shows::Arrived,
                InChat::Unsent(reason) => Shows::Refused(Unsent {
                    reason: Some(reason.to_owned()),
                    ended_at: Some(message.at),
                    ..Unsent::default()
                }),
                InChat::TakenBack => Shows::TakenBack,
            };
            (MessageId::new(message.id.as_str()), shows)
        });
        ChatShows {
            chat: self.chats[chat].address.clone(),
            messages: messages.collect(),
        }
    }
}
