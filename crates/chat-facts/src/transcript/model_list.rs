//! What a chat says while CortexKit's list of AI models can't be used.
//!
//! CortexKit can withdraw its list of AI models when it no longer trusts it,
//! and no Alfonso can start a model step until there is a verified list
//! again. Occipital then sends the code [`WITHDRAWN`] with a refused
//! message, a message it gives back, and a reply stopped between two steps.
//! An optional `cause` tells the cases apart. The Alfonso phone app uses the
//! same sentences.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{LastRun, QueuedSend};

/// The code Occipital sends for every one of these cases.
pub const WITHDRAWN: &str = "catalog_withdrawn";

/// What is wrong with the list of AI models, by the `cause` beside the code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelList {
    /// No cause is named: CortexKit has withdrawn the list.
    Withdrawn,
    /// The computer can't check the list, or trusts it again and hasn't read
    /// it yet.
    Unchecked,
    /// The list was replaced by a trusted one, so a new message works at
    /// once. A stopped reply says so, and a message that waited meanwhile.
    Replaced,
}

/// What a chat's lines call the computer that serves it: its `name`, or a
/// plain description when the name isn't known. `paired` says it is one of
/// the person's other computers rather than the one the app runs on.
pub fn computer_label(name: Option<&str>, paired: bool) -> &str {
    name.map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(if paired {
            "The other computer"
        } else {
            "This computer"
        })
}

/// What a sentence that doesn't begin with it calls the same computer. The one the
/// app runs on is always "this computer" there, also when its name is known: the
/// person sits at it.
pub fn computer_within(name: Option<&str>, paired: bool) -> &str {
    if !paired {
        return "this computer";
    }
    name.map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("the other computer")
}

impl ModelList {
    /// What `cause` says is wrong; none for a cause this app doesn't know,
    /// which must never read as withdrawn.
    pub fn of(cause: Option<&str>) -> Option<Self> {
        match cause {
            None => Some(Self::Withdrawn),
            Some("trust_record_unreadable" | "model_list_refresh_failed") => Some(Self::Unchecked),
            Some("model_list_replaced") => Some(Self::Replaced),
            Some(_) => None,
        }
    }

    /// What a refused send says is wrong, from its refusal's `detail`.
    pub fn of_refusal(detail: Option<&Value>) -> Option<Self> {
        match detail.and_then(|detail| detail.get("cause")) {
            None | Some(Value::Null) => Self::of(None),
            // A cause that isn't text is one this app doesn't know.
            Some(cause) => Self::of(Some(cause.as_str().unwrap_or_default())),
        }
        .filter(|list| *list != Self::Replaced)
    }

    /// Why a message waits, when `computer` serves its chat. How long the
    /// app keeps trying follows it. None for a list that was replaced, which
    /// keeps nothing waiting.
    pub fn waiting(self, computer: &str) -> Option<String> {
        match self {
            Self::Withdrawn => Some("CortexKit no longer trusts its list of AI models.".into()),
            Self::Unchecked => Some(format!(
                "{computer} can\u{2019}t check the list of AI models right now."
            )),
            Self::Replaced => None,
        }
    }

    /// Why a message was given back unsent, when `computer` serves its chat.
    pub fn given_back(self, computer: &str) -> String {
        match self {
            Self::Withdrawn => "CortexKit no longer trusts its list of AI models.".into(),
            Self::Unchecked => format!("{computer} couldn\u{2019}t check the list of AI models."),
            Self::Replaced => "The list of AI models changed before this message was sent.".into(),
        }
    }

    /// Why a reply stopped between two steps, when `computer` serves its
    /// chat.
    fn stopped(self, computer: &str) -> String {
        match self {
            Self::Withdrawn => {
                "The reply stopped: CortexKit no longer trusts its list of AI models.".into()
            }
            Self::Unchecked => format!(
                "The reply stopped: {computer} couldn\u{2019}t check the list of AI models."
            ),
            Self::Replaced => "The reply stopped because the list of AI models changed. Send a \
                               message to continue."
                .into(),
        }
    }
}

impl QueuedSend {
    /// Whether it was given back because the list of AI models can't be
    /// used.
    pub fn model_list_withdrawn(&self) -> bool {
        self.unsent()
            && [&self.runner_code, &self.reason]
                .into_iter()
                .any(|code| code.as_deref() == Some(WITHDRAWN))
    }

    /// What is wrong with the list of AI models, for a send given back for
    /// that; none for any other send and for a cause this app doesn't know.
    pub fn model_list(&self) -> Option<ModelList> {
        self.model_list_withdrawn()
            .then(|| ModelList::of(self.cause.as_deref()))
            .flatten()
    }
}

impl LastRun {
    /// The line for a reply that stopped between two steps because the list
    /// of AI models couldn't be used. Earlier steps ran, so it never says
    /// that sending the person's message again may work. A cause this app
    /// doesn't know reads as any temporary error does.
    pub(super) fn model_list_stop(&self, computer: &str) -> Option<String> {
        let error = self.error.as_ref().filter(|_| self.state == "error")?;
        (error.provider_code.as_deref() == Some(WITHDRAWN)).then(|| {
            ModelList::of(error.cause.as_deref()).map_or_else(
                || super::ending::TEMPORARY_FAILURE.into(),
                |list| list.stopped(computer),
            )
        })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/model_list/tests.rs"]
mod tests;
