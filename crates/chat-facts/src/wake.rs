//! What Prefrontal sent when it woke an agent, as Chat Views gives it with the
//! message that did.

#[cfg(any(test, feature = "test-support"))]
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Party {
    pub agent_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct WakeRecord {
    pub items: Vec<WakeItem>,
    #[serde(rename = "omittedItems", skip_serializing_if = "Option::is_none")]
    pub omitted_items: Option<u64>,
    /// The module's own notice this wake delivers, when it delivers one.
    /// Absent on a wake written before pointers existed and on one that
    /// delivers no module's notice, so absence is not an error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice_record: Option<Box<NoticePointer>>,
}

/// Which notice a wake delivers: the module that wrote it and that module's
/// id for it. Occipital uses the id to find the notice's card; the apps use
/// the writer to accept that card on the wake's row.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct NoticePointer {
    /// The module that wrote the notice, as it names itself: `aft`.
    pub writer: String,
    /// The writer's id for the notice. Kept as sent and never compared here.
    pub id: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct WakeItem {
    #[serde(flatten)]
    pub refs: WakeRefs,
    pub from: Option<Party>,
    pub to: Option<Party>,
    pub at: i64,
    pub excerpt: String,
}

/// Known kinds have typed references. An unfamiliar kind retains its spelling
/// and references, so a newer producer cannot hide the other items in a wake.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WakeRefs {
    PeerMessage {
        id: String,
    },
    RoomPost {
        room: String,
        first_seq: u64,
        last_seq: u64,
    },
    WorkerQuestion {
        ask: String,
        task: String,
    },
    WorkResult {
        task: String,
        run: Option<String>,
        item: Option<String>,
    },
    SidekickAnswer {
        id: String,
    },
    ApprovalCard {
        id: String,
    },
    Notice {
        family: String,
        title: String,
    },
    /// Even a malformed mail notice has a private instruction in its excerpt.
    Mail(Option<Mail>),
    /// The person's answer to an ask, or the default that applied when
    /// nobody answered (`phone-reader-wake-ask-answer-v1`).
    AskAnswer {
        ask: String,
        /// The question, or a form's title.
        question: String,
        answer: Answer,
        /// The person answered (`true`), or the ask's default applied.
        by_person: bool,
        /// A form's follow-up round, 2 or more.
        round: Option<u64>,
    },
    Unknown {
        kind: String,
        refs: Value,
    },
}

/// Only the two display fields of a mail notification, not its delivery references.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mail {
    pub count: u64,
    pub address: String,
}

fn mail(about: &Value) -> Option<Mail> {
    let count = about.get("count")?.as_u64()?;
    let address = about.get("address")?.as_str()?;
    if !(1..=9999).contains(&count)
        || !(1..=100).contains(&address.len())
        || !address.bytes().all(|b| b.is_ascii_graphic())
    {
        return None;
    }
    Some(Mail {
        count,
        address: address.to_owned(),
    })
}

/// What an ask was answered with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The chosen option's label.
    Option(String),
    /// The person's own words.
    Text(String),
    /// How many of a form's questions were answered.
    Form { answered: u64, total: u64 },
}

/// An `ask_answer` item's references, read strictly: an answer of no known
/// shape, an ask id that isn't one, an empty question or an unknown `by`
/// makes the item unreadable, and it is kept as an unfamiliar kind, which
/// draws prefrontal's own excerpt rather than a wrong answer.
fn ask_answer(refs: &Value) -> Result<WakeRefs, String> {
    let text = |key: &str| refs.get(key).and_then(Value::as_str);
    let ask = text("ask")
        .filter(|ask| ask.starts_with("ask_"))
        .ok_or("an ask answer with no ask id")?;
    let question = text("question")
        .filter(|question| !question.trim().is_empty())
        .ok_or("an ask answer with no question")?;
    let by_person = match text("by") {
        Some("person") => true,
        Some("default") => false,
        _ => return Err("an ask answer by no one this app knows".into()),
    };
    let answer = match refs.get("answer").and_then(Value::as_object) {
        Some(answer) if answer.len() == 1 => {
            let (key, value) = answer
                .iter()
                .next()
                .ok_or("an ask answer of no known shape")?;
            match (key.as_str(), value) {
                ("option", Value::String(label)) => Answer::Option(label.clone()),
                ("text", Value::String(words)) => Answer::Text(words.clone()),
                ("form", form) => match (
                    form.get("answered").and_then(Value::as_u64),
                    form.get("total").and_then(Value::as_u64),
                ) {
                    (Some(answered), Some(total)) if answered <= total => {
                        Answer::Form { answered, total }
                    }
                    _ => return Err("an ask answer with an unreadable form count".into()),
                },
                _ => return Err("an ask answer of no known shape".into()),
            }
        }
        _ => return Err("an ask answer of no known shape".into()),
    };
    let round = match refs.get("round") {
        None | Some(Value::Null) => None,
        Some(round) => Some(
            round
                .as_u64()
                .filter(|round| *round >= 2)
                .ok_or("an ask answer with an unreadable round")?,
        ),
    };
    Ok(WakeRefs::AskAnswer {
        ask: ask.into(),
        question: question.into(),
        answer,
        by_person,
        round,
    })
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", content = "refs", rename_all = "snake_case")]
enum KnownRefs {
    PeerMessage {
        id: String,
    },
    RoomPost {
        room: String,
        first_seq: u64,
        last_seq: u64,
    },
    WorkerQuestion {
        ask: String,
        task: String,
    },
    WorkResult {
        task: String,
        run: Option<String>,
        item: Option<String>,
    },
    SidekickAnswer {
        id: String,
    },
    ApprovalCard {
        id: String,
    },
    Notice {
        family: String,
        title: String,
    },
}

impl<'de> Deserialize<'de> for WakeRefs {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Raw {
            kind: String,
            refs: Value,
        }
        let raw = Raw::deserialize(d)?;
        if raw.kind == "notice"
            && let Some(about) = raw.refs.get("about")
            && about.get("kind").and_then(Value::as_str) == Some("mail")
        {
            return Ok(Self::Mail(mail(about)));
        }
        if raw.kind == "ask_answer" {
            return Ok(ask_answer(&raw.refs).unwrap_or(Self::Unknown {
                kind: raw.kind,
                refs: raw.refs,
            }));
        }
        if !matches!(
            raw.kind.as_str(),
            "peer_message"
                | "room_post"
                | "worker_question"
                | "work_result"
                | "sidekick_answer"
                | "approval_card"
                | "notice"
        ) {
            return Ok(Self::Unknown {
                kind: raw.kind,
                refs: raw.refs,
            });
        }
        let known: KnownRefs = serde_json::from_value(json!({"kind": raw.kind, "refs": raw.refs}))
            .map_err(serde::de::Error::custom)?;
        Ok(match known {
            KnownRefs::PeerMessage { id } => Self::PeerMessage { id },
            KnownRefs::RoomPost {
                room,
                first_seq,
                last_seq,
            } => Self::RoomPost {
                room,
                first_seq,
                last_seq,
            },
            KnownRefs::WorkerQuestion { ask, task } => Self::WorkerQuestion { ask, task },
            KnownRefs::WorkResult { task, run, item } => Self::WorkResult { task, run, item },
            KnownRefs::SidekickAnswer { id } => Self::SidekickAnswer { id },
            KnownRefs::ApprovalCard { id } => Self::ApprovalCard { id },
            KnownRefs::Notice { family, title } => Self::Notice { family, title },
        })
    }
}

impl Serialize for WakeRefs {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::PeerMessage { id } => KnownRefs::PeerMessage { id: id.clone() }.serialize(s),
            Self::RoomPost {
                room,
                first_seq,
                last_seq,
            } => KnownRefs::RoomPost {
                room: room.clone(),
                first_seq: *first_seq,
                last_seq: *last_seq,
            }
            .serialize(s),
            Self::WorkerQuestion { ask, task } => KnownRefs::WorkerQuestion {
                ask: ask.clone(),
                task: task.clone(),
            }
            .serialize(s),
            Self::WorkResult { task, run, item } => KnownRefs::WorkResult {
                task: task.clone(),
                run: run.clone(),
                item: item.clone(),
            }
            .serialize(s),
            Self::SidekickAnswer { id } => {
                KnownRefs::SidekickAnswer { id: id.clone() }.serialize(s)
            }
            Self::ApprovalCard { id } => KnownRefs::ApprovalCard { id: id.clone() }.serialize(s),
            Self::Mail(details) => {
                let about = match details {
                    Some(mail) => {
                        json!({"kind":"mail", "count":mail.count, "address":mail.address})
                    }
                    None => json!({"kind":"mail"}),
                };
                json!({"kind":"notice", "refs":{"about":about}}).serialize(s)
            }
            Self::Notice { family, title } => KnownRefs::Notice {
                family: family.clone(),
                title: title.clone(),
            }
            .serialize(s),
            Self::AskAnswer {
                ask,
                question,
                answer,
                by_person,
                round,
            } => {
                let answer = match answer {
                    Answer::Option(label) => json!({"option": label}),
                    Answer::Text(words) => json!({"text": words}),
                    Answer::Form { answered, total } => {
                        json!({"form": {"answered": answered, "total": total}})
                    }
                };
                let mut refs = json!({
                    "ask": ask,
                    "question": question,
                    "answer": answer,
                    "by": if *by_person { "person" } else { "default" },
                });
                if let Some(round) = round
                    && let Some(refs) = refs.as_object_mut()
                {
                    refs.insert("round".into(), json!(round));
                }
                json!({"kind": "ask_answer", "refs": refs}).serialize(s)
            }
            Self::Unknown { kind, refs } => json!({"kind": kind, "refs": refs}).serialize(s),
        }
    }
}

/// The records in a recorded reply that has those of a chat, by message. The
/// tests of what a wake says and opens read those. One that can't be read is left out.
#[cfg(any(test, feature = "test-support"))]
pub fn decode(body: &[u8]) -> Result<HashMap<String, WakeRecord>, String> {
    decode_each(body, "messages")
}

/// The modules' own notices beside them, by message.
#[cfg(any(test, feature = "test-support"))]
pub fn decode_notices(
    body: &[u8],
) -> Result<HashMap<String, super::notices::NoticeRecord>, String> {
    decode_each(body, "notices")
}

#[cfg(any(test, feature = "test-support"))]
fn decode_each<T: serde::de::DeserializeOwned>(
    body: &[u8],
    of: &str,
) -> Result<HashMap<String, T>, String> {
    let reply: Value = super::decode(body).map_err(|error| error.to_string())?;
    let records = reply
        .get(of)
        .and_then(Value::as_object)
        .ok_or("the reply has no records")?;
    Ok(records
        .iter()
        .filter_map(|(message, record)| {
            let record = serde_json::from_value(record.clone()).ok()?;
            Some((message.clone(), record))
        })
        .collect())
}

/// A recorded wake reply, for the tests of whoever reads or shows one.
#[cfg(any(test, feature = "test-support"))]
#[track_caller]
#[allow(clippy::expect_used, reason = "only tests load this recording")]
pub fn sample(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/fixtures/phone-reader-wake-records-v1/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("the requested wake recording exists and is readable")
}

#[cfg(test)]
#[path = "../tests/unit/wake/tests.rs"]
mod tests;
