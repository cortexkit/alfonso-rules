//! How much is taken from outside, and how long is waited.

use phone_merge::Millis;

/// How many entries are asked for at once, from each computer.
pub(crate) const PART: u32 = 50;

/// How long a computer holds the list back while it doesn't answer. Then the others are shown and it's named, and what it still
/// sends goes in later. Long enough for a weak network, and short enough that nobody takes the page for broken.
pub(crate) const PATIENCE: Millis = 5_000;

/// Somebody who comes back to the page after this time sees it read anew.
pub(crate) const OLD: Millis = 60_000;

/// So many parts a computer that has fallen behind the list reads by itself. A busy one beside one with few answers in many weeks
/// would otherwise read its whole history for somebody who only looks at the first rows.
pub(crate) const CATCHING_UP: u32 = 4;

/// Scrolling asks a computer for its next part when fewer of its rows than this wait below the list. Asked only when none is
/// left, two computers would take turns, and each scroll would bring half as much.
pub(crate) const IN_RESERVE: usize = 10;

/// So many parts without a single new entry one after the other are taken for a mistake of the computer.
pub(crate) const EMPTY_PARTS: u32 = 5;

/// So many parts are read to find out what became of a delete whose answer was lost.
pub(crate) const LOOKS: u32 = 4;

/// A whole answer in bytes. The contract ends a part at 256 KB.
pub(crate) const ANSWER: usize = 2 * 1024 * 1024;

/// An id or a cursor in bytes. They are only compared and sent back, so one that is longer is none.
pub(crate) const ID: usize = 1_024;

/// A name in characters, as on the page of the permissions.
pub(crate) const NAME: usize = 200;

/// What a row says of the request, in characters. The contract has 120, and the rest is room for codes of unseen characters.
pub(crate) const ASKED: usize = 300;
