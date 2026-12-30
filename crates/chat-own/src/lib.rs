//! Reconcile the messages in an outbox with the computer's list of an open chat.
//!
//! Use one [`Own`] per open chat. After a change from the computer, call [`Own::list_shows`]
//! and pass its news to the outbox as [`Event::ChatShows`](chat_outbox::Event::ChatShows) and
//! [`Event::ChatTakesBack`](chat_outbox::Event::ChatTakesBack). You may call `list_shows` with
//! every change of the list: it gives only what is new since the watch was opened.
//! Call [`Own::outbox_has`] with the resulting outbox messages and settled ids, and whenever
//! the outbox changes on its own. The crate asks [`List::shows`] about settled ids, too, so answer
//! for ids in the list even when the app doesn't draw their rows.
//!
//! Use [`Own::hidden`] and [`Own::deletes`] to draw the result, then call [`Own::asks`] if the
//! chat's computer is there. A list that the app has stored and shows until the computer answers can
//! be old: never hand it to `list_shows` or `asks`. It can go to `outbox_has`, and be drawn with
//! `is_sure: false`. The app owns row keys, words and files.
//!
//! Send each call once and give its outcome to [`Own::has_ended`], even if it timed out
//! ([`Outcome::Unknown`](chat_outbox::Outcome::Unknown)). Then run the same reconciliation
//! starting at `list_shows`: a call can bring news even if the list hasn't changed. Use the steady
//! clock for every time, and call [`Own::tick`] at [`Own::wake_at`], then check for more calls.
//! Say when the watch opens anew and when the session is lost or replaced; abandon the old
//! session's calls. Numbers are local to this `Own`, which is discarded when changing chats.
//!
//! ```
//! use chat_outbox::{Address, ChatShows, ComputerId, Event, Found, Now, Outbox};
//! use chat_own::Own;
//! use occipital_chat_list::Held;
//!
//! let chat = Address {
//!     computer: ComputerId::new("example-computer"),
//!     harness: "opencode2".into(),
//!     session: "example-session".into(),
//! };
//! let now = Now { steady: 0, real: 1_800_000_000_000 };
//! let (mut outbox, _) = Outbox::start(Found { kept: vec![], follow: true }, now);
//! let mut own = Own::new(chat.clone());
//! let list = Held::default(); // The app updates this from the computer.
//! own.is_opened();
//!
//! let heard = own.list_shows(&list);
//! if let Some(gives_back) = heard.gives_back {
//!     outbox.handle(Event::ChatTakesBack { chat: chat.clone(), is_offered: gives_back }, now);
//! }
//! if !heard.news.is_empty() {
//!     outbox.handle(Event::ChatShows(ChatShows { chat, messages: heard.news }), now);
//! }
//! // The app handles the outbox's actions and supplies its messages for this chat, in order.
//! let renamed = own.outbox_has(&[], &outbox.settled_ids(), Some(&list));
//! assert!(renamed.is_empty());
//! assert!(own.hidden(Some(&list), true).is_empty());
//! assert!(!own.deletes(Some(&list), true).is_offered);
//! assert!(own.asks(&list, now.steady).is_empty());
//! ```

#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

use std::collections::BTreeMap;

use chat_outbox::{MessageId, Shows, Stays};
use occipital_chat_list::{Held, Kind, State, View};
use serde_json::{Map, Value};

mod own;

pub use own::Own;

/// What the chat's list says.
pub trait List {
    /// What an entry says, as read by [`Shows::read`]. Use [`Shows::TakenBack`] for a withdrawn
    /// entry and `None` when the list has no entry for this id.
    fn shows(&self, id: &MessageId) -> Option<Shows>;

    /// The list's log and version, or `None` if the list isn't up to date at the chat's end.
    fn end(&self) -> Option<(&str, u64)>;

    /// Whether the chat's own entry says `sender.takeBack: true`.
    fn gives_back(&self) -> bool;
}

impl List for Held {
    fn shows(&self, id: &MessageId) -> Option<Shows> {
        if self.is_withdrawn(id.as_str()) {
            return Some(Shows::TakenBack);
        }
        let entry = self
            .entry(id.as_str())
            .filter(|entry| entry.kind == Kind::Person)?;
        Some(read(entry.state, &entry.content))
    }

    fn end(&self) -> Option<(&str, u64)> {
        self.resume(View::Full)
            .or_else(|| self.resume(View::Simple))
    }

    fn gives_back(&self) -> bool {
        self.chat()
            .and_then(|chat| chat.content.get("sender"))
            .and_then(|sender| sender.get("takeBack"))
            .and_then(Value::as_bool)
            == Some(true)
    }
}

fn read(state: State, content: &Map<String, Value>) -> Shows {
    if state == State::Withdrawn {
        return Shows::TakenBack;
    }
    let state = serde_json::to_value(state).unwrap_or_default();
    Shows::read(state.as_str().unwrap_or("other"), content)
}

/// A row goes on under another message id, after the person resends it or its files change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Renamed {
    /// The previous id.
    pub from: MessageId,
    /// The new id.
    pub to: MessageId,
}

/// What the outbox hasn't heard since this watch opened.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Heard {
    /// New message standings, in outbox order.
    pub news: Vec<(MessageId, Shows)>,
    /// New `sender.takeBack` capability, if any.
    pub gives_back: Option<bool>,
}

/// Identifies a call within one [`Own`], even across sessions and watch openings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CallNumber(u64);

/// A call to send to this chat's computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// Pass this back when the call ends.
    pub number: CallNumber,
    /// The service, `occipital`.
    pub service: &'static str,
    /// The operation, `session.chat_read` or `session.chat_take_back`.
    pub operation: &'static str,
    /// The operation's parameters as a JSON object.
    pub params: String,
}

/// What "Delete" says on rows from other devices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Deletes {
    /// Whether a waiting message from another device can offer "Delete".
    pub is_offered: bool,
    /// The ids with a delete wish: `None` while under way, or why the message stays.
    pub wanted: BTreeMap<MessageId, Option<Stays>>,
}
