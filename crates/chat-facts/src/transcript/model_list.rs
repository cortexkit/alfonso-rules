//! What a chat says while CortexKit's list of AI models can't be used.
//!
//! CortexKit can withdraw its list of AI models when it no longer trusts it,
//! and no Alfonso can start a model step until there is a verified list
//! again. Occipital then sends the code [`WITHDRAWN`] with a refused
//! message, a message it gives back, and a reply stopped between two steps.
//! An optional `cause` tells the cases apart. The Alfonso phone app uses the
//! same sentences.

use chat_words::{Filling, Language, Of, Where, facts, name, text};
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
pub fn computer_label(name: Option<&str>, paired: bool, language: Language) -> String {
    name.map(str::trim)
        .filter(|name| !name.is_empty())
        .map_or_else(
            || {
                text(&if paired {
                    facts::computer_other_start(language)
                } else {
                    facts::computer_this_start(language)
                })
            },
            str::to_owned,
        )
}

/// What a sentence that doesn't begin with it calls the same computer. The one the
/// app runs on is always "this computer" there, also when its name is known: the
/// person sits at it.
pub fn computer_within(name: Option<&str>, paired: bool, language: Language) -> String {
    if !paired {
        return text(&facts::computer_this_within(language));
    }
    name.map(str::trim)
        .filter(|name| !name.is_empty())
        .map_or_else(
            || text(&facts::computer_other_within(language)),
            str::to_owned,
        )
}

/// The same computer for a sentence that has a form of its own for "this computer"
/// and one for a computer without a name. `within` is what [`computer_within`] said
/// in the same language, or None when the app can't say which computer it is.
pub fn computer_where(within: Option<&str>, language: Language) -> Where {
    let within = within.map(str::trim);
    if within == Some(&*text(&facts::computer_this_within(language))) {
        return Where::Here;
    }
    let unnamed = text(&facts::computer_other_within(language));
    let name = within.filter(|name| *name != unnamed);
    let name = name.and_then(|name| Filling::name(name, Of::Computer, None));
    Where::On(name.unwrap_or_else(|| {
        let at_start = text(&facts::computer_other_start(language));
        Filling::unnamed(&unnamed, &at_start)
    }))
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
    pub fn waiting(self, computer: &str, language: Language) -> Option<String> {
        Some(text(&match self {
            Self::Withdrawn => facts::model_list_withdrawn(language),
            Self::Unchecked => facts::model_list_waiting(language, name(computer, Of::Computer)),
            Self::Replaced => return None,
        }))
    }

    /// Why a message was given back unsent, when `computer` serves its chat.
    pub fn given_back(self, computer: &str, language: Language) -> String {
        text(&match self {
            Self::Withdrawn => facts::model_list_withdrawn(language),
            Self::Unchecked => facts::model_list_not_sent(language, name(computer, Of::Computer)),
            Self::Replaced => facts::model_list_changed_before_send(language),
        })
    }

    /// Why a reply stopped between two steps, when `computer` serves its
    /// chat.
    fn stopped(self, computer: &str, language: Language) -> String {
        text(&match self {
            Self::Withdrawn => facts::model_list_run_stopped(language),
            Self::Unchecked => {
                facts::model_list_run_unchecked(language, name(computer, Of::Computer))
            }
            Self::Replaced => facts::model_list_run_replaced(language),
        })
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
    pub(super) fn model_list_stop(&self, computer: &str, language: Language) -> Option<String> {
        let error = self.error.as_ref().filter(|_| self.state == "error")?;
        (error.provider_code.as_deref() == Some(WITHDRAWN)).then(|| {
            ModelList::of(error.cause.as_deref()).map_or_else(
                || text(&facts::run_temporary_failure(language)),
                |list| list.stopped(computer, language),
            )
        })
    }
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/model_list/tests.rs"]
mod tests;
