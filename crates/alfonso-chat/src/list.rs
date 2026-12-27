//! A chat as Chat Views serves it: one list of finished entries.
//!
//! The shared crate `occipital_chat_list` holds the list and the rule an answer
//! changes it by. Its [`follow`] says what to ask for one chat and when, and its
//! [`wire`] how that looks on the wire. Here stands what an app does around
//! them, for every Alfonso app: [`chats`] says which chats are held and which of
//! them are told of news, and [`words`] what the person reads when one can't be
//! read.
//! [`making`] keeps the things a chat's rows are drawn from, each of them made
//! from one entry by [`thing`], and [`pace`] says up to where a screen shows the
//! list while more is being written. [`shown`] joins these for one part of a
//! chat. [`now`] is how the chat stands: whether its Fonso works, and what it
//! waits for. [`screens`] is what stands between all of that and an app's
//! windows: what every screen draws of every chat. [`messages`] tells a part of
//! the list as messages with parts, for the readers of a chat that draw no rows
//! of it. [`sample`] makes such a list from the pages that samples and tests
//! have.
//!
//! Nothing here has a connection, a clock or a task, and nothing here knows
//! whether an entry is being written or was stored long ago, but for the pace,
//! which never decides what the list holds or where it stands.

pub mod chats;
mod commands;
mod cost;
mod grown;
pub mod making;
pub mod messages;
pub mod now;
pub mod pace;
#[cfg(any(test, feature = "samples"))]
pub mod sample;
pub mod screens;
pub mod shown;
pub mod thing;
pub mod words;

pub use occipital_chat_list as shared;
pub use occipital_chat_list::{calls as wire, follow};
