use occipital_chat_list::{Entry, State};
use serde::Deserialize;
use serde_json::{Map, Value};

use super::{Awaits, ModelGone, VAULT_UNAVAILABLE, account_limit, optional_awaits};

/// When the hold began and when Occipital gives up, in epoch milliseconds.
#[cfg_attr(feature = "samples", derive(serde::Serialize))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HoldWindow {
    pub since_ms: i64,
    pub until_ms: i64,
}

/// One of the sends Occipital lists in `queuedSends`: one still waiting, or
/// one that ended without being delivered. An ended one stays listed for 48
/// hours, so a send refused when its turn came is never lost without a word.
#[cfg_attr(feature = "samples", derive(serde::Serialize))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QueuedSend {
    /// The id the app sent the message with.
    pub client_message_id: String,
    /// `queued` while it waits for the agent, `unsent` once it ended
    /// undelivered, `unknown` once the runner handed it on but can't confirm
    /// it ran. Open: a state this app doesn't know is none of these.
    pub state: String,
    /// Absent when the send isn't held, including on older replies.
    #[serde(default)]
    pub held: Option<HoldWindow>,
    /// Older readers and ordinary queues omit the wait. An unreadable wait
    /// is ignored so the send's queue or delivery status can still show.
    #[serde(default, deserialize_with = "optional_awaits")]
    pub awaits: Option<Awaits>,
    /// On `unsent`: why it ended, such as `error` or `hold_expired`. Open.
    pub reason: Option<String>,
    /// On `unsent`: when it ended, in milliseconds since the epoch.
    pub ended_at_ms: Option<i64>,
    /// The code the runner ended the send's turn with, when the runner
    /// contract names it, such as `account_limit_exhausted`.
    pub runner_code: Option<String>,
    /// On `account_limit_exhausted` or `account_selection_refused`: how many
    /// milliseconds after `ended_at_ms` the words may go again.
    pub retry_after_ms: Option<u64>,
    /// Routing's account-reset snapshot on an account-limit refusal; for a
    /// send still waiting, see [`Awaits::pool_reset`]. Kept as sent.
    #[serde(
        default,
        deserialize_with = "account_limit::pool_member",
        skip_serializing_if = "Option::is_none"
    )]
    pub pool_reset: Option<Value>,
    /// On reason `host_refused`: why the agent's host refused it, one of the
    /// runner contract's named causes (`phone-reader-send-host-refused-v1`).
    /// Absent when the host named none this app's host knows. On runner code
    /// `catalog_withdrawn`: what is wrong with the list of AI models, absent
    /// when it is withdrawn ([`super::ModelList`]).
    pub cause: Option<String>,
    /// On cause [`FOLDER_GONE`]: the folder that the chat works in, where the runner has named it. Never guessed from other words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// What else the runner said of the end, by its code: the model that is
    /// gone ([`ModelGone`]). Most ends have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
}

/// The cause a runner gives when the folder its chat works in isn't there.
/// It took nothing, so the message can go again once the folder is back.
pub const FOLDER_GONE: &str = "workdir_missing";

/// Why a message wasn't taken when its chat's folder is gone. `path` is that
/// folder, where the refusal names it.
pub fn folder_gone(path: Option<&str>, language: chat_words::Language) -> String {
    use chat_words::{Filling, Of, facts, text};
    let path = path.and_then(|path| Filling::name(path, Of::Address, None));
    text(&facts::send_folder_gone(language, path))
}

/// The members of a queued send that the entry of a message in the chat's
/// list has too, under the same names.
const ON_AN_ENTRY: [&str; 10] = [
    "held",
    "awaits",
    "reason",
    "endedAtMs",
    "runnerCode",
    "retryAfterMs",
    "poolReset",
    "cause",
    "path",
    "detail",
];

impl QueuedSend {
    /// What the entry of a message in the chat's list says of its way to the
    /// Fonso, in the form this app already has rules for. `None` for one that
    /// is neither waiting nor ended without being delivered.
    ///
    /// The entry's own state counts, never a member. If a member can't be
    /// read, that the message waits or was refused still holds, so then the
    /// state is given alone.
    pub fn of_entry(entry: &Entry) -> Option<Self> {
        let state = match entry.state {
            State::Waiting => "queued",
            State::Refused => "unsent",
            State::Unknown => "unknown",
            _ => return None,
        };
        let read = |members: &[&str]| {
            let mut row: Map<String, Value> = members
                .iter()
                .filter_map(|name| Some((name.to_string(), entry.content.get(*name)?.clone())))
                .collect();
            row.insert("clientMessageId".into(), entry.id.as_str().into());
            row.insert("state".into(), state.into());
            serde_json::from_value(Value::Object(row)).ok()
        };
        read(&ON_AN_ENTRY).or_else(|| read(&[]))
    }

    /// The send ended because the Fonso's model can't answer any more.
    pub fn model_gone(&self) -> Option<ModelGone> {
        ModelGone::of(self.runner_code.as_deref(), self.detail.as_ref())
    }

    /// A program switched off while the message waited ends the run with
    /// a general provider error. That code alone says nothing about setup.
    pub fn program_switched_off(&self) -> bool {
        self.unsent()
            && self.cause.as_deref() == Some("switched_off")
            && match self.runner_code.as_deref() {
                Some("harness_broken") => true,
                Some("provider_error") => self.reason.as_deref() == Some("host_unavailable"),
                _ => false,
            }
    }

    pub fn held(&self) -> bool {
        self.state == "queued" && self.held.is_some()
    }

    pub fn runner_queued(&self) -> bool {
        self.state == "queued" && self.held.is_none()
    }

    /// What a message says that stays until its Fonso, called `whose`, wakes from
    /// a sleep that the person chose. Its hold has an end that moves on for as
    /// long as the sleep lasts, so no time is said.
    pub fn sleep_words(&self, whose: &str, language: chat_words::Language) -> Option<String> {
        use chat_words::{Of, facts, name, text};
        let wait = self.awaits.as_ref().filter(|_| self.state == "queued")?;
        (wait.reason.as_deref() == Some("agent_asleep")).then(|| {
            text(&facts::send_waits_for_wake(
                language,
                name(whose, Of::Fonso),
            ))
        })
    }

    /// What the runner waits for before it begins with the message, where that
    /// is something else than the turn before it.
    pub fn wait_words(&self, language: chat_words::Language) -> Option<String> {
        use chat_words::{facts, text};
        let runners = |wait: &&Awaits| self.runner_queued() && wait.party == "runner";
        let wait = self.awaits.as_ref().filter(runners)?;
        Some(text(&match wait.reason.as_deref()? {
            "runner_restart" => facts::send_waits_for_runner(language),
            VAULT_UNAVAILABLE => facts::send_waits_for_vault(language),
            _ => return None,
        }))
    }

    /// Whether the send ended without being delivered.
    pub fn unsent(&self) -> bool {
        self.state == "unsent"
    }

    /// Whether the runner handed it on but can't confirm it ran. It is
    /// never sent again, by Occipital or by this app.
    pub fn unconfirmed(&self) -> bool {
        self.state == "unknown"
    }
}
