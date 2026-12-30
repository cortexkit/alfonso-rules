//! The older messages of a chat can't be read, though they are there.
//!
//! Somebody can undo an update of CortexKit on a computer. A chat there may then
//! have messages that only the newer version can read. Chat Views serves the
//! messages below them as always, and says in the chat's own entry that there
//! are others above. Where even the newest message is such a one, it refuses to
//! read the chat, for the same reason.

use chat_words::{Language, Where, list, text};
use serde_json::{Map, Value};
use subc_protocol::ErrorBody;

/// The one cause that is known to end with an update.
const NEEDS_UPDATE: &str = "sealed_history_not_requested";

/// Why the messages above the oldest one of a chat can't be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OlderUnavailable {
    /// Only a newer version of CortexKit can read them.
    NeedsUpdate,
    /// Any other cause, also one that this version doesn't know or that wasn't
    /// sent. Nobody knows what would help, so the words give no advice.
    Other,
}

impl OlderUnavailable {
    /// What the chat's own entry says, by its `content`. None where it says
    /// nothing about older messages.
    ///
    /// The member is only sent while there are such messages. So one in a form
    /// that this version can't read still says that they are there.
    pub fn of_chat(content: &Map<String, Value>) -> Option<Self> {
        let said = content.get("olderUnavailable");
        said.filter(|said| !said.is_null()).map(Self::of)
    }

    /// What a member or a refusal's detail says with its `cause`.
    fn of(said: &Value) -> Self {
        match said.get("cause").and_then(Value::as_str) {
            Some(NEEDS_UPDATE) => Self::NeedsUpdate,
            _ => Self::Other,
        }
    }

    /// The line above the oldest message. `computer` is where the chat lives
    /// ([`computer_where`](super::computer_where)).
    pub fn words(self, computer: Where, language: Language) -> String {
        text(&match self {
            Self::NeedsUpdate => list::older_need_update(language, computer),
            Self::Other => list::older_unavailable(language),
        })
    }
}

/// Whether a chat was refused because only a newer version of CortexKit can read
/// it, its newest message included. A refusal with any other cause isn't told
/// apart from others of its code.
pub fn chat_needs_update(refusal: &ErrorBody) -> bool {
    let detail = refusal.detail.as_ref();
    refusal.code == "provider_unavailable"
        && detail.map(OlderUnavailable::of) == Some(OlderUnavailable::NeedsUpdate)
}

/// What stands in the place of such a chat. `computer` is where it lives.
pub fn chat_needs_update_words(computer: Where, language: Language) -> String {
    text(&list::chat_needs_update(language, computer))
}

#[cfg(test)]
#[path = "../../tests/unit/transcript/older_unavailable/tests.rs"]
mod tests;
