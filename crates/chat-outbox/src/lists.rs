//! What a chat or a room shows of the person's messages, as the computer writes it.

use serde_json::{Map, Value};

use crate::causes::Causes;
use crate::events::Millis;
use crate::names::{Address, MessageId, Room};
use crate::shown::{ForNow, NotBack, PausedBy};

/// What a computer's list of a chat says of the person's messages.
///
/// Chat Views serves a chat as one list of entries, and a message is an entry in it from the moment at which the computer
/// takes it. The entry has the message's id for its name. So whoever holds the list hands on what it says of each message that
/// the outbox has for this chat, and again whenever that changes.
///
/// **A message that isn't named here is one that nobody has said anything about.** That the list on the device lacks an entry
/// means nothing: the device holds only a part of the chat, and it may be behind. To know it, the computer has to be asked for
/// the message by its id (`session.chat_read` with `ids`):
///
/// - for each message for this chat's Fonso that has a [`went_to`](crate::Message::went_to), also when that is the place where the
///   Fonso was before;
/// - when the list is up to date at its end and has no entry for it, once for each time that the list's watch is opened;
/// - also for one that was refused. Somebody may have taken it back on another device while this app was closed, and the watch
///   tells nothing of withdrawals from before.
///
/// Only what the computer has said counts. A copy that the device has kept of the list says how a message stood back then, and
/// that isn't to be handed on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatShows {
    /// The chat.
    pub chat: Address,
    /// The messages, each by its `clientMessageId`, and how it stands.
    pub messages: Vec<(MessageId, Shows)>,
}

/// How one message of the person stands in the computer's list of its chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shows {
    /// The Fonso has it. The outbox lets go of its words, because the chat has them from now on.
    Arrived,
    /// The computer has taken it, and it waits for its turn.
    Waits {
        /// What the computer says that it waits for.
        awaits: Option<Awaits>,
    },
    /// It has ended without reaching the Fonso, and why. The entry stays in the list on all devices until somebody takes it back
    /// with `session.chat_take_back` or replaces it with a guarded retry. To decide whether to take it back, whoever
    /// shows the chat uses [`crate::Outbox::settled_ids`], not disappearance from the outbox alone.
    Refused(Unsent),
    /// It was passed on, and nobody can say whether it ran.
    Unknown,
    /// Somebody has taken it back. The outbox lets go of it, unless the person has asked for its words here: then they stay, see
    /// [`Why::TakenBack`](crate::Why::TakenBack).
    TakenBack,
    /// The computer was asked for it by its id and has never had it. What was [`Taken`](crate::State::Taken) is let go: the
    /// computer has forgotten it for good. What has stopped as [`MayHaveArrived`](crate::Why::MayHaveArrived) becomes
    /// [`NotDelivered`](crate::Why::NotDelivered), and the person may send it again; it never goes by itself.
    ///
    /// All this only when the message has left through the door of this very chat. One that was taken at the place where its Fonso was
    /// before stops as [`MayHaveArrived`](crate::Why::MayHaveArrived), because nobody can be asked about it any more.
    NeverSeen,
    /// A word that this version doesn't know. The computer has the message, and that's all.
    Other,
}

/// The [`party`](Awaits::party) of a post that waits for the place where shared rooms come together.
pub const ROOMS_HUB: &str = "rooms_hub";

/// What a message waits for on the computer. All words are the computer's, and new ones can come at any time. Only the
/// party of a post is this crate's: [`ROOMS_HUB`], with the word of the room as the reason.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Awaits {
    /// Who ends the wait, for example `runner`.
    pub party: String,
    /// Why, for example `runner_restart`.
    pub reason: String,
    /// Since when, in Unix milliseconds.
    pub since: Option<Millis>,
    /// When the computer gives up, in Unix milliseconds.
    pub deadline: Option<Millis>,
    /// When the computer tries again, in Unix milliseconds.
    pub next: Option<Millis>,
    /// The published pool reset, in Unix milliseconds. It is not a retry time.
    pub account_reset_at_ms: Option<Millis>,
    /// A wait that lasts until somebody does something, not until the `held` time.
    pub without_end: Option<WithoutEnd>,
}

/// A chat's reason to keep a message without a countdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WithoutEnd {
    /// The person has put the Fonso to sleep.
    Asleep,
    /// The same wait can happen before the computer has taken the message.
    Refusal(ForNow),
}

/// Why a message has ended without reaching the Fonso. All words are the computer's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unsent {
    /// Why it ended, for example `handover_failed`.
    pub reason: Option<String>,
    /// The code with which its turn ended, for example `account_limit_exhausted`.
    pub runner_code: Option<String>,
    /// More about the reason.
    pub cause: Option<String>,
    /// The folder that it's about, when it's named.
    pub path: Option<String>,
    /// The provider and the model that it's about, when both are named.
    pub model: Option<(String, String)>,
    /// How long after [`ended_at`](Self::ended_at) it may go again.
    pub retry_after: Option<Millis>,
    /// When it ended, by the computer's clock.
    pub ended_at: Option<Millis>,
    /// The published pool reset, in Unix milliseconds. It is not a retry time.
    pub account_reset_at_ms: Option<Millis>,
    /// What the computer has given as the reasons.
    pub causes: Option<Causes>,
    /// The person has answered no to the card about its cost.
    pub cost_declined: bool,
}

/// What an answer of a computer shows of a room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomShows {
    /// The room.
    pub room: Room,
    /// The `eventId` of each event that is shown.
    pub events: Vec<String>,
    /// The `sendId` in the `body` of each post that is shown and has one: the id under which this device, or another one, has
    /// sent it. A shared room has the same posts on each of its computers. So these end the wait of a post whose own
    /// computer never said what became of it, whichever computer it is that shows them.
    pub posts: Vec<MessageId>,
    /// The moment of the oldest event that the app holds of this room, by the computer's clock. `None` if it holds none, or
    /// doesn't know the moment.
    pub oldest: Option<Millis>,
    /// The person's posts that are under way or refused.
    pub waiting: Option<WaitingPosts>,
}

/// The person's posts that a room has taken and doesn't show yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaitingPosts {
    /// All of the list could be read. Only such a list says that a post isn't in it.
    pub is_whole: bool,
    /// The entries. Other things that are under way in the room, such as invitations, aren't among them.
    pub entries: Vec<WaitingPost>,
}

/// An entry of [`WaitingPosts`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingPost {
    /// The id under which it was sent.
    pub id: MessageId,
    /// The id that the event has, or will have, in the room.
    pub event: Option<String>,
    /// How it stands.
    pub state: PostState,
}

/// How a post in the list stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PostState {
    /// It's on its way into the room.
    Sending {
        /// What the computer says that it waits for, for example `unreachable`.
        waiting: Option<String>,
    },
    /// The room has refused it.
    Rejected {
        /// Why, for example `rate_limited`.
        reason: Option<String>,
    },
    /// A word that this version doesn't know.
    Other,
}

impl Shows {
    /// Reads how a message stands from its entry: the entry's `state` as it is on the wire, empty when it has none, and its
    /// `content`.
    pub fn read(state: &str, content: &Map<String, Value>) -> Self {
        match state {
            "" | "settled" => Self::Arrived,
            "waiting" => Self::Waits {
                awaits: content
                    .get("awaits")
                    .and_then(Value::as_object)
                    .map(|entry| awaits(entry, content.get("held").is_none_or(Value::is_null))),
            },
            "refused"
                if content.get("state").and_then(Value::as_str) == Some("unsent")
                    && ["reason", "runnerCode"]
                        .iter()
                        .all(|key| content.get(*key).is_none_or(Value::is_string)) =>
            {
                Self::Refused(Unsent {
                    reason: text(content, "reason"),
                    runner_code: text(content, "runnerCode"),
                    cause: text(content, "cause"),
                    path: text(content, "path"),
                    model: detail(content).and_then(model),
                    causes: detail(content).and_then(Causes::of),
                    retry_after: number(content, "retryAfterMs"),
                    ended_at: number(content, "endedAtMs"),
                    account_reset_at_ms: refused_account_reset(content),
                    cost_declined: service_answers::cost_was_declined(
                        ["reason", "runnerCode"].map(|key| content.get(key)?.as_str()),
                        content.get("detail"),
                    ),
                })
            }
            "unknown" | "refused" => Self::Unknown,
            "withdrawn" => Self::TakenBack,
            _ => Self::Other,
        }
    }
}

impl WaitingPosts {
    /// Reads the posts in `pending` out of a room's page or a notice of its watch: the whole answer, or only what is in
    /// its `result`.
    ///
    /// The list is absent when it's empty. So only an answer of a kind that carries it may be read here. An entry that
    /// can't be read costs only this entry, but then the list doesn't count as whole.
    pub fn read(answer: &str) -> Self {
        let Some(answer) = object(answer) else {
            return Self::default();
        };
        let (entries, all_read) = entries(answer.get("pending"), |entry| {
            if text(entry, "kind")? != "post" {
                return Some(None);
            }
            // Older apps send without an id. Such a post isn't one of ours.
            let Some(id) = text(entry, "sendId") else {
                return Some(None);
            };
            let state = match text(entry, "state")?.as_str() {
                "sending" => PostState::Sending {
                    waiting: text(entry, "waiting"),
                },
                "rejected" => PostState::Rejected {
                    reason: text(entry, "reason"),
                },
                _ => PostState::Other,
            };
            Some(Some(WaitingPost {
                id: MessageId::new(id),
                event: text(entry, "eventId"),
                state,
            }))
        });
        Self {
            is_whole: all_read,
            entries,
        }
    }
}

fn detail(content: &Map<String, Value>) -> Option<&Map<String, Value>> {
    content.get("detail").and_then(Value::as_object)
}

/// The provider's id and the model's. One without the other doesn't say which model it is.
pub(crate) fn model(detail: &Map<String, Value>) -> Option<(String, String)> {
    let named = |name| text(detail, name).filter(|id| !id.is_empty());
    named("provider").zip(named("model"))
}

pub(crate) fn refused_account_reset(detail: &Map<String, Value>) -> Option<Millis> {
    match detail.get("runnerCode")?.as_str()? {
        "account_selection_refused" | "account_limit_exhausted" => pool_time(detail),
        _ => None,
    }
}

fn pool_time(entry: &Map<String, Value>) -> Option<Millis> {
    let (at_ms, _) = service_answers::proved_reset(entry.get("poolReset"), None)?;
    Some(at_ms)
}

fn awaits(entry: &Map<String, Value>, not_held: bool) -> Awaits {
    let cause = text(entry, "cause");
    let reason = text(entry, "reason").unwrap_or_default();
    let party = text(entry, "party").unwrap_or_default();
    let account_reset_at_ms = if not_held
        && party == "runner"
        && matches!(reason.as_str(), "account_limit" | "account_free")
    {
        pool_time(entry)
    } else {
        None
    };
    let refusal = |why| Some(WithoutEnd::Refusal(why));
    let without_end = match (reason.as_str(), cause.as_deref()) {
        ("agent_asleep", None) => Some(WithoutEnd::Asleep),
        ("key_unavailable", None) => refusal(ForNow::VaultNotOpen),
        (
            "session_restoring",
            None | Some("restoring" | "needs_folder" | "still_used" | "failing"),
        ) => {
            let reason = NotBack::of(cause.as_deref());
            let path = (reason == NotBack::NeedsFolder)
                .then(|| text(entry, "path"))
                .flatten();
            refusal(ForNow::Restoring { reason, path })
        }
        (
            "run_paused",
            Some("auth_required" | "spend_limit" | "spend_check" | "tool_held" | "account_limit"),
        ) => refusal(ForNow::ReplyPaused(PausedBy::of(cause))),
        _ => None,
    }
    .filter(|_| {
        entry
            .get("cause")
            .is_none_or(|cause| cause.is_string() || cause.is_null())
    });
    Awaits {
        party,
        reason,
        since: number(entry, "sinceMs"),
        deadline: without_end
            .is_none()
            .then(|| number(entry, "deadlineMs"))
            .flatten(),
        next: without_end
            .is_none()
            .then(|| number(entry, "nextMs"))
            .flatten(),
        account_reset_at_ms,
        without_end,
    }
}

/// Reads each entry. `None` from `read` is one that can't be read, and `Some(None)` one that isn't meant here.
fn entries<T>(
    list: Option<&Value>,
    read: impl Fn(&Map<String, Value>) -> Option<Option<T>>,
) -> (Vec<T>, bool) {
    let list = match list {
        None | Some(Value::Null) => return (Vec::new(), true),
        Some(Value::Array(list)) => list,
        Some(_) => return (Vec::new(), false),
    };
    let mut all_read = true;
    let mut entries = Vec::with_capacity(list.len());
    for entry in list {
        match entry.as_object().and_then(&read) {
            Some(entry) => entries.extend(entry),
            None => all_read = false,
        }
    }
    (entries, all_read)
}

/// The object in this JSON, without the envelope `{"result": …}` of an answer.
pub(crate) fn object(json: &str) -> Option<Map<String, Value>> {
    let Ok(Value::Object(mut object)) = serde_json::from_str(json) else {
        return None;
    };
    match object.remove("result") {
        None => Some(object),
        Some(Value::Object(result)) => Some(result),
        Some(_) => None,
    }
}

pub(crate) fn text(object: &Map<String, Value>, name: &str) -> Option<String> {
    object.get(name)?.as_str().map(str::to_owned)
}

pub(crate) fn number(object: &Map<String, Value>, name: &str) -> Option<Millis> {
    let value = object.get(name)?;
    let large = || value.as_u64().map(|_| Millis::MAX);
    value.as_i64().or_else(large)
}
