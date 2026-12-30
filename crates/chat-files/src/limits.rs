//! Every span of time and every size in this crate.

use chat_outbox::Millis;

const SECOND: Millis = 1_000;
const MINUTE: Millis = 60 * SECOND;
const KIB: u64 = 1024;

/// The largest piece when the computer names none.
pub(crate) const LARGEST_PIECE: u64 = 1024 * KIB;

/// So many photos, and so many other files, go with one message when the chat has said nothing about it.
pub(crate) const FILES: u64 = 4;

/// The largest file, as long as the chat hasn't said how much it takes.
pub(crate) const ONE_FILE: u64 = 20 * 1024 * KIB;

/// A photo that isn't made smaller within this time goes as it is.
pub(crate) const MAKING_SMALLER: Millis = 5 * MINUTE;

/// The computer throws an upload away by itself after a day, so nobody has to ask for it any more.
pub(crate) const UPLOAD_ENDS: Millis = 24 * 60 * MINUTE;

/// Photos for a question wait so long after the beginning of a session for the word how they go. It comes with the session, or
/// some seconds later when the service has just started. After this they go in the way that every computer takes.
pub(crate) const HOW_PHOTOS_GO: Millis = 10 * SECOND;
