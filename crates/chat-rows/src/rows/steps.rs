//! A chat's rows made in small steps, so that one more word of a reply costs
//! the same in a long chat as in a short one.
//!
//! [`rows_with`](super::rows_with) makes every row again from the top. Here
//! only what changed is gone over. [`Parts`] holds a chat's messages, calls
//! and notices in their order and says which of them changed ([`Touched`]).
//! A [`View`] holds the rows of one level of detail. It goes on from the last
//! place before the change that it kept, stops at the first place after it
//! where everything stands as it did, and says which rows are new, changed or
//! gone ([`ChangeSet`]). A chat has one [`Parts`], and one [`View`] for each
//! list that shows it. A [`List`] keeps the rows as a screen draws them, by
//! those changes alone.
//!
//! The rows are the same as those of [`rows_with`](super::rows_with), which
//! is right by definition and which the tests hold these to. They differ in
//! form, because a row must not grow with the stretch it is in: each entry of
//! a block of calls is a row, and a stretch's line names neither the calls
//! nor the messages folded under it ([`View::calls_under`],
//! [`View::row_of`]).

mod changes;
mod list;
mod parts;
mod tally;
mod view;

#[cfg(test)]
#[path = "../../tests/unit/rows/steps/tests/mod.rs"]
pub(super) mod tests;

use std::sync::Arc;

pub use changes::{Change, ChangeSet};
pub use list::{Applied, Beside, Held, List};
pub use parts::{Gap, Laid, LaidThing};
pub use parts::{HandOff, Order, Part, Parts, Thing, Touched};
pub use tally::Summary;
pub(super) use tally::{Counted, Tally};
pub use view::{View, ViewChange};

use super::Room;
use super::fold::Now;
use super::items::{Entry, Item};

/// One row of a chat's list.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Names the row for as long as the chat holds it.
    pub key: Arc<str>,
    /// The language the app used to word this row, including when it falls back to English.
    pub language: chat_words::Language,
    pub above: Above,
    pub what: What,
    /// The key of the stretch's line it stands under, if one is drawn.
    pub stretch: Option<Arc<str>>,
    /// Whether to draw a sent message's status below its bubble.
    pub show_standing: bool,
    /// As [`Part::stopped`].
    pub stopped: bool,
}

/// What stands between a row and the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Above {
    Room(Room),
    /// Nothing: the row goes on in the block of work the row before it is
    /// in, on the same ground.
    SameBlock,
}

#[derive(Clone, Debug)]
pub enum What {
    Item(Arc<Item>),
    /// A call, thinking or what came with a result.
    Entry(Arc<Entry>),
    /// A stretch's line: what it did, and whether it is open under it.
    Line {
        summary: Arc<Summary>,
        open: bool,
    },
    Now(Now),
    /// The room under the chat's last row.
    End,
}

/// The same pointer is the same value: a row that only moved in the list, or
/// was looked at again for its neighbor's sake, compares no letters.
fn same<T: PartialEq>(a: &Arc<T>, b: &Arc<T>) -> bool {
    Arc::ptr_eq(a, b) || a == b
}

impl PartialEq for What {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (What::Item(a), What::Item(b)) => same(a, b),
            (What::Entry(a), What::Entry(b)) => same(a, b),
            (
                What::Line { summary, open },
                What::Line {
                    summary: other,
                    open: also,
                },
            ) => open == also && same(summary, other),
            (What::Now(a), What::Now(b)) => a == b,
            (What::End, What::End) => true,
            _ => false,
        }
    }
}

impl Row {
    fn item(&self) -> Option<&Item> {
        match &self.what {
            What::Item(item) => Some(item),
            _ => None,
        }
    }
}
