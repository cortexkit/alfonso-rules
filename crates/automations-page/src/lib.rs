//! What stands where on the phones' page of automations, and its words.
//!
//! An automation is something that a Fonso has set up to run by itself: a reminder, a check every five minutes. Somebody can have two
//! hundred of them, so the page is short: what needs the person, then what runs, with many of one kind in a single row.
//!
//! **The crate arranges and words. It doesn't read.** An app reads its computers, makes plain [`Automation`]s of what they say and
//! gets the page back. There's no connection, clock, thread or file here: the moment and the time zone come in with each question.
//!
//! ```
//! use automations_page::*;
//! # use chrono::Utc;
//!
//! let reminder = |key: &str, name: &str, at| Automation {
//!     kind: Some(Kind { id: "remind-at".into(), title: Some("Reminders".into()), line: None }),
//!     next_run_at: Some(at),
//!     runs_once: true,
//!     ..Automation::new(key, name, "studio", Stands::On)
//! };
//! // Made once for each new answer of a computer, and asked as often as somebody types or an hour goes by.
//! let all = Automations::new(vec![
//!     reminder("1", "Call the bakery", 64_800_000),
//!     reminder("2", "Water the plants", 122_400_000),
//!     Automation { needs: Some(Need::RunFailed), ..Automation::new("3", "Nightly backup check", "studio", Stands::On) },
//! ]);
//!
//! let now = 36_000_000;
//! let Shown::Page(page) = all.page(&Asked::default(), now, &Utc) else { panic!("nothing was typed") };
//! assert_eq!(page.needs, [NeedRow::One { key: "3".into(), need: Need::RunFailed }]);
//! let RunRow::Kind { count: 2, says: Some(KindSays::Next(next)), .. } = &page.running[0] else { panic!("two reminders") };
//! let line = words::next(sentences::Language::English, *next, &Utc);
//! // The app writes the time as the device is set: "Next: today at 18:00", or "6:00 PM".
//! assert!(sentences::text(&line).starts_with("Next: today at "));
//! // Then the first reminder is over, and the row has to name the second one.
//! assert_eq!(page.changes_at, Some(64_800_000));
//! ```
//!
//! # The rules in short
//!
//! - **Nothing gets lost.** Every automation is in a row, in a count or in what a search finds, or [`LeftOut`] says how many are
//!   missing and why.
//! - **Nothing jumps.** The same facts give the same page, whatever order they come in. When only the time changes it, `changes_at`
//!   says when. An app asks again then, when its facts change, and when the phone's time zone changes. It needs no timer of its own.
//! - **A count is always the whole.** What needs the person stands under RUNNING, too, if it's on. A state that this app doesn't
//!   know is never in a count: it has a row of its own, because something may be running there.
//! - **A name is enough to know the order.** Equal names stand by their computer and then by their key, so that a new answer never
//!   swaps two rows.
//!
//! # What may be logged
//!
//! Names, purposes, values and what somebody types are private. They're [`TheirWords`], whose `Debug` shows nothing of them, so every
//! type here can be written into a log. Keys and ids are shown: an app that puts a name into a key writes that name into its log.

#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]

mod automation;
mod automations;
mod days;
mod kind_page;
mod letters;
mod page;
mod search;
pub mod words;
mod work;

pub use automation::{Automation, Fonso, Key, Kind, LastRun, Need, Stands, TheirWords};
pub use automations::{Asked, Automations, LeftOut, PausedPage};
pub use days::{Day, When};
pub use kind_page::{About, Due, KindPage, Others};
pub use page::{KindSays, NeedRow, Page, RunRow, Shown};
pub use search::{Found, FoundRow, FoundSays};
pub use work::Work;
