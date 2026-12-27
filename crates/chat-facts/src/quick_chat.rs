//! A quick session's chat, kept apart from every other chat.
//!
//! A quick session is a chat a person starts from the rail's Sessions list,
//! with no Alfonso behind it. Two computers can each hold a session with the
//! same harness and session id, and an ordinary chat read by that same pair
//! is yet another chat. So a quick session's chat is known by the computer
//! that owns it together with the exact runner, harness and session its
//! decoded open receipt or list row names ([`QuickChatKey`]), never by the
//! pair alone.

use crate::transcript::Key;

/// A decoded open receipt or list row of a quick session, which alone names
/// a [`QuickChatKey`].
pub trait ChatRow {
    /// The service's id of the computer the row came from.
    fn computer(&self) -> &str;
    fn runner(&self) -> &str;
    fn harness(&self) -> &str;
    fn session(&self) -> &str;
}

/// A quick session's chat: the computer that owns it, by the service's
/// computer id, and the runner, harness and session its row names, exactly
/// as the row gave them.
///
/// It is made only from a decoded row ([`Self::of_row`]), or read back from
/// this app's own saved copy of such a chat. Nothing else (the model picked
/// now, an Alfonso's binding, another computer's row) can name one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QuickChatKey {
    computer: String,
    runner: String,
    harness: String,
    session: String,
}

impl QuickChatKey {
    /// The chat a decoded open receipt or list row names, on the computer
    /// the row names. The caller has already checked that the row came from
    /// that computer's own link.
    pub fn of_row(row: &impl ChatRow) -> Self {
        Self {
            computer: row.computer().to_owned(),
            runner: row.runner().to_owned(),
            harness: row.harness().to_owned(),
            session: row.session().to_owned(),
        }
    }

    /// A chat read back from this app's saved copy of it, which was saved
    /// under a key first made from a row.
    pub fn restored(computer: String, runner: String, harness: String, session: String) -> Self {
        Self {
            computer,
            runner,
            harness,
            session,
        }
    }

    /// The service's id of the computer that owns the chat.
    pub fn computer(&self) -> &str {
        &self.computer
    }

    /// The runner that hosts the chat.
    pub fn runner(&self) -> &str {
        &self.runner
    }

    /// The chat harness within that runner.
    pub fn harness(&self) -> &str {
        &self.harness
    }

    /// The chat's id on that runner and harness.
    pub fn session(&self) -> &str {
        &self.session
    }

    /// The pair its own computer reads the chat by. It names the chat only
    /// together with this key.
    pub fn pair(&self) -> Key {
        (self.harness.clone(), self.session.clone())
    }

    /// The chat's name among all chats that are read as one list, which has
    /// its computer in it. Two computers can have sessions with the same id:
    /// one that was set up from the other's backup has all of them.
    /// [`listed_session`] gives the id back.
    pub fn listed(&self) -> Key {
        let session = format!("{}\n{}", self.session, self.computer);
        (self.harness.clone(), session)
    }
}

/// The session's own id in the name of a chat that is read as one list. For a
/// Fonso's chat that is the whole name, for a quick session see
/// [`QuickChatKey::listed`].
pub fn listed_session(chat: &Key) -> &str {
    let session = chat.1.as_str();
    session.split_once('\n').map_or(session, |(id, _)| id)
}

/// The service's id of the computer that owns the chat, in the name of a
/// quick session's chat ([`QuickChatKey::listed`]). None for any other chat.
pub fn listed_computer(chat: &Key) -> Option<&str> {
    chat.1.split_once('\n').map(|(_, computer)| computer)
}
