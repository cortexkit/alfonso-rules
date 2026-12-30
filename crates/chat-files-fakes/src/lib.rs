//! Computers in memory that take files and messages, for tests of everything that sends some.
//!
//! [`Computers`] has the rules: what an upload is, when one is over, and when a message may name one. [`ChatViews`] is the
//! whole service with its chats: it answers each call as the real one does, remembers what has arrived, and lists what waits
//! or wasn't taken. [`Photos`] takes the photos for answers to questions. Nothing here is part of the app.

mod chats;
mod photos;
mod rules;

pub use chats::{Arrived, ChatViews, InChat, OPERATIONS};
pub use photos::Photos;
pub use rules::{Chat, Computers, Taken, Takes, Upload, digest};
