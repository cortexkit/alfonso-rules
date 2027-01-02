//! The parts of CortexKit on all of a person's computers.
//!
//! CortexKit runs on each of a person's computers and consists of about twenty parts, each with a version of its own. One Alfonso shows them
//! for all computers: on a computer side by side, on a phone one computer after the other. This crate reads what each computer says about
//! itself, compares, and decides what stands on those pages, in the six languages of the apps.
//!
//! It sends nothing, draws nothing and keeps nothing between two calls. Reading the computers, remembering what one that's off has said last,
//! storing a [`Run`], and every button stay with the app.
//!
//! | Page | Function |
//! |---|---|
//! | All computers side by side | [`table()`] |
//! | A computer in a phone's list | [`line()`] |
//! | The parts of one computer on a phone, and the row that opens them | [`parts()`] |
//! | The row that leads to the updates | [`with_updates()`] |
//! | What's new, once for all computers | [`updates()`] |
//! | What the new versions of one part bring, when its row is opened | [`ask_notes()`], [`Notes`] |
//! | A computer's line on the page with the updates | [`offer()`] |
//! | A Fonso's page: the computer it lives on is behind | [`home_lags()`] |
//! | The window "Update all computers?" and its button | [`ticks()`], [`offers_all()`] or [`opens()`], [`order()`] |
//! | The window that shows how far each one is, and what the app does next | [`where_it_stands()`] |
//! | What the app stores of that, so that it goes on after the app was closed | [`Run`] |
//! | A computer refuses the yes or the start | [`refused()`] |
//!
//! Each of them gives values, and [`words`] has the sentences for them.
//!
//! ```
//! use all_computers::*;
//! use sentences::{Language, text};
//!
//! let birch = Snapshot::read(br#"{"schema": "ck.computer/v1", "cortexkit": {"version": "0.25.80"}, "parts": [
//!     {"module_id": "aft", "name": "Agent Foundational Toolkit", "version": "0.88.0",
//!      "state": "running", "enabled": true, "live": true, "health": "ok"}]}"#).unwrap();
//! let oak = Snapshot::read(br#"{"schema": "ck.computer/v1", "cortexkit": {"version": "0.25.80"}, "parts": [
//!     {"module_id": "aft", "name": "Agent Foundational Toolkit", "version": "0.87.0",
//!      "state": "failed", "enabled": true, "live": false, "health": "unknown"}]}"#).unwrap();
//! let seen = |id, name, snapshot| Seen {
//!     id, name, snapshot: Some(snapshot), here: false, main: false, reach: Reach::Connected,
//!     updates_from_here: FromHere::NotKnown, counts_there: CountsThere::NotKnown, clock_ahead_ms: None,
//!     is_current: true,
//! };
//! let all = [seen("b1", "Birch", &birch), seen("0a", "Oak server", &oak)];
//!
//! let table = table(&all);
//! let lines = table.columns.iter().map(|column| words::line(Language::English, &column.line));
//! let lines: Vec<_> = lines.map(|line| line.as_ref().map(text)).collect();
//! assert_eq!(lines, [Some("Healthy".to_owned()), Some("1 needs attention".to_owned())]);
//! assert_eq!(table.rows[1].cells[1].standing, Standing::Behind);
//! assert_eq!(home_lags(&all, "0a", "aft"), Some(("0.87.0".to_owned(), "0.88.0".to_owned())));
//! ```
//!
//! The rules:
//!
//! - **What nobody knows is never called good or bad.** A word that this version doesn't know, a member that can't be read and a part that's
//!   missing from the list count as unknown. Nothing needs attention because of them, and the computer isn't "Healthy" either
//!   ([`Line::Unclear`]).
//! - **Only a connected computer makes another one old.** One that's off is compared with them and never the other way round, because what it
//!   said last can be out of date.
//! - **Nothing about a computer that's off is said as if it were so now:** no part of it needs attention, and no update runs there.
//! - **Versions stand in the order of Semantic Versioning.** Two that can't be compared aren't older or newer.
//! - **The notes of a version stand only beside the update to that version** ([`Notes::belongs_to`]), and only a connected computer is asked for
//!   them.
//! - **Computers are updated one after the other,** and never past one that doesn't come back or isn't well, unless the person says so.
//! - **A start is stored before it goes out.** A computer whose connection is lost right after it can't say that it's at work, so the [`Run`] has to know
//!   it, also after the app was closed in the middle.
//! - **A computer's own sentences are somebody else's words.** They come as [`Served`] and are in none of the crate's sentences.
//! - **What is wrong with a part stands there in the person's language** if the computer has sent a cause that `cause-words` knows, and
//!   otherwise in the computer's own English ([`words::says`]). A cause by itself never makes a part need attention.

#![forbid(unsafe_code)]
// A panic in this crate would end the whole app on a phone.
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

mod causes;
mod memory;
mod notes;
mod offer;
mod phone;
mod refused;
mod rules;
mod run;
mod snapshot;
mod table;
mod together;
mod updates;
mod version;
pub mod words;

pub use causes::Causes;
pub use memory::{Run, StartEnd};
pub use notes::{Notes, VersionNotes};
pub use offer::{Offer, Why, offer};
pub use phone::{Below, Brief, ComputerName, Group, PartRow, Parts, home_lags, line, parts};
pub use refused::{Refusal, Then, refused};
pub use rules::{Cell, CountsThere, FromHere, Line, Reach, Seen, Shows, Standing, Which};
pub use run::{Because, Next, RunLine, RunState, Stand, Stop, TroubledPart, where_it_stands};
pub use snapshot::{Phase, Progress, Served, Snapshot, Unreadable};
pub use table::{Column, Table, TableRow, table};
pub use together::{Opens, Tick, offers_all, opens, order, ticks};
pub use updates::{OnComputer, Update, ask_notes, updates, with_updates};
